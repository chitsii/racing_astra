//! 120 Hz prediction, rollback and re-simulation. A packet contains the continuously
//! acknowledged prefix, then run-length coded, redundant inputs. No world geometry.
use crate::{car::Input,race::{Field,Setup},track::Track};
use std::collections::VecDeque;
mod anchor;
mod stream;
#[cfg(test)]mod combat;
pub const MAX_MESSAGE:usize=1101;
pub use anchor::RESULT;
const HISTORY:usize=256;
const MAX_LEAD:u32=100;
const MAX_INPUTS:u32=168;
const MAX_TICKS:u32=120*60*120;
#[derive(Clone,Copy,Debug,Default,Eq,PartialEq)]
struct Word([u8;4]);
impl Word{
    fn pack(x:Input)->Self {
        let flags=(x.slide as u8)|((x.up as u8)<<1)|((x.down as u8)<<2)|((x.analog as u8)<<3)
            |((x.boost as u8)<<4)|((x.reset as u8)<<5);
        Self([(x.turn.clamp(-1.,1.)*127.).round() as i8 as u8,(x.gas.clamp(0.,1.)*255.).round() as u8,
            (x.stop.clamp(0.,1.)*255.).round() as u8,flags])
    }
    fn unpack(self)->Input{
        let [dir,gas,stop,s]=self.0;
        Input{turn:(dir as i8 as f32/127.).max(-1.),gas:gas as f32/255.,stop:stop as f32/255.,
             slide:s&1!=0,up:s&2!=0,down:s&4!=0,analog:s&8!=0,boost:s&16!=0,reset:s&32!=0,ai:false}
    }
    fn hold(mut self)->Self{self.0[3]&=0b011001;self}
}
#[derive(Clone,Copy)]
struct Frame {
    number:u32, before:Field, local:Word, predicted:Word,
}
pub struct Sync {
    pub me:usize,
    checks:anchor::Checks,
    history:VecDeque<Frame>,
    inbox:Vec<(u32,Word)>,
    last:Word,
    pub head:u32, pub confirmed:u32, pub ack:u32,
    pub corrections:usize, pub max_rewind:u32,
    pub sent:u64,
    last_packet:u32,
    urgent:bool,
    pub last_remote:u32,
    dirty:Option<u32>,
}
impl Sync{
    pub fn new(me:usize)->Self{
        Self{me,checks:anchor::Checks::default(),history:VecDeque::with_capacity(HISTORY),inbox:vec![(u32::MAX,Word::default());HISTORY],
            last:Word::default(),head:0,confirmed:0,ack:0,corrections:0,max_rewind:0,sent:0,last_packet:0,urgent:false,last_remote:0,dirty:None}
    }
    fn word(&self,id:u32)->Option<Word>{
        let (n,v)=self.inbox[id as usize%HISTORY];
        (n==id).then_some(v)
    }
    fn pair(&self,local:Word,other:Word)->[Input;2]{
        let mut inputs=[Input::default();2];inputs[self.me]=local.unpack();inputs[1-self.me]=other.unpack();inputs
    }
    pub fn waiting(&self)->bool {self.head>=self.confirmed+MAX_LEAD || self.head>=self.ack+MAX_LEAD+32}
    pub fn advance(&mut self,field:&mut Field,t:&Track,s:&Setup,local:Input)->bool{
        self.reconcile(field,t,s);
        if self.waiting(){return false}
        let local=Word::pack(local);
        let prev=self.history.back().map_or(Word::default(),|p|p.local);
        // Send a jump on its first tick. Brake, nitro and double-steer
        // transitions can also shorten a packet interval. Small changes
        // of a stick are batched on the normal four-tick cadence.
        let edge=(local.0[3]&!prev.0[3])&0x31!=0;
        let zone=|w:Word|{
            let q=w.unpack();
            (q.turn< -0.42,q.turn>0.42,q.gas>0.53,q.stop>0.12,q.slide,q.boost)
        };
        self.urgent|=edge||self.head+1-self.last_packet>=2&&zone(prev)!=zone(local);
        let predicted=self.word(self.head).unwrap_or_else(||self.last.hold());
        self.last=predicted;
        if self.history.len()>=HISTORY{self.history.pop_front();}
        self.history.push_back(Frame{number:self.head,before:*field,local,predicted});
        field.advance(t,s,self.pair(local,predicted));
        self.head+=1;true
    }
    pub fn packet_due(&self)->bool{self.urgent||self.head-self.last_packet>=4}
    pub fn packet(&mut self)->Vec<u8>{
        self.urgent=false;self.last_packet=self.head;
        let from=self.ack.min(self.head.saturating_sub(10)).max(self.head.saturating_sub(MAX_INPUTS));
        let mut data=Vec::with_capacity(64);
        data.push(0x41);
        data.extend_from_slice(&from.to_le_bytes());
        data.extend_from_slice(&self.confirmed.to_le_bytes());
        let skip=self.history.len()-(self.head-from)as usize;
        stream::encode(&mut data,self.history.iter().skip(skip).map(|p|p.local));
        self.sent+=data.len() as u64;data
    }
    pub fn receive(&mut self,data:&[u8])->bool{
        if data.len()<10||data[0]!=0x41||data.len()>10+5*MAX_INPUTS as usize{return false}
        let start=u32::from_le_bytes(data[1..5].try_into().unwrap());
        let ack=u32::from_le_bytes(data[5..9].try_into().unwrap());
        let n=data[9]as u32;
        if n>MAX_INPUTS||start>MAX_TICKS||start+n>self.head+MAX_LEAD+8||ack>self.head{return false;}
        let mut unpacked=[Word::default();MAX_INPUTS as usize];
        if !stream::decode(&data[10..],&mut unpacked[..n as usize]){return false;}
        self.ack=self.ack.max(ack);
        self.last_remote=self.last_remote.max(start+n);
        for (id,&val) in unpacked[..n as usize].iter().enumerate(){
            let tick=start+id as u32;
            if tick>=self.confirmed&&self.word(tick).is_none(){
                self.inbox[tick as usize%HISTORY]=(tick,val);
                if tick<self.head{
                    let k=self.history.len()-(self.head-tick)as usize;
                    if self.history[k].predicted!=val{
                        self.dirty=Some(self.dirty.map_or(tick,|v|v.min(tick)));
                    }
                }
            }
        }
        while self.word(self.confirmed).is_some(){self.confirmed+=1;}
        true
    }
    pub fn reconcile(&mut self,field:&mut Field,t:&Track,s:&Setup){
        if self.dirty.is_some(){self.replay_dirty(field,t,s);}
        self.apply_repair(field,t,s);
    }
    fn replay_dirty(&mut self,field:&mut Field,t:&Track,s:&Setup){
        let Some(first)=self.dirty.take()else{return};
        let start=self.history.len()-(self.head-first)as usize;
        self.corrections+=1;self.max_rewind=self.max_rewind.max(self.head-first);
        *field=self.history[start].before;
        let mut prev=if start>0{self.history[start-1].predicted}else{Word::default()};
        for k in start..self.history.len(){
            let f=self.history[k];
            let actual=self.word(f.number).unwrap_or_else(||prev.hold());
            self.history[k].predicted=actual;
            self.history[k].before=*field;
            field.advance(t,s,self.pair(f.local,actual));
            prev=actual;
        }
        self.last=prev;
    }
    pub fn settled(&self,field:&Field)->Field{*self.known(field)}
    pub fn known<'a>(&'a self,field:&'a Field)->&'a Field{
        if self.confirmed>=self.head{field}
        else{&self.history[self.history.len()-(self.head-self.confirmed)as usize].before}
    }
}

