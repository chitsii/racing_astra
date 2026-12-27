//! Replays have no network credentials or remote addresses. The header holds
//! just enough data to build the gallery without decompressing a race.
use super::*;
use super::motion::Motion;
use crate::race::{Rule,breakline::Lines};
use crate::car::action::Clash;

#[derive(Clone,Copy,Debug)]
pub struct Exchange{
    pub at:f32,pub result:Clash,pub fuel:f32,pub airborne:bool,pub rival:usize,pub side:f32,
}
use std::{io::Read,thread::JoinHandle,time::{SystemTime,UNIX_EPOCH}};
use miniz_oxide::{deflate::compress_to_vec_zlib,inflate::decompress_to_vec_zlib_with_limit};

const SAMPLES:usize=30*60*30;
const CAPACITY:usize=8;
const MAGIC:&[u8;6]=b"ASTR07";
const V6_MAGIC:&[u8;6]=b"ASTR06";
const V6_STATE:usize=V5_STATE+20;
const V5_MAGIC:&[u8;6]=b"ASTR05";
const V5_STATE:usize=size_of::<Pose>()+11*4;
const RULE_MAGIC:&[u8;6]=b"ASTR04";
const V4_STATE:usize=size_of::<Pose>()+6*4;
const FLIGHT_MAGIC:&[u8;6]=b"ASTR03";
const OLD_MAGIC:&[u8;6]=b"ASTR02";
const LIMIT:usize=104*1024*1024;
// At most 63 switches plus one crossing per driver and the starting grid.
const MAX_CHANGES:usize=1+63*(GRID+1);

