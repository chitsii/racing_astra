//! Stereo vehicle mix. The output thread uses a nonblocking snapshot and an immutable
//! sample bank. File decoding and the race simulation stay off the audio callback.
mod mixer;
mod music;
pub(crate) use music::build_index;
use crate::{car::{GRID},game::{Cue,Game,Screen},gpu::Result};
use cpal::{traits::{HostTrait,DeviceTrait,StreamTrait},FromSample,SizedSample,SampleFormat,StreamConfig,Stream,Device};
use glam::{Vec2,vec2};
use std::{fs::File,io::{BufReader,Read},sync::{Arc,Mutex,atomic::{AtomicBool,Ordering}}};
pub use mixer::Mixer;

const CLIPS:usize=40;
const TRACKS:usize=1+crate::track::TRACK_COUNT;
const SONGS:[&str;TRACKS]=["horizon","velocity","altitude","afterglow","redline","polar","zero","aero","basalt","magnet","zephyr","furnace","quasar","cascade","typhoon","meridian"];
pub const PLAYLIST:[&str;TRACKS+1]=["コース別","Horizon","Velocity","Altitude","Afterglow","Redline","Polar Light","Zero Hour","Freefall","Black Rock","Eclipse","Silver Wings","Furnace","Quasar","Cascade","Typhoon","Meridian"];
pub fn music_index(g:&Game)->usize{
    let race=g.in_race&&!matches!(g.screen,Screen::Results|Screen::Match);
    if let Some(song)=g.radio&&race{song}
    else if g.profile.radio>0&&(race||g.screen==Screen::Audio){
        g.profile.radio-1
    }else if race{1+g.event.track}else{0}
}
impl Game{
    pub fn next_song(&mut self){
        let id=(music_index(self)+1)%TRACKS;
        self.radio=Some(id);
        self.notify(format!("BGM   /   {}",PLAYLIST[id+1]));
    }
}
#[derive(Clone,Copy)]
pub struct NowPlaying{pub id:usize,pub wave:[u8;80],pub seconds:f32,pub end:f32}
struct Song{pcm:Vec<[i16;2]>,wave:[u8;80]}
impl Song{
    fn new(pcm:Vec<[i16;2]>)->Self{
        let wave=std::array::from_fn(|i|{
            let chunk=&pcm[i*pcm.len()/80..(i+1)*pcm.len()/80];
            let energy=chunk.iter().step_by(8).map(|&[l,r]|(l as f64).powi(2)+(r as f64).powi(2)).sum::<f64>();
            (energy*4./chunk.len()as f64).sqrt().mul_add(0.049,-41.).clamp(8.,255.)as u8
        });
        Self{pcm,wave}
    }
}
pub struct Bank{
    clips:[Vec<f32>;CLIPS],music:music::Radio,
}
impl Bank{
    pub fn new(live:bool)->Result<Self>{
        let music=music::Radio::new(live)?;
        let mut file=BufReader::new(File::open(crate::resources::path("assets/engine.bin"))?);
        let mut b=[0;4];file.read_exact(&mut b)?;
        if b!=*b"FX05"{return Err("incorrect sound bank".into())}
        let mut clips=std::array::from_fn(|_|Vec::new());
        for s in &mut clips{
            file.read_exact(&mut b)?;let n=u32::from_le_bytes(b)as usize;
            if !(800..2_000_000).contains(&n){return Err("truncated sound bank".into())}
            let mut raw=vec![0;n*2];file.read_exact(&mut raw)?;
            *s=raw.chunks_exact(2).map(|p|i16::from_le_bytes([p[0],p[1]])as f32/32768.).collect();
        }
        Ok(Self{clips,music})
    }
    fn read_music(key:&str)->Result<Vec<[i16;2]>>{
        let mut reader=music::open(key)?;
        let mut track=Vec::new();
        while let Some(block)=reader.read_dec_packet_itl()?{
            track.extend(block.chunks_exact(2).map(|s|[s[0],s[1]]));
        }
        if track.len()<96000{return Err("track is too short".into());}
        Ok(track)
    }
}
#[derive(Default,Clone,Copy)]
struct Emitter{
    action:crate::car::action::Action,
    gain:f32,pan:f32,rpm:f32,model:usize,gas:f32,speed:f32,doppler:f32,skid:f32,curb:f32,
    shift:f32,boost:f32,whoosh:f32,crash:f32,hits:u32,grind:f32,close:bool,rail:bool,
}
#[derive(Default,Clone,Copy)]
struct Scene{
    bed:mixer::Perspective,surface:mixer::TrackMix,cars:[Emitter;GRID],master:f32,music:f32,fx:f32,song:usize,space:f32,
    motor:f32,rivals:f32,surround:f32,cheer:f32,rain:f32,tunnel:f32,inside:f32,wind:f32,live:bool,
}
impl Scene{
    fn game(g:&Game)->Self{
        let mut f=*g.driving_field();
        let replay=g.is_replay()&&g.attempt().is_none();
        if replay{g.replay.show(g.playhead,&mut f);}
        else if g.duel.link.is_some(){
            for (i,c) in f.cars[..2].iter_mut().enumerate(){g.present_hit(i,c);}
        }
        let me=if replay{g.focus}else{g.me};
        let view=&f.cars[me];let t=&g.track;
        let driving=g.live()&&!g.rewind.active&&g.school.is_none_or(|d|d.moving())||g.screen==Screen::Replay&&g.playing;
        let inside=if replay{g.replay_cam==3}else{g.profile.camera==2};
        let live=g.in_race&&g.screen!=Screen::Loading;
        let outdoors=if live&&t.covered(view.s,view.lane){0.}else{1.};
        let p=&g.profile;
        let cheerdist=t.delta(view.s,-10.).abs();
        let mut scene=Self{
            bed:if live{mixer::Perspective::new(t,view,g.event.rain(),f.time())}else{Default::default()},
            surface:if live{mixer::TrackMix::new(view,t,f.time(),me)}else{Default::default()},
            master:if g.focused{p.master as f32*0.1}else{0.},fx:p.fx as f32*0.1,
            music:p.music as f32*0.1*if live{1.116}else{1.},
            song:music_index(g),motor:p.engine as f32*0.1,rivals:p.rivals as f32*0.1,surround:p.ambience as f32*0.1,
            cheer:((158.-cheerdist)/84.).clamp(0.,1.)*if f.tick<0{0.64}else{1.},
            space:if driving{1.}else{0.},rain:if live&&t.id!=4{g.event.rain()*outdoors}else{0.},
            tunnel:1.-outdoors,inside:if inside{1.}else{0.},
            wind:(view.speed()/72.).min(1.2),live:driving,..Default::default()
        };
        if g.inspecting(){
            let b=g.bench;
            scene.space=1.;scene.live=true;scene.inside=0.;scene.cheer=0.;scene.wind=0.;
            scene.music*=1.-b.gas*0.54;
            let rev=b.rpm+if b.rpm>1000.{28.*(g.clock*45.).sin()}else{17.*(g.clock*14.).sin()};
            scene.cars[0]=Emitter{model:g.profile.setup.players[0].model,rpm:rev,gas:if b.pop>0.{1.}else{b.gas},
                doppler:1.,shift:b.pop,gain:0.64+b.gas*0.36,close:true,..Default::default()};
            return scene;
        }
        for (i,c) in f.cars[..f.count].iter().enumerate(){
            if !live{break}
            let selfcar=me==i;
            let rel=crate::camera::basis(t,c).0-crate::camera::basis(t,view).0;
            let unit=rel.normalize_or_zero();
            let away=(crate::camera::velocity(t,c)-crate::camera::velocity(t,view)).dot(unit);
            let dist=rel.length();
            let right=crate::track::heading(view.yaw).perp();
            let fade_out=if c.out_tick>0{1.-((f.tick-c.out_tick)as f32/100.).clamp(0.,1.)}else{1.};
            let gain=if selfcar{1.}else{fade_out*1.95/(3.+dist.powf(1.15)*0.46)*(1.-dist/116.).max(0.)*if f.tick<0{0.39}else{0.83}};
            let impact_pan=if c.scrape>0.||c.impact>0.{(c.touch-c.pos(t)).dot(right).clamp(-1.,1.)}else{0.};
            scene.cars[i]=Emitter{
                action:c.act,gain,pan:if selfcar{impact_pan*0.66}else{unit.dot(crate::camera::driver_basis(t,view).3).clamp(-0.92,0.92)},
                rpm:c.rpm,model:c.model,gas:c.gas,speed:c.speed(),skid:if c.flying(){0.}else{c.skid*if t.gravel(){0.34}else{1.}},curb:c.curb,
                doppler:(342./(342.+away)).clamp(0.6,1.56),shift:c.shift,boost:c.nitro(),
                whoosh:if selfcar{0.}else{(c.vel-view.vel).length().min(88.) * (1.-dist/20.).max(0.).powi(2)/66.},
                crash:c.impact,hits:c.hits,grind:c.scrape,close:selfcar,rail:c.rail,
            };
        }
        scene
    }
}
#[derive(Default)]
struct Mailbox{state:Scene,events:u32,music:Option<NowPlaying>}
type Shared=Arc<Mutex<Mailbox>>;
pub struct Output{
    inbox:Shared,stream:Stream,fault:Arc<AtomicBool>,
}
impl Output{
    pub fn start()->Result<Self>{
        let device=cpal::default_host().default_output_device().ok_or("no audio output")?;
        let prefs=device.default_output_config()?;
        let config=prefs.config();
        let inbox=Shared::default();let fault=Arc::new(AtomicBool::new(false));
        let mixer=Mixer::new(config.sample_rate.0,true)?;
        let stream=match prefs.sample_format(){
            SampleFormat::F32=>build::<f32>,SampleFormat::I32=>build::<i32>,
            SampleFormat::I16=>build::<i16>,SampleFormat::U16=>build::<u16>,
            SampleFormat::F64=>build::<f64>,_=>return Err("unsupported audio configuration".into())
        }(&device,&config,mixer,inbox.clone(),fault.clone())?;
        stream.play()?;
        println!("audio {} Hz {} ch",config.sample_rate.0,config.channels);
        Ok(Self{inbox,stream,fault})
    }
    pub fn update(&self,g:&mut Game){
        let state=Scene::game(g);
        if let Ok(mut m)=self.inbox.lock(){g.listening=m.music;m.state=state;for cue in &g.cues{m.events|=1<<(*cue as u32);}}
    }
    pub fn lost(&self)->bool{self.fault.load(Ordering::Relaxed)}
}
impl Drop for Output{fn drop(&mut self){let _=self.stream.pause();}}
fn build<T:SizedSample+FromSample<f32>>(device:&Device,config:&StreamConfig,mut mixer:Mixer,shared:Shared,fault:Arc<AtomicBool>)->Result<Stream>{
    let channels=config.channels as usize;
    let stream=device.build_output_stream(config,move|out:&mut [T],_|{
        if let Ok(mut m)=shared.try_lock(){
            m.music=mixer.playhead();
            let scene=m.state;let events=std::mem::take(&mut m.events);
            drop(m);mixer.apply(scene,events);
        }
        for frame in out.chunks_exact_mut(channels){
            let s=mixer.sample();
            if channels==1{frame[0]=T::from_sample((s.x+s.y)*0.5);}
            else{frame[0]=T::from_sample(s.x);frame[1]=T::from_sample(s.y);for v in &mut frame[2..]{*v=T::from_sample(0.);}}
        }
    },move|_|{fault.store(true,Ordering::Relaxed);},None)?;
    Ok(stream)
}