#[cfg(test)]
mod tests{
    use super::*;use crate::{race::Mode,car::DT};
    use crate::race::Rule;
    #[test]fn jitter_and_loss(){simulate(0,false,Rule::Circuit)}
    #[test]fn race_rules_under_loss(){
        for rule in [Rule::Rush,Rule::Battle,Rule::Breakline]{
            for (route,back) in [(0,false),(6,false),(7,true),(8,true),(crate::track::CASCADE,false),(crate::track::TYPHOON,true)]{
                simulate(route,back,rule)
            }
        }
    }
    #[test]fn stunts_under_loss(){
        for route in crate::track::ROAD_COUNT..crate::track::TRACK_COUNT{
            for rev in [false,true]{simulate(route,rev,Rule::Circuit);}
        }
    }
    fn simulate(track:usize,reverse:bool,rule:Rule){
        use crate::profile::Replay;
        let mut replay=[Replay::default(),Replay::default()];let mut next=[0;2];
        let mut markers=vec![];
        let t=Track::new(track,reverse);
        let s=Setup{mode:Mode::Duel,rule,track,reverse,laps:1,..Setup::default()};
        let mut fields=[Field::grid(&t,s);2];let mut oracle=fields[0];
        let mut peers=[Sync::new(0),Sync::new(1)];
        let mut queue:Vec<(usize,usize,Vec<u8>)>=vec![];
        let mut seed=198012u32;
        let mut random=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed>>8};
        let mut tick=0;
        let mut impacts=0;
        while tick<12_600||!oracle.finished(0)||!oracle.finished(1)||tick%4!=0{
            assert!(tick<120*349,"race stalled at track {track} reverse={reverse}");
            if tick%4==0{markers.push(oracle.cars[0]);}
            let now=oracle.time();
            let mut input=[Input::default();2];
            for (i,c) in oracle.cars[..2].iter_mut().enumerate(){
                let mut probe=*c;
                let guide=probe.driver(&t,&[],0,0.89+i as f32*0.05,0.,now);
                let mut x=Input{gas:guide.gas,stop:guide.stop,turn:(guide.turn*9.8).clamp(-1.,1.),analog:true,boost:guide.boost,..Default::default()};
                if c.flying(){
                    x.slide=true;x.boost=i==1;
                    x.turn=if c.arc.turns==0{-1.}else{0.};
                }
                if (510..635).contains(&tick) {x.turn=if i==0{1.}else{-1.}}
                input[i]=x;
            }
            oracle.advance(&t,&s,input.map(|x|Word::pack(x).unpack()));
            if oracle.cars[0].impact>0.2{impacts+=1;}
            queue.retain(|(ts,to,pkt)|{if *ts<=tick{assert!(peers[*to].receive(pkt));false}else{true}});
            for i in 0..2{
                assert!(peers[i].advance(&mut fields[i],&t,&s,input[i]));
                peers[i].record_into(&fields[i],&mut next[i],&mut replay[i]);
                if peers[i].packet_due(){
                    let data=peers[i].packet();
                    if random()%100>=14 && !(530..555).contains(&tick){
                        let delay=5+random()as usize%15;
                        queue.push((tick+delay,1-i,data));
                    }
                }
            }
            tick+=1;
        }
        for i in 0..2 {
            let msg=peers[1-i].packet();peers[i].receive(&msg);
            peers[i].reconcile(&mut fields[i],&t,&s);
            assert_eq!(peers[i].confirmed,peers[i].head);
            assert_eq!(fields[i].special,oracle.special);
            assert!(fields[i].special.valid(&s,&t));
            if rule==Rule::Battle{assert!(oracle.special.passed>0);}
            if rule==Rule::Breakline{
                let lines=oracle.special.lines.unwrap();
                assert_eq!(lines.armed as usize,t.gates().len());
                assert_eq!(lines.racers[i].next,lines.armed);
            }
            if rule==Rule::Rush{assert!(oracle.special.charges[0].next>0);}
            peers[i].record_into(&fields[i],&mut next[i],&mut replay[i]);
            assert!((replay[i].len()-tick as f32*DT).abs()<0.001);
            let mut recorded=fields[i];
            for (k,c) in markers.iter().enumerate(){
                replay[i].show(k as f32/30.,&mut recorded);
                let a=recorded.cars[0];
                assert!((a.s-c.s).abs()<0.002&&(a.lane-c.lane).abs()<0.001);
                assert_eq!(a.hits,c.hits);
                assert!((a.arc.height-c.arc.height).abs()<0.002,"unconfirmed flight frame {k} {} vs {}",a.arc.height,c.arc.height);
                for q in 0..3{assert!(crate::track::angle_wrap(a.arc.angles[q]-c.arc.angles[q]).abs()<0.002);}
            }
            for j in 0..2{
                let a=fields[i].cars[j];let b=oracle.cars[j];
                assert_eq!(a.s,b.s);assert_eq!(a.lane,b.lane);assert_eq!(a.vel,b.vel);
                assert_eq!(a.arc.jumps,b.arc.jumps);assert_eq!(a.arc.tricks,b.arc.tricks);
                assert_eq!(a.arc.height,b.arc.height);assert_eq!(a.arc.rings,b.arc.rings);
                assert_eq!(a.arc.pads,b.arc.pads);assert_eq!(a.energy,b.energy);
                assert_eq!(fields[i].clock[j].finish,oracle.clock[j].finish);
            }
            println!("track {track} reverse {reverse} peer {i} {:.0} bytes/s application payload, corrections {} max {} ticks, impacts {impacts}",peers[i].sent as f32/(tick as f32*DT),peers[i].corrections,peers[i].max_rewind);
        }
        assert!(impacts>0||t.extreme());
        if t.extreme(){
            let c=&oracle.cars[0];
            println!("stunts {track} {reverse}: {}m, {} flights, {} tricks, {} rings, {} pads",c.s,c.arc.jumps,c.arc.tricks,c.arc.rings,c.arc.pads);
            assert!(c.arc.pads>0);
            if !t.magnetic(){assert!(c.arc.jumps>1&&c.arc.tricks>0);}
        }
    }
}

