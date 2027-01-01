//! Track lengths and waveform thumbnails are baked with the exact decoder
//! used by the game. Store the frame count after Vorbis packet trimming.
use super::*;

const TAG:&[u8]=b"RADIO01";
const NAME:usize=16;
pub(crate) fn build_index()->Result<()>{
    let mut data=TAG.to_vec();
    let mut total=0;
    for key in SONGS{
        let song=Song::new(Bank::read_music(key)?);
        let frames=song.pcm.len();
        let mut name=[0;NAME];name[..key.len()].copy_from_slice(key.as_bytes());
        data.extend(name);
        data.extend((frames as u32).to_le_bytes());
        data.extend(song.wave);
        let mut sum=0.;let mut peak=0f64;
        for &q in &song.pcm{
            for s in q{
                let v=s as f64/32768.;
                sum+=v*v;peak=peak.max(v.abs());
            }
        }
        total+=frames*4;
        println!("{:<12} {:7.3}s peak {:5.1} dB rms {:5.1} dB",key,frames as f32/48000.,20.*peak.log10(),10.*(sum/(2*frames)as f64).log10());
    }
    println!("{total} PCM bytes in {} songs",SONGS.len());
    std::fs::write("assets/radio.bin",data)?;
    Ok(())
}

// Stereo frames fit in a single atomic word. The decoder owns the producer
// cursor. The mixer owns the consumer cursor. Neither allocates on the
// playback thread, even if the user scans all stations in rapid succession.
use std::sync::atomic::{AtomicU32, AtomicU64};
use std::time::Duration;
use lewton::inside_ogg::OggStreamReader;

const CAPACITY:usize=1<<17;
const MASK:usize=CAPACITY-1;
const HEADROOM:u64=16384;
struct Queue{
    data:Box<[AtomicU32]>,
    head:AtomicU64,
    tail:AtomicU64,
}
fn word(v:[i16;2])->u32{
    (v[0]as u16)as u32|((v[1]as u16)as u32)<<16
}
fn pair(v:u32)->Vec2{
    vec2((v as i16)as f32,((v>>16)as i16)as f32)
}
impl Queue{
    fn new()->Self{
        let data=(0..CAPACITY).map(|_|AtomicU32::new(0)).collect();
        Self{data,head:AtomicU64::new(0),tail:AtomicU64::new(0)}
    }
    fn at(&self,i:usize)->Vec2{
        pair(self.data[i&MASK].load(Ordering::Relaxed))
    }
}

type Reader=OggStreamReader<BufReader<File>>;

pub(super) fn open(key:&str)->Result<Reader>{
    let r=Reader::new(BufReader::new(File::open(crate::resources::path(format!("assets/{key}.ogg")))?))?;
    if r.ident_hdr.audio_sample_rate!=48000||r.ident_hdr.audio_channels!=2{return Err("expected stereo 48 kHz audio".into())}
    Ok(r)
}
struct Producer{
    source:Option<Reader>, written:u64, file_cursor:u32, frames:u32, key:&'static str, failed:bool,
}
impl Producer{
    fn pump(&mut self,q:&Queue,fill:u64)->Result<bool>{
        let limit=(q.tail.load(Ordering::Acquire)+fill.min(CAPACITY as u64-HEADROOM)).saturating_sub(1);
        if self.written>=limit||self.failed{return Ok(false)}
        while self.written<limit{
            if self.source.is_none(){self.source=Some(open(self.key)?);}
            let Some(samples)=self.source.as_mut().unwrap().read_dec_packet_itl()? else{
                if self.file_cursor!=self.frames{return Err(format!("{} duration changed, regenerate radio.bin",self.key).into());}
                self.source=None;
                self.file_cursor=0;
                continue
            };
            let n=samples.len()/2;
            if n as u64>HEADROOM{return Err("unsupported Vorbis block".into());}
            let base=self.written as usize;
            for (i,frame) in samples.chunks_exact(2).enumerate(){
                q.data[(base+i)&MASK].store(word([frame[0],frame[1]]),Ordering::Relaxed);
            }
            self.file_cursor+=n as u32;
            self.written+=n as u64;
            q.head.store(self.written,Ordering::Release);
        }
        Ok(true)
    }
}
type Queues=[Queue;TRACKS];
type Producers=[Producer;TRACKS];

fn run(mut sources:Box<Producers>,weak:std::sync::Weak<Queues>){
    // Warm every track through its first beat before extending the horizon.
    for n in 0usize..{
        let Some(queues)=weak.upgrade()else{break};
        let fill=if n<4{(n+1)as u64*12288}else{CAPACITY as u64};
        let mut active=false;
        for (source,q) in sources.iter_mut().zip(&*queues){
            match source.pump(q,fill){
                Ok(v)=>active|=v,
                Err(e)=>{source.failed=true;eprintln!("Music {}: {e}",source.key)}
            }
        }
        drop(queues);
        if !active{std::thread::sleep(Duration::from_millis(23));}
    }
}
struct Deck{
    frames:u32,wave:[u8;80],pos:u32,frac:f64,head:u64,tail:u64,underruns:u32,
    last:Vec2, starving:bool, fade:f32,
}
impl Deck{
    fn new(data:&[u8])->Self{
        Self{frames:u32::from_le_bytes(data[NAME..NAME+4].try_into().unwrap()),
            wave:data[NAME+4..].try_into().unwrap(),pos:0,frac:0.,head:0,tail:0,underruns:0,
            last:Vec2::ZERO,starving:false,fade:1.}
    }
    fn tick(&mut self,q:&Queue,step:f64,offline:Option<&mut Producer>)->Vec2{
        let frac=self.frac as f32;
        let next=self.frac+step;
        let advance=next as u64;
        let needed=self.tail+advance.max(1);
        if needed>=self.head||self.starving{
            if let Some(driver)=offline{
                driver.pump(q,CAPACITY as u64).expect("unable to read test audio");
            }
            self.head=q.head.load(Ordering::Acquire);
            // In a device stall, fade down instead of skipping time. Resume
            // only with at least 85 ms of decoded stereo data in the queue.
            if self.head<=needed+if self.starving{4096}else{0}{
                if !self.starving&&self.tail>0{self.underruns+=1;}
                self.starving=true;
                self.fade=0.;
                self.last*=0.996;
                return self.last;
            }
            self.starving=false;
        }
        let index=self.tail as usize;
        let a=q.at(index);
        let b=q.at(index+1);
        self.pos=(self.pos+advance as u32)%self.frames;
        self.frac=next-advance as f64;
        self.tail+=advance;
        if (self.tail&1023)<advance{q.tail.store(self.tail,Ordering::Release);}
        let v=a.lerp(b,frac)*(1./32768.);
        self.fade=(self.fade+0.0021*step as f32).min(1.);
        self.last=if self.fade>=1.{v}else{self.last.lerp(v,self.fade)};
        self.last
    }
}