#[derive(Clone,Copy,Pod,Zeroable)]
#[repr(C)]
struct State{
    pose:Pose,hits:u32,shift:f32,recovery:f32,invuln:f32,energy:f32,curb:f32,
    out_tick:i32,slide:f32,release:f32,tier:u32,slingshot:f32,motion:Motion,
}
impl State{
    fn capture(c:&Car)->Self{
        Self{pose:Pose::new(c),hits:c.hits,shift:c.shift,recovery:c.recovery,invuln:c.invuln,energy:c.energy,curb:c.curb,
            out_tick:c.out_tick,slide:c.drift.charge,release:c.drift.release,tier:c.drift.awarded as u32,slingshot:c.arc.slingshot,motion:Motion::capture(c)}
    }
    fn valid(&self)->bool{
        let p=self.pose;
        bytemuck::cast_slice::<Pose,f32>(std::slice::from_ref(&p)).iter().all(|n|n.is_finite()&&n.abs()<1e6)
            &&(0..=1_000_000).contains(&self.out_tick)&&self.tier<=3&&(0. ..=3.).contains(&self.slide)
            &&(0. ..=1.6).contains(&self.release)&&(0. ..=1.6).contains(&self.slingshot)
            &&self.motion.valid(p)&&p.valid_air()&&p.lane.abs()<18.&&p.s.abs()<250_000.&&p.gear.abs()<=7.&&p.rpm>=0.&&p.rpm<20000.
            &&p.vx.abs()<300.&&p.vz.abs()<300.&&p.impact.abs()<=2.&&p.scrape.abs()<=2.&&p.boost.abs()<=2.
            &&p.roll.abs()<4.&&p.pitch.abs()<4.&&p.heave.abs()<8.
            &&[self.shift,self.recovery,self.invuln,self.energy,self.curb].iter().all(|&v|(0.0..=15.).contains(&v))
    }
}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum Highlight{Pass,Impact,Boost,Jump,Stomp,Upper,Spin,Evade,Drift,Finish}
#[derive(Default,Clone)]
pub struct Replay{
    frames:VecDeque<[State;GRID]>,pub start:f32,
    pub moments:Vec<(f32,Highlight)>,
    changes:VecDeque<(i32,Lines)>,
}
impl Replay {
    pub fn record(&mut self,f:&Field){
        if f.tick%4!=0{return}
        if self.frames.is_empty(){self.start=f.time();}
        if self.frames.len()>=SAMPLES{
            self.frames.pop_front();
            self.start=(f.tick-4*(SAMPLES as i32-1))as f32*DT;
        }
        self.frames.push_back(std::array::from_fn(|i|State::capture(&f.cars[i])));
        if let Some(lines)=f.special.lines&&self.changes.back().is_none_or(|&(_,p)|p!=lines){
            self.changes.push_back((f.tick,lines));
            let head=f.tick-4*(self.frames.len()as i32-1);
            while self.changes.get(1).is_some_and(|&(at,_)|at<=head){self.changes.pop_front();}
        }
    }
    pub fn truncate(&mut self,time:f32){
        while !self.frames.is_empty()&&self.start+self.len()>time+0.004{self.frames.pop_back();}
        while self.changes.back().is_some_and(|&(at,_)|at as f32*DT>time+0.004){self.changes.pop_back();}
    }
    pub(crate) fn lines_at(&self,time:f32)->Option<(&Lines,i32)>{
        let tick=((self.start+time)/DT).round()as i32;
        let n=self.changes.partition_point(|&(t,_)|t<=tick);
        self.changes.get(n.saturating_sub(1)).map(|(_,p)|(p,tick))
    }
    pub fn len(&self)->f32{self.frames.len().saturating_sub(1) as f32*4.*DT}
    pub fn show(&self,time:f32,f:&mut Field){
        if self.frames.len()<2{return}
        let idx=time*30.;let i=(idx as usize).min(self.frames.len()-2);
        f.tick=((self.start+time)/DT).round()as i32;
        if let Some((lines,_))=self.lines_at(time){f.special.lines=Some(*lines);}
        for id in 0..f.count{
            let a=self.frames[i][id];let b=self.frames[i+1][id];
            let c=&mut f.cars[id];
            let t=(idx-i as f32).clamp(0.,1.);
            a.pose.interpolate(&b.pose,t,c,4.*DT);
            let v=if t<0.5{a}else{b};
            c.hits=v.hits;c.shift=v.shift;c.recovery=v.recovery;c.invuln=v.invuln;c.energy=v.energy;c.curb=v.curb;
            c.rail=v.pose.rail>0.5;c.out_tick=v.out_tick;
            c.drift.charge=v.slide;c.drift.release=v.release;c.drift.awarded=v.tier as u8;c.arc.slingshot=v.slingshot;
            a.motion.show(b.motion,t,c);
        }
    }
    /// Read the tank half a second BEFORE contact. A winner's recorded
    /// fuel at the instant of impact already includes the attack refund.
    pub fn last_exchange(&self,me:usize,count:usize)->Option<Exchange>{
        let &(at,_)=self.moments.iter().rev().find(|(_,h)|matches!(h,Highlight::Stomp|Highlight::Upper|Highlight::Spin))?;
        let i=(at*30.).round()as usize;
        let result=self.frames.get(i)?.get(me)?.motion.clash();
        let before=self.frames.get(i.checked_sub(15)?)?[me];
        let opposite=match result{
            Clash::Stomp=>Clash::Crushed,Clash::Crushed=>Clash::Stomp,
            Clash::Upper=>Clash::Launched,Clash::Launched=>Clash::Upper,
            Clash::None=>return None
        };
        // In a pack more than one pair may collide on this tick. Ignore
        // lingering flash from earlier hits, then choose the closest match.
        let cars=&self.frames[i];
        let p=cars[me].pose;
        let rival=(0..count.min(GRID)).filter(|&id|{
            let (a,b)=(self.frames[i-1][id].motion,cars[id].motion);
            b.clash()==opposite&&(a.taken,a.stomps,a.uppers)!=(b.taken,b.stomps,b.uppers)
        }).min_by_key(|&id|{
            let q=cars[id].pose;
            ((q.s-p.s).abs()*100.+(q.lane-p.lane).abs()*187.)as u32
        }).unwrap_or(me);
        let side=if p.lane+cars[rival].pose.lane<0.{1.}else{-1.};
        Some(Exchange{at,result,fuel:before.energy,airborne:before.pose.air>0.,rival,side})
    }
    pub fn telemetry(&self,who:usize,at:f32)->Option<(f32,f32)>{
        let frame=self.frames.get((at*30.).round()as usize)?.get(who)?;
        Some((frame.pose.vx.hypot(frame.pose.vz)*3.6,frame.energy))
    }
    pub fn index(&mut self,me:usize,count:usize,finish:f32){
        self.moments.clear();
        let mut last_boost=self.start-14.;
        let priority=|event|match event{
            Highlight::Upper|Highlight::Stomp=>4,Highlight::Spin|Highlight::Evade=>3,
            Highlight::Impact|Highlight::Drift=>2,Highlight::Pass|Highlight::Jump=>1,_=>0
        };
        for i in 1..self.frames.len(){
            let now=self.start+i as f32/30.;
            if now<0.15||finish>0.&&now>finish{continue}
            let a=&self.frames[i-1];let b=&self.frames[i];
            let (was,is)=(a[me].motion,b[me].motion);
            let x=a[me].pose;let y=b[me].pose;
            let event=if is.uppers>was.uppers{Highlight::Upper}
            else if is.stomps>was.stomps{Highlight::Stomp}
            else if is.taken>was.taken{Highlight::Spin}
            else if is.evades>was.evades{Highlight::Evade}
            else if is.exits>was.exits&&b[me].tier>=2{Highlight::Drift}
            else if x.air==0.&&y.air>0.{
                Highlight::Jump
            }else if y.impact>0.35&&(x.impact<0.18||a[me].hits!=b[me].hits){
                Highlight::Impact
            }else if (0..count).any(|j|j!=me&&a[j].out_tick==0&&x.s<a[j].pose.s&&y.s>=b[j].pose.s){
                Highlight::Pass
            }else if now-last_boost>9.&&x.boost<0.44&&y.boost>=0.44{
                last_boost=now;Highlight::Boost
            }else{continue};
            let key=priority(event);
            if key<3&&(now<1.3||finish>0.&&now>finish-2.6){continue}
            // Tag the strike, even if a jump, overtake or impact occurred in
            // the lead-in. A second hit in a combo stays independently seekable.
            if let Some(&(at,old))=self.moments.last(){
                let delta=now-self.start-at;
                if delta<if key>=3&&priority(old)>=3{0.37}else{2.2}{
                    if key<=priority(old){continue}
                    self.moments.pop();
                }
            }
            self.moments.push((now-self.start,event));
        }
        let finish=if finish>0.{(finish-self.start).clamp(0.,self.len())}else{self.len()};
        self.moments.push((finish,Highlight::Finish));
    }
    pub fn skip_to(&self,cursor:f32,forward:bool)->f32{
        let seek=|at:f32|(at-1.64).max(0.);
        if forward{
            self.moments.iter().map(|m|seek(m.0)).find(|&v|v>cursor+0.24).unwrap_or(0.)
        }else{
            self.moments.iter().rev().map(|m|seek(m.0)).find(|&v|v<cursor-0.35).unwrap_or(0.)
        }
    }
}