#[cfg(test)]
mod recovery{
    use super::*;
    use crate::race::{Mode,COUNTDOWN};
    fn input(tick:u32,i:usize)->Input{
        Input{
            gas:if tick<410{0.}else{1.},
            turn:((tick as f32*(0.051+i as f32*0.011)).sin()*0.314).clamp(-1.,1.),
            analog:true,boost:tick>=832&&tick<1580,..Input::default()
        }
    }
    #[test]
    fn interrupted_link(){
        let t=Track::new(1,true);
        let s=Setup{mode:Mode::Duel,weather:2,..Default::default()};
        let mut f=[Field::grid(&t,s);2];
        let mut oracle=f[0];
        let mut p=[Sync::new(0),Sync::new(1)];
        let mut stalled=[0;2];
        let mut jammed=false;
        let mut packets=0;
        let mut anchors=0;
        let mut delayed:VecDeque<(usize,usize,Vec<u8>)>=VecDeque::new();
        for wall in 0..7100{
            while delayed.front().is_some_and(|a|a.0<=wall){
                let (_,j,b)=delayed.pop_front().unwrap();
                if !p[j].receive(&b){p[j].sideband(&b,&t,&s);}
                p[j].reconcile(&mut f[j],&t,&s);
            }
            for i in 0..2{
                if i==0&&(4141..4310).contains(&wall){continue}
                let tick=p[i].head;
                if tick<5800&&!p[i].advance(&mut f[i],&t,&s,input(tick,i)){stalled[i]+=1;}
                if !jammed&&i==1&&tick==1500{
                    // Model the guest running with a slightly different floating-point result.
                    // Corrupt the confirmed prefix, so replay of predicted
                    // inputs alone cannot undo the divergence.
                    let present=p[i].confirmed.min(p[i].head);
                    let index=p[i].history.len()-(p[i].head-present)as usize;
                    if index<p[i].history.len(){
                        let state=&mut p[i].history[index].before;
                        state.cars[0].s+=0.77;
                        state.cars[1].lane-=0.13;
                        p[i].dirty=Some(present);
                        p[i].reconcile(&mut f[i],&t,&s);
                    }else{
                        f[i].cars[0].s+=0.77;
                        f[i].cars[1].lane-=0.13;
                    }
                    jammed=true;
                }
                if wall%4!=0{continue}
                let mut frames=vec![p[i].packet()];
                if let Some(extra)=p[i].maintenance(&f[i]){
                    if i==0{
                        assert!(extra.len()<=1101);
                        println!("repair {}, {} bytes",anchors,extra.len());
                        anchors+=1;
                        // Lose the first correction. A later discrepancy must retry it.
                        if anchors==1{continue}
                    }else{
                        assert_eq!(extra.len(),9);
                    }
                    frames.push(extra);
                }
                let lost=(i==1&&(650..933).contains(&wall))||(2550..2790).contains(&wall)||wall%52==8;
                if !lost{
                    for bytes in frames{
                        assert!(bytes.len()<900);
                        delayed.push_back((wall+12,1-i,bytes));packets+=1;
                    }
                }
            }
        }
        for tick in 0..5800{
            oracle.advance(&t,&s,[0,1].map(|i|Word::pack(input(tick,i)).unpack()));
        }
        println!("recovered after {:?} stalled ticks; {packets} delivered, {} repairs applied",stalled,p[1].checks.repairs);
        assert!(jammed&&stalled.iter().all(|&n|n>=200));
        assert!(anchors>=2&&p[1].checks.repairs>=1);
        for i in 0..2{
            assert_eq!(p[i].head,5800);assert_eq!(p[i].confirmed,p[i].head);
            for j in 0..2{
                assert_eq!(f[i].cars[j].s,oracle.cars[j].s);
                assert_eq!(f[i].cars[j].vel,oracle.cars[j].vel);
                assert_eq!(f[i].cars[j].lane,oracle.cars[j].lane);
            }
        }
    }
    #[test]
    fn reject_invalid_anchors(){
        let t=Track::new(2,false);
        let s=Setup{mode:Mode::Duel,laps:1,..Default::default()};
        let mut f=Field::grid(&t,s);
        let sender=Sync::new(0);let mut guest=Sync::new(1);
        f.tick=120*106;guest.head=(f.tick+COUNTDOWN)as u32;
        assert!(sender.result_packet(&f).is_none());
        f.clock[0].finish=101.011;f.clock[0].laps=1;
        f.clock[1].finish=101.012;f.clock[1].laps=1;f.sort();
        let data=sender.result_packet(&f).unwrap();
        let expected=guest.result(&data,&t,&s,&f).unwrap();
        assert_eq!(expected.rank(0),0);
        assert_eq!(expected.clock[1].finish,f.clock[1].finish);
        for i in 0..data.len(){assert!(guest.result(&data[..i],&t,&s,&f).is_none());}
        for corrupt in [0,1,2,3,4]{
            let mut bad=f;
            match corrupt{
                0=>bad.cars[1].lane=f32::NAN,
                1=>bad.cars[0].model=87,
                2=>bad.cars[1].gear=i32::MIN,
                3=>bad.cars[1].vel.x=f32::INFINITY,
                _=>bad.clock[1].sector=41
            }
            let bytes=sender.result_packet(&bad).unwrap();
            assert!(guest.result(&bytes,&t,&s,&f).is_none());
        }
        println!("final two-car message: {} bytes",data.len());
    }
}

