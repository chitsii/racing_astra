//! Detect numerical divergence using a small digest of *confirmed* physics.
//! The host only transmits the two-car state if it differs, and at the finish.
use super::*;
use crate::{car::Car,race::{COUNTDOWN,Technique,Timer}};
use serde::{Serialize,Deserialize};
use std::hash::{Hash,Hasher,DefaultHasher};

const CHECK:u8=0x43;
const REPAIR:u8=0x44;
pub const RESULT:u8=0x45;
const PERIOD:u32=96;

#[derive(Clone,Copy,Debug,Serialize,Deserialize)]
struct Anchor{
    frame:u32,
    cars:[Car;2],clocks:[Timer;2],skill:[Technique;2],special:crate::race::Special,
}
impl Anchor{
    fn capture(f:&Field)->Self{
        Self{frame:(f.tick+COUNTDOWN)as u32,cars:[f.cars[0],f.cars[1]],
            clocks:[f.clock[0],f.clock[1]],skill:f.skill,special:f.special}
    }
    fn install(&self,f:&mut Field){
        f.tick=self.frame as i32-COUNTDOWN;
        f.cars[..2].copy_from_slice(&self.cars);
        f.clock[..2].copy_from_slice(&self.clocks);
        f.skill=self.skill;f.special=self.special;
        f.sort();
    }
    fn serialize(&self,kind:u8)->Option<Vec<u8>>{
        let mut tmp=[0;MAX_MESSAGE-1];
        let data=postcard::to_slice(self,&mut tmp).ok()?;
        let mut msg=Vec::with_capacity(1+data.len());
        msg.push(kind);msg.extend_from_slice(data);Some(msg)
    }
    fn parse(bytes:&[u8],head:u32,t:&Track,s:&Setup)->Option<Self>{
        if bytes.len()>MAX_MESSAGE||bytes.len()<2{return None}
        let (a,tail)=postcard::take_from_bytes::<Self>(&bytes[1..]).ok()?;
        if !tail.is_empty()||!a.special.valid(s,t)||a.frame>MAX_TICKS||a.frame.abs_diff(head)>HISTORY as u32-2{return None}
        // Only fixed-size records enter the prediction history. Check every index
        // and numeric field before exposing the state to physics, GPU or audio.
        for i in 0..2{
            let c=a.cars[i];let v=s.players[i];let timer=a.clocks[i];
            if !c.act.valid()||c.act.evade.target().is_some_and(|k|k>=2||k==i)||!c.arc.valid()||!c.drift.valid()||
               (c.act.hop||c.act.thrust)&&!c.flying()||c.act.hop&&(c.arc.airborne>1.69||c.arc.height>4.15)||
               c.model!=v.model||c.livery!=v.livery||c.paint!=v.paint||c.mods!=v.mods||
               !matches!(c.gear,-1|1..=7)||timer.sector>=3||timer.laps>s.laps||
               c.lane.abs()>t.wall+0.01||c.s.abs()>1_000_000.||c.speed()>215.||
               c.touch.abs().max_element()>8500.||c.yaw.abs()>3.15||c.rpm>12000.||
               !(0. ..=1.001).contains(&c.energy)||c.omega.abs()>4.||
               c.steer.abs()>1.1||c.invuln>3.||c.shift>0.3||timer.finish<0.||
               (timer.finish>0.)!=(timer.laps==s.laps)||a.skill[i].count>8{return None}
            let data=[c.lane,c.yaw,c.s,c.vel.x,c.vel.y,c.omega,c.steer,c.axle,c.roll,c.pitch,c.heave,
                c.rpm,c.rev,c.shift,c.gas,c.brake,c.slip,c.skid,c.impact,c.curb,c.invuln,c.lat_g,c.lon_g,
                c.steer_cmd,c.pass,c.avoid_timer,c.stuck,c.recovery,c.style,c.launch,c.energy,c.boost,c.draft,
                c.scrape,c.touch.x,c.touch.y,c.contact_age,timer.start,timer.lap_start,timer.sector_start,
                timer.last_split,timer.last_lap,timer.best,timer.finish,timer.split_at,a.skill[i].at];
            if data.iter().chain(&timer.times).chain(&timer.best_split).any(|v|!v.is_finite()||v.abs()>1_100_000.){return None}
            if [c.roll,c.pitch,c.heave,c.rev,c.gas,c.brake,c.skid,c.impact,c.curb,c.steer_cmd,c.boost,c.scrape,c.draft]
                .iter().any(|v|v.abs()>1.1){return None}
        }
        Some(a)
    }
}
/// Compare at centimetre / millisecond precision, ignoring cosmetic oscillators.
fn fingerprint(f:&Field)->u32{
    let mut hash=DefaultHasher::new();
    f.tick.hash(&mut hash);f.special.hash(&mut hash);
    for i in 0..2{
        let c=&f.cars[i];let t=&f.clock[i];
        c.act.hash(&mut hash);
        for n in [c.s*100.,c.lane*100.,c.yaw*2000.,c.vel.x*100.,c.vel.y*100.,
            c.omega*1000.,c.energy*1000.,c.drift.charge*100.,c.drift.release*100.,c.arc.draft_clock*100.,c.arc.slingshot*100.,c.arc.height*100.,c.arc.vz*100.,c.arc.pad*1000.,c.arc.phase*1000.,t.lap_start*1000.,t.finish*1000.]{
            (n.round()as i32).hash(&mut hash)
        }
        (c.arc.last_tile,c.drift.exits,c.drift.awarded,c.boost_empty,c.arc.held).hash(&mut hash);
        (c.gear,t.laps,t.sector,f.skill[i].total,c.arc.trick,c.arc.tricks,c.arc.rings,c.arc.pads,c.arc.overdrive).hash(&mut hash);
    }
    hash.finish() as u32
}