#[derive(Serialize,Deserialize,Debug,Clone,Copy)]
pub struct Clip{
    pub setup:Setup,
    pub me:usize,pub place:usize,pub finish:f32,pub best:f32,
    pub start:f32,pub frames:usize,
    serial:u64,slot:usize,
    #[serde(skip)] legacy:bool,
    #[serde(skip)] version:u8,
}
impl Clip{
    pub fn duration(self)->f32{(self.frames-1)as f32/30.}
    fn header(file:&mut fs::File,slot:usize)->Option<Self>{
        let mut head=[0u8;8];file.read_exact(&mut head).ok()?;
        let len=u16::from_le_bytes([head[6],head[7]])as usize;
        let legacy=&head[..6]==OLD_MAGIC;
        let old_setup=legacy||&head[..6]==FLIGHT_MAGIC;
        if !old_setup&&&head[..6]!=V6_MAGIC&&&head[..6]!=MAGIC&&&head[..6]!=V5_MAGIC&&&head[..6]!=RULE_MAGIC||len>384{return None}
        let mut payload=[0u8;385];
        file.read_exact(&mut payload[..len]).ok()?;
        let mut used=len;
        if old_setup{
            // Earlier packed headers have the same fields up to the two drivers.
            type LegacySetup=(usize,bool,usize,usize,usize,crate::race::Mode,[Choice;2]);
            let (_,tail)=postcard::take_from_bytes::<LegacySetup>(&payload[..len]).ok()?;
            let offset=len-tail.len();
            payload.copy_within(offset..len,offset+1);
            payload[offset]=0; // Rule::Circuit
            used+=1;
        }
        let mut info:Self=postcard::from_bytes(&payload[..used]).ok()?;
        info.legacy=legacy;info.version=head[5]-b'0';
        if info.setup.rule==Rule::Breakline&&info.version<7{return None}
        if info.slot!=slot||!info.setup.valid()||info.me>=if info.setup.mode==crate::race::Mode::Duel{2}else{1}
            ||info.place>=info.setup.count()||!(2..=SAMPLES).contains(&info.frames)
            ||![info.start,info.finish,info.best].iter().all(|x|x.is_finite()&&x.abs()<1e7){return None}
        Some(info)
    }
    fn encode(self,replay:Replay)->Vec<u8>{
        let meta=postcard::to_allocvec(&self).expect("serializable replay header");
        let mut data=Vec::from(*MAGIC);
        data.extend((meta.len()as u16).to_le_bytes());data.extend(meta);
        let n=self.setup.count();
        let mut raw=Vec::with_capacity(n*size_of::<State>()*replay.frames.len());
        if self.setup.rule==Rule::Breakline{
            raw.extend((replay.changes.len()as u16).to_le_bytes());
            for event in &replay.changes{raw.extend(postcard::to_allocvec(event).expect("fixed-size line event"));}
        }
        for frame in &replay.frames{raw.extend_from_slice(bytemuck::cast_slice(&frame[..n]));}
        drop(replay);
        data.extend(compress_to_vec_zlib(&raw,1));
        data
    }
    fn decode(self,mut file:fs::File)->Option<Replay>{
        let mut buf=Vec::new();
        file.by_ref().take(LIMIT as u64+1).read_to_end(&mut buf).ok()?;
        if buf.len()>LIMIT{return None}
        let n=self.setup.count();
        let stride=match self.version{2=>28*4,3|4=>V4_STATE,5=>V5_STATE,6=>V6_STATE,_=>size_of::<State>()};
        let size=stride*n;
        let has_lines=self.setup.rule==Rule::Breakline;
        let extra=if has_lines{2+MAX_CHANGES*160}else{0};
        let data=decompress_to_vec_zlib_with_limit(&buf,self.frames*size+extra).ok()?;
        let mut raw=data.as_slice();
        let mut changes=VecDeque::new();
        if has_lines{
            let events=u16::from_le_bytes(raw.get(..2)?.try_into().ok()?)as usize;
            if !(1..=MAX_CHANGES).contains(&events){return None}
            raw=&raw[2..];
            let t=crate::track::Track::new(self.setup.track,self.setup.reverse);
            let end=(self.start/DT).round()as i32+4*self.frames as i32;
            let mut prev=i32::MIN;
            for _ in 0..events{
                let ((at,lines),rest)=postcard::take_from_bytes::<(i32,Lines)>(raw).ok()?;
                if at<=prev||at< -1000||at>end||!lines.valid(t.gates().len()*self.setup.laps,n){return None}
                prev=at;
                changes.push_back((at,lines));
                raw=rest;
            }
        }
        if raw.len()!=self.frames*size{return None}
        let mut frames=VecDeque::with_capacity(self.frames);
        for encoded in raw.chunks_exact(size){
            let mut frame=[State::zeroed();GRID];
            if self.legacy{
                for (state,old) in frame[..n].iter_mut().zip(encoded.chunks_exact(stride)){
                    let dest=bytemuck::bytes_of_mut(state);
                    dest[..22*4].copy_from_slice(&old[..22*4]);
                    dest[size_of::<Pose>()..V4_STATE].copy_from_slice(&old[22*4..]);
                }
            }else if self.version<7{
                for (state,old) in frame[..n].iter_mut().zip(encoded.chunks_exact(stride)){
                    bytemuck::bytes_of_mut(state)[..stride].copy_from_slice(old);
                }
            }else{bytemuck::cast_slice_mut(&mut frame[..n]).copy_from_slice(encoded);}
            if frame[..n].iter().any(|v|!v.valid()){return None}
            frames.push_back(frame);
        }
        let mut replay=Replay{frames,changes,start:self.start,moments:Vec::new()};
        replay.index(self.me,n,self.finish);
        Some(replay)
    }
}
#[derive(Default)]
pub struct Library{
    path:PathBuf,pub items:Vec<Clip>,writer:Option<JoinHandle<io::Result<()>>>,
}
impl Drop for Library{fn drop(&mut self){self.join();}}
impl Library{
    pub fn open(path:PathBuf)->Self{
        let mut lib=Self{path,items:vec![],writer:None};
        lib.refresh();
        lib
    }
    fn file(&self,slot:usize)->PathBuf{self.path.join(format!("race_{slot}.arp"))}
    fn refresh(&mut self){
        self.items=(0..CAPACITY).filter_map(|slot|Clip::header(&mut fs::File::open(self.file(slot)).ok()?,slot)).collect();
        self.items.sort_by_key(|m|std::cmp::Reverse(m.serial))
    }
    fn join(&mut self)->bool{
        let Some(task)=self.writer.take()else{return true};
        let ok=matches!(task.join(),Ok(Ok(())));
        if !ok{self.refresh();}
        ok
    }
    pub fn poll(&mut self)->bool{
        if self.writer.as_ref().is_some_and(JoinHandle::is_finished){return self.join();}
        true
    }
    pub fn add(&mut self,setup:Setup,me:usize,field:&Field,replay:&Replay)->bool{
        self.join();
        if replay.frames.len()<2{return false}
        let now=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis()as u64;
        let serial=self.items.first().map_or(now,|s|now.max(s.serial.saturating_add(1)));
        let slot=(0..CAPACITY).find(|i|!self.items.iter().any(|m|m.slot==*i)).unwrap_or_else(||self.items.last().unwrap().slot);
        let meta=Clip{setup,me,place:field.rank(me),finish:if field.cars[me].out_tick>0{field.cars[me].out_tick as f32*DT}else{field.clock[me].finish},best:field.clock[me].best,
            start:replay.start,frames:replay.frames.len(),serial,slot,legacy:false,version:7};
        let copy=replay.clone();
        let path=self.file(slot);
        let Ok(job)=std::thread::Builder::new().name("replay writer".into()).spawn(move||atomic_save(&path,&meta.encode(copy)))else{return false};
        self.writer=Some(job);
        self.items.retain(|m|m.slot!=slot);self.items.insert(0,meta);
        true
    }
    pub fn read(&mut self,i:usize)->Option<(Clip,Replay)>{
        if !self.join(){return None}
        let info=*self.items.get(i)?;
        let mut file=fs::File::open(self.file(info.slot)).ok()?;
        let head=Clip::header(&mut file,info.slot)?;
        if head.serial!=info.serial{return None}
        Some((head,head.decode(file)?))
    }
}