pub(super) struct Radio{
    queues:Arc<Queues>,playback:[Deck;TRACKS],offline:Option<Box<Producers>>,
}
impl Radio{
    pub(super) fn new(live:bool)->Result<Self>{
        let data=std::fs::read(crate::resources::path("assets/radio.bin"))?;
        const STRIDE:usize=NAME+4+80;
        if data.len()!=TAG.len()+STRIDE*TRACKS||!data.starts_with(TAG){return Err("invalid radio index".into())}
        let row=|i:usize|{
            let start=TAG.len()+STRIDE*i;
            &data[start..start+STRIDE]
        };
        let playback:[Deck;TRACKS]=std::array::from_fn(|i|Deck::new(row(i)));
        for (i,key) in SONGS.iter().enumerate(){
            if !row(i).starts_with(key.as_bytes())||row(i)[key.len()]!=0||!(96000..48_000*600).contains(&playback[i].frames){
                return Err(format!("corrupt radio index for {key}").into());
            }
        }
        let queues=Arc::new(std::array::from_fn(|_|Queue::new()));
        let sources=Box::new(std::array::from_fn(|i|Producer{
            key:SONGS[i],frames:playback[i].frames,file_cursor:0,written:0,source:None,failed:false,
        }));
        let offline=if live{
            let weak=Arc::downgrade(&queues);
            std::thread::Builder::new().name("ASTRA radio".into()).spawn(move||run(sources,weak))?;
            None
        }else{Some(sources)};
        Ok(Self{queues,playback,offline})
    }
    pub(super) fn sample(&mut self,id:usize,step:f64)->Vec2{
        self.playback[id].tick(&self.queues[id],step,self.offline.as_mut().map(|a|&mut a[id]))
    }
    pub(super) fn playhead(&self,id:usize)->NowPlaying{
        let deck=&self.playback[id];
        NowPlaying{id,wave:deck.wave,seconds:deck.pos as f32/48000.,end:deck.frames as f32/48000.}
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn playlist_switches_and_resumes(){
        let mut radio=Radio::new(false).unwrap();
        let mut order:Vec<_>=(0..TRACKS).collect();
        order.extend((0..TRACKS).rev());
        for i in order{
            let previous=radio.playhead(i).seconds;
            let mut rms=0.;
            for _ in 0..44100{
                let sample=radio.sample(i,48000./44100.);
                rms+=sample.length_squared();
            }
            let now=radio.playhead(i);
            assert!(rms>0.0001);
            assert!(now.wave.iter().any(|&v|v>99));
            assert!((now.seconds-previous-1.).abs()<0.0001&&now.end>100.);
            assert_eq!(radio.playback[i].underruns,0);
        }
    }

    #[test]
    #[ignore="compare every sample in all 16 streams, including loop boundaries"]
    fn radio_streams_match(){
        let mut radio=Radio::new(false).unwrap();
        let mut count=0;
        for (i,&key) in SONGS.iter().enumerate(){
            let reference=Bank::read_music(key).unwrap();
            let length=reference.len();
            assert_eq!(length,radio.playback[i].frames as usize);
            for k in 0..length+97013{
                let sample=radio.sample(i,1.);
                let [l,r]=reference[k%length];
                assert_eq!(sample,vec2(l as f32,r as f32)/32768.,"{key} {k}");
                count+=1usize;
            }
            assert_eq!(radio.playback[i].underruns,0);
            println!("STREAM {key} {length} frames compared, loop verified");
        }
        println!("PCM {count} pairs compared, {} bytes of stereo queues",CAPACITY*4*TRACKS);
    }

    #[test]
    #[ignore="wall clock producer/consumer scheduling"]
    fn radio_live_switching(){
        let mut radio=Radio::new(true).unwrap();
        let begin=std::time::Instant::now();
        let mut loaded=false;
        for tick in 0..923{
            if !loaded&&radio.queues.iter().all(|q|q.head.load(Ordering::Acquire)>24000){
                println!("all stations warm at {} ms",begin.elapsed().as_millis());
                loaded=true;
            }
            let station=if tick<423{(tick/11)%TRACKS}else{TRACKS-1};
            for _ in 0..441{
                let v=radio.sample(station,48000./44100.);
                assert!(v.is_finite());
            }
            let target=begin+Duration::from_millis(10*(tick+1)as u64);
            std::thread::sleep(target.saturating_duration_since(std::time::Instant::now()));
        }
        assert!(loaded);
        for q in radio.playback{
            assert!(q.pos>600);
            assert_eq!(q.underruns,0);
        }
    }
}