#[derive(Default)]
pub(super) struct Checks{
    sent:u32,compared:u32,installed:u32,
    digest:Option<(u32,u32)>,
    repair:Option<Anchor>,
    pub sent_bytes:u64,pub repairs:usize,
}

impl Sync{
    /// Commit only confirmed samples. A skipped or late datagram may confirm
    /// several video frames at once. None of the speculative poses are saved.
    pub fn record_into(&self,field:&Field,next:&mut u32,replay:&mut crate::profile::Replay){
        let last=self.confirmed.min(self.head);
        while *next<=last{
            if let Some(f)=self.at(field,*next){replay.record(f);}
            *next+=4;
        }
    }
    /// The same ordered, corrected commands used for scoring. A local
    /// rehearsal never needs extra bytes or access to the peer's profile.
    pub(crate) fn visit_confirmed(&self,end:&Field,cursor:&mut u32,mut take:impl FnMut(&Field,[super::Input;2])){
        let limit=self.confirmed.min(self.head);
        *cursor=(*cursor).max(self.head.saturating_sub(self.history.len() as u32));
        while *cursor<limit{
            let slot=self.history.len()-(self.head-*cursor)as usize;
            let frame=&self.history[slot];
            if let Some(after)=self.at(end,*cursor+1){
                take(after,self.pair(frame.local,frame.predicted));
            }
            *cursor+=1;
        }
    }
    fn at<'a>(&'a self,f:&'a Field,n:u32)->Option<&'a Field>{
        if n==self.head{return Some(f)}
        let offset=(self.head.checked_sub(n)?)as usize;
        self.history.get(self.history.len().checked_sub(offset)?).map(|p|&p.before)
    }
    /// One 9-byte datagram every 800 ms in a healthy session.
    pub fn maintenance(&mut self,f:&Field)->Option<Vec<u8>>{
        let stable=self.head.min(self.confirmed);
        let mut msg;
        if self.me==1{
            if stable<self.checks.sent+PERIOD{return None}
            self.checks.sent=stable;
            let id=fingerprint(self.at(f,stable)?);
            msg=Vec::with_capacity(9);msg.push(CHECK);
            msg.extend_from_slice(&stable.to_le_bytes());msg.extend_from_slice(&id.to_le_bytes());
        }else{
            let (number,id)=self.checks.digest?;
            if stable<number{return None}
            self.checks.digest=None;
            self.checks.compared=number;
            let local=self.at(f,number)?;
            if id==fingerprint(local){return None}
            msg=Anchor::capture(self.at(f,stable)?).serialize(REPAIR)?;
        }
        self.checks.sent_bytes+=msg.len()as u64;
        Some(msg)
    }
    pub fn sideband(&mut self,data:&[u8],t:&Track,s:&Setup)->bool{
        match data.first(){
            Some(&CHECK) if self.me==0&&data.len()==9=>{
                let n=u32::from_le_bytes(data[1..5].try_into().unwrap());
                let sig=u32::from_le_bytes(data[5..9].try_into().unwrap());
                if n>self.checks.compared+PERIOD/2&&n<=self.head&&self.head-n<HISTORY as u32&&
                    self.checks.digest.is_none_or(|v|n>v.0){self.checks.digest=Some((n,sig));}
            }
            Some(&REPAIR) if self.me==1=>{
                if let Some(a)=Anchor::parse(data,self.head,t,s)&&a.frame>self.checks.installed&&
                    a.frame<=self.head&&self.checks.repair.is_none_or(|v|a.frame>v.frame){
                    self.checks.repair=Some(a);
                    return true
                }
            }
            _=>()
        }
        false
    }
    pub(super) fn apply_repair(&mut self,f:&mut Field,t:&Track,s:&Setup){
        let Some(a)=self.checks.repair else{return};
        if a.frame>self.confirmed{return}
        self.checks.repair=None;
        let lag=(self.head-a.frame) as usize;
        if lag>self.history.len(){return}
        let begin=self.history.len()-lag;
        a.install(f);
        for i in begin..self.history.len(){
            let tick=&mut self.history[i];
            tick.before=*f;
            let pair=(tick.local,tick.predicted);
            f.advance(t,s,self.pair(pair.0,pair.1));
        }
        self.checks.installed=a.frame;
        self.checks.repairs+=1;
    }
    pub fn result_packet(&self,f:&Field)->Option<Vec<u8>>{
        if self.me!=0||!f.duel_finished(){return None}
        Anchor::capture(f).serialize(RESULT)
    }
    pub fn result(&self,data:&[u8],t:&Track,s:&Setup,f:&Field)->Option<Field>{
        if self.me!=1||data.first()!=Some(&RESULT){return None}
        let a=Anchor::parse(data,self.head,t,s)?;
        let mut field=*f;
        a.install(&mut field);
        field.duel_finished().then_some(field)
    }
}
#[cfg(test)]
mod envelope{
    use super::*;
    use crate::race::{Mode,Rule};
    #[test]
    fn invalid_motion_never_reaches_the_camera_or_mixer(){
        let s=Setup{mode:Mode::Duel,..Default::default()};
        let t=Track::new(0,false);
        let field=Field::grid(&t,s);
        let valid=Anchor::capture(&field);
        for id in 0..10{
            let mut a=valid;
            let c=&mut a.cars[id%2];
            match id{
                0=>c.arc.launch=f32::NAN,
                1=>c.arc.tap=f32::INFINITY,
                2=>c.arc.last_tile=Some(i32::MAX),
                3=>c.act.hop=true,
                4=>c.act.arm=1,
                5=>c.act.spin=6,
                6=>c.act.thrust=true,
                7=>c.act.flash=137,
                8=>{c.act.hop=true;c.arc.airborne=0.02;c.arc.height=29.;}
                _=>c.act.slide=2,
            }
            let data=a.serialize(REPAIR).unwrap();
            assert!(Anchor::parse(&data,0,&t,&s).is_none(),"{id}");
        }
    }
    #[test]
    fn rule_snapshots_fit_a_datagram(){
        for rule in [Rule::Rush,Rule::Battle,Rule::Circuit,Rule::Breakline]{
            let t=Track::new(8,false);
            let s=Setup{mode:Mode::Duel,laps:9,track:8,rule,..Default::default()};
            let mut f=Field::grid(&t,s);
            f.tick=238000;
            for i in 0..2{
                f.cars[i].arc.pads=475;
                f.cars[i].arc.tricks=164;
                f.cars[i].arc.rings=159;
                f.cars[i].hits=674;
                f.cars[i].act.hops=1234;
                f.cars[i].act.stomps=231;
                f.cars[i].act.uppers=314;
                f.cars[i].act.taken=545;
                f.cars[i].act.evade.count=413;
                f.cars[i].drift.exits=507;
                f.cars[i].arc.last_tile=Some(1042);
                f.cars[i].arc.jumps=238;
                f.skill[i].total=161;
                f.clock[i].finish=1970.+i as f32;
                f.clock[i].laps=9;
                if rule==Rule::Rush{
                    let c=&mut f.special.charges[i];
                    c.next=t.cells()*9;c.hits=c.next-1;c.at=f.tick-10;c.best=3;c.gain=100;
                }
            }
            if rule==Rule::Battle{
                f.special.flags=u64::MAX>>1;f.special.points=[0,72];
                f.special.passed=63;f.special.at=f.tick-160;
            }
            if let Some(lines)=&mut f.special.lines{
                lines.armed=(t.gates().len()*s.laps)as u8;
                lines.right=(1<<lines.armed)-1;
                lines.broken=lines.right;
                for (i,r) in lines.racers[..2].iter_mut().enumerate(){
                    r.next=lines.armed;
                    r.smashes=lines.armed/2+(i as u8)*(lines.armed%2);
                    r.outcome=crate::race::breakline::Outcome::Smash;
                    r.at=f.tick-33;
                }
            }
            let anchor=Anchor::capture(&f);
            let data=anchor.serialize(RESULT).unwrap();
            println!("Complete {rule:?} terminal datagram {} bytes",data.len());
            assert!(data.len()<if rule==Rule::Breakline{940}else{840});
            let agree=Anchor::parse(&data,anchor.frame,&t,&s).expect("valid snapshot");
            assert_eq!(f.special,agree.special);
            let mut wrong=s;wrong.rule=s.rule.next(1);
            assert!(Anchor::parse(&data,anchor.frame,&t,&wrong).is_none());
        }
    }
}