#[cfg(test)]
#[test]
#[ignore]
fn contact_report(){
    use crate::{game::Game,race::{Mode,Rule}};
    for track in [8,11]{
        let mut g=Game::new(Default::default(),false);
        let mut setup=Setup{mode:Mode::Duel,laps:1,track,rule:Rule::Battle,weather:4,reverse:true,..Default::default()};
        for k in 0..2{
            setup.players[k].model=4-k;
            setup.players[k].mods.tune=crate::car::tune::PRESETS[1+k].1;
        }
        g.track=Track::new(track,true);g.field=Field::grid(&g.track,setup);g.event=setup;
        let mut hard=0;
        let mut scrape=0;
        let mut rubs=0;let mut boosts=0;let mut ranks=0;
        for _ in 0..30000{
            let input=std::array::from_fn(|k|{g.me=k;Word::pack(crate::probe::autopilot(&g)).unpack()});
            let old=g.field.cars[0];let was_behind=old.s<g.field.cars[1].s;
            g.field.advance(&g.track,&setup,input);
            let (a,b)=(g.field.cars[0],g.field.cars[1]);
            if a.contact_age<0.01{scrape+=1;}
            if old.contact_age>0.26&&a.contact_age<crate::car::DT{rubs+=1;}
            if a.arc.slingshot>old.arc.slingshot{boosts+=1;}
            if was_behind&&a.s>=b.s{ranks+=1;}
            if old.hits!=a.hits{
                if a.impact>0.24{hard+=1;}
                println!("TOUCH {track} {:0.3} {:0.0} gap={:0.2} side={:0.2} closing={:0.2} scrape={:0.3} impact={:0.3} last={:0.2} {}",
                    g.field.time(),a.s,b.s-a.s,b.lane-a.lane,(old.vel-b.vel).length(),a.scrape,a.impact,old.contact_age,if a.rail{"wall"}else{"car"});
            }
            if g.field.finished(0)&&g.field.finished(1){break}
        }
        let f=g.field;
        println!("CONTACTS {track} hits={} hard={hard} rubs={rubs} boosts={boosts} ranks={ranks} scraping={:0.2}s t={:?}",f.cars[0].hits,scrape as f32/120.,[f.clock[0].finish,f.clock[1].finish]);
        assert!(f.finished(0)&&f.finished(1));
    }
}