#[cfg(test)]
#[test]
fn archive_and_read_airborne_duel(){
    let setup=Setup{mode:crate::race::Mode::Duel,track:6,..Default::default()};
    let t=crate::track::Track::new(6,false);
    let mut field=Field::grid(&t,setup);
    let mut replay=Replay::default();
    for i in 0..65{
        field.tick=240+i*4;
        let c=&mut field.cars[1];
        c.s=450.+i as f32*2.;c.hits=8;
        if i>10{
            c.arc.airborne=(i-10)as f32/30.;
            c.arc.height=14.;c.arc.vz=12.;
            c.arc.angles=[0.,0.2*i as f32%6.28,0.];c.arc.trick=2;
            c.arc.distance=(i-10)as f32*2.;
            c.arc.overdrive=true;c.arc.chain=if i>40{3}else{0};
        }
        replay.record(&field);
    }
    let entry=Clip{setup,me:1,place:0,finish:0.,best:0.,start:replay.start,
        frames:replay.frames.len(),serial:18,slot:4,legacy:false,version:7};
    let path=std::env::temp_dir().join(format!("astra-clip-{}-{}.arp",std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    let read=|data:&[u8]|->Option<Replay>{
        fs::write(&path,data).unwrap();
        let mut file=fs::File::open(&path).ok()?;
        let head=Clip::header(&mut file,4)?;
        head.decode(file)
    };
    let mut data=entry.encode(replay.clone());
    let show=read(&data).unwrap();
    assert_eq!(show.moments[0].1,Highlight::Jump);
    show.show(1.50,&mut field);
    let c=field.cars[1];
    assert!(c.arc.overdrive&&c.arc.chain==3);
    assert!((c.arc.height-14.).abs()<0.001&&(c.arc.start-470.).abs()<0.001);
    assert_eq!(c.arc.trick,2);
    // The last 2.0 file layout ended at the ring count. The additional
    // four bytes are absent on disk, including for subsequent cars/frames.
    let mut v6=data[..u16::from_le_bytes([data[6],data[7]])as usize+8].to_vec();
    v6[..6].copy_from_slice(V6_MAGIC);
    let mut old_raw=Vec::new();
    for frame in &replay.frames{
        for state in &frame[..2]{old_raw.extend_from_slice(&bytemuck::bytes_of(state)[..V6_STATE]);}
    }
    v6.extend(compress_to_vec_zlib(&old_raw,1));
    let restored=read(&v6).unwrap();
    restored.show(1.50,&mut field);
    assert_eq!(field.cars[1].act.evade.count,0);
    assert_eq!(field.cars[1].s,c.s);
    old_raw.clear();
    for frame in replay.frames{
        for state in &frame[..2]{
            let bytes=bytemuck::bytes_of(state);
            old_raw.extend_from_slice(&bytes[..22*4]);
            old_raw.extend_from_slice(&bytes[size_of::<Pose>()..V4_STATE]);
        }
    }
    data.truncate(u16::from_le_bytes([data[6],data[7]])as usize+8);
    data[..6].copy_from_slice(OLD_MAGIC);
    let offset=postcard::to_allocvec(&entry.setup).unwrap().len()+7;
    assert_eq!(data.remove(offset),0);
    let n=(data.len()-8)as u16;
    data[6..8].copy_from_slice(&n.to_le_bytes());
    data.extend(compress_to_vec_zlib(&old_raw,1));
    let old=read(&data).unwrap();
    old.show(1.50,&mut field);
    let d=field.cars[1];
    assert_eq!(d.s,c.s);assert_eq!(d.hits,c.hits);
    assert!(!d.flying()&&!d.arc.overdrive);
    data.truncate(data.len()-9);
    assert!(read(&data).is_none());
    fs::remove_file(path).unwrap();
}

#[test]
fn recorded_duel_keeps_roof_strikes_and_scrubs_without_stale_spin(){
    use crate::{car::{Input,action::Clash},track::Track};
    let t=Track::new(0,false);
    let s=Setup{mode:crate::race::Mode::Duel,..Default::default()};
    for counter in [false,true]{
        let mut f=Field::grid(&t,s);f.tick=480;
        f.cars[0].set_pose(&t,12.,0.,62.);
        f.cars[1].set_pose(&t,21.,0.,62.);
        let mut tape=Replay::default();
        let (win,lose)=if counter{(1,0)}else{(0,1)};
        for n in 0..320{
            tape.record(&f);
            let leap=|slide|Input{gas:1.,slide,..Default::default()};
            f.advance(&t,&s,[leap(n==0),leap(counter&&n==92)]);
        }
        let event=if counter{Highlight::Upper}else{Highlight::Stomp};
        tape.index(win,2,0.);
        let at=tape.moments.iter().find(|m|m.1==event).unwrap().0;
        tape.index(lose,2,0.);
        assert!(tape.moments.iter().any(|m|m.1==Highlight::Spin));
        tape.show(at+0.125,&mut f);
        let a=f.cars[win];let b=f.cars[lose];
        assert_eq!(a.act.clash,if counter{Clash::Upper}else{Clash::Stomp});
        assert_eq!(a.act.stomps+a.act.uppers,1);
        assert!(b.act.spin>0&&b.act.spin_angle().abs()>0.1&&b.act.guard>0);
        assert!(tape.frames.iter().all(|p|p[..2].iter().all(State::valid)));
        let mut damaged=State::capture(&a);damaged.motion.spin=240;assert!(!damaged.valid());
        tape.show(0.38,&mut f);
        assert!(f.cars[0].act.hop&&f.cars[0].road_height(&t)>1.);
        assert_eq!(f.cars[lose].act.taken,0);
        tape.show(0.,&mut f);
        assert!(f.cars[..2].iter().all(|c|!c.act.hop&&c.act.spin==0&&c.act.clash==Clash::None));
    }
}

#[test]
fn a_shattered_line_can_be_scrubbed_in_both_directions(){
    use crate::race::{Mode,breakline::LEAD};
    let t=crate::track::Track::new(0,false);
    let s=Setup{track:0,mode:Mode::Duel,rule:Rule::Breakline,laps:1,..Default::default()};
    let mut f=Field::grid(&t,s);
    let gate=t.gates()[0]as f32;
    f.cars[0].set_pose(&t,gate-LEAD-3.,2.,75.);
    f.cars[1].set_pose(&t,gate-LEAD-5.,-2.,75.);
    f.tick=144;
    let mut replay=Replay::default();
    let start=f;
    // The entry curves left. Actually steer onto the half we triggered.
    let drive=|field:&Field,jump:bool|{
        let c=field.cars[0];
        let lateral=c.vel.dot(t.road(c.s,c.lane).dir().perp());
        let sign=(2.83-c.lane-lateral*0.21)*0.54;
        let go=crate::car::Input{gas:1.,..Default::default()};
        [crate::car::Input{turn:sign.clamp(-1.,1.),slide:jump,..go},go]
    };
    let mut states=vec![];
    for _ in 0..610{
        if f.tick%4==0{
            replay.record(&f);
            states.push(f.special.lines.unwrap());
        }
        f.advance(&t,&s,drive(&f,false));
    }
    assert!(states.last().unwrap().broken>0,"{} {} {} {} {:?}",f.cars[0].s,f.cars[0].lane,f.cars[1].s,f.cars[1].lane,states.last());
    let mut library=Library::open(std::env::temp_dir().join(format!("astra-serial-lines-{}-{}",
        std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos())));
    assert!(library.add(s,0,&f,&replay));
    let (clip,loaded)=library.read(0).expect("line replay");
    assert_eq!((clip.version,clip.setup.rule),(7,Rule::Breakline));
    for i in (0..states.len()).rev().chain(0..states.len()){
        loaded.show(i as f32/30.,&mut f);
        assert_eq!(f.special.lines.unwrap(),states[i]);
    }
    replay.truncate(replay.start+0.1);
    assert!(replay.changes.iter().all(|(_,e)|e.broken==0));
    let mut other=start;
    for step in 0..610{
        if step>12{replay.record(&other);}
        let jump=(0.39..0.61).contains(&((gate-other.cars[0].s)/other.cars[0].speed()));
        other.advance(&t,&s,drive(&other,jump));
    }
    let state=replay.lines_at(replay.len()).unwrap().0;
    assert_eq!((state.broken,state.racers[0].vaults),(0,1));
    fs::remove_file(library.file(0)).unwrap();
    fs::remove_dir(library.path.clone()).unwrap();
}


