use crate::{car::{Car, Input, GRID, Assist, DT, Peer, contact},track::Track};
use serde::{Serialize,Deserialize};
use std::cmp::Ordering;

pub mod special;
pub mod breakline;
mod knockout;
mod pursuit;
pub use knockout::Cuts;
#[cfg(test)]mod traffic;
pub use special::{Rule,Special};

pub const COUNTDOWN:i32=420;
pub const DRIVERS:[&str;8]=["YOU","M. KATO","L. HART","A. ROSSI","S. VALE","Y. LIN","R. DUVAL","N. REED"];
pub const POINTS:[i32;8]=[25,18,15,12,10,8,6,4];
// Append to this table to preserve the series indices in existing profiles.
pub type Round=(usize,usize,bool); // circuit, weather, reverse
pub const SERIES:[(&str,&[Round]);8]=[
    ("クラシック",&[(0,1,false),(1,2,false),(2,3,false)]),
    ("フロンティア",&[(3,0,false),(4,2,false),(5,4,false)]),
    ("ワールド・逆走",&[(1,3,true),(3,1,true),(0,0,true),(7,1,true),(5,5,true),(2,2,true),(4,4,true),(6,0,true),(8,4,true)]),
    ("エクストリーム",&[(6,0,false),(7,1,false),(8,4,false)]),
    ("オデッセイ",&[(9,1,false),(10,0,false),(11,4,false)]),
    ("オデッセイ・逆走",&[(11,1,true),(9,0,true),(10,4,true)]),
    ("クロスロード",&[(12,0,false),(13,2,false),(14,4,false)]),
    ("クロスロード・逆走",&[(14,5,true),(13,1,true),(12,3,true)]),
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode{#[default] Race, Cup, Trial, Duel, Mission(u8)}
impl Mode {
    pub fn label(self)->&'static str{match self{Self::Race=>"SINGLE RACE",Self::Cup=>"GRAND TOUR",Self::Trial=>"TIME ATTACK",Self::Duel=>"DUEL  /  P2P",Self::Mission(_)=>"CHALLENGES"}}
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Choice{
    pub model:usize,pub paint:usize,pub livery:usize,pub assist:Assist,
    #[serde(default)]pub mods:crate::car::Mods,
}
impl Choice{
    pub fn valid(&self)->bool{self.model<crate::car::CAR_COUNT&&self.paint<crate::car::PAINTS.len()&&self.livery<crate::car::LIVERIES.len()&&self.assist.steer<3&&self.mods.valid()}
}
impl Default for Choice {
    fn default()->Self {Self{model:0,paint:0,livery:0,mods:Default::default(),assist:Assist{steer:2,brake:false,manual:false}}}
}
#[derive(Clone,Copy,Debug,Serialize,Deserialize)]
pub struct Setup {
    pub track:usize,pub reverse:bool,pub weather:usize,pub laps:usize,pub difficulty:usize,
    pub mode:Mode,pub players:[Choice;2],
    #[serde(default)] pub rule:Rule,
}
impl Default for Setup{
    fn default()->Self{Self{track:0,reverse:false,weather:0,laps:2,difficulty:1,mode:Mode::Race,players:[Choice::default();2],rule:Rule::Circuit}}
}
pub const SKIES:usize=6;
impl Setup{
    pub fn mission(&self)->Option<&'static crate::challenge::Mission>{
        match self.mode{Mode::Mission(i)=>crate::challenge::MISSIONS.get(i as usize),_=>None}
    }
    pub fn valid(&self)->bool {
        !matches!(self.mode,Mode::Mission(i) if i as usize>=crate::challenge::COUNT)&&
        (self.rule==Rule::Circuit||self.mode==Mode::Race||self.mode==Mode::Duel&&self.rule.online()==self.rule) && self.track<crate::track::TRACK_COUNT && self.weather<SKIES && (1..=9).contains(&self.laps) && self.difficulty<4 && self.players.iter().all(Choice::valid)
    }
    pub fn rain(&self)->f32{[0.,0.,1.,0.24,0.,1.][self.weather]}
    pub fn count(&self)->usize{match self.mode{Mode::Duel=>2,Mode::Race if self.rule==Rule::Battle=>2,Mode::Trial=>1,Mode::Mission(_)=>self.mission().map_or(1,|m|m.count()),_=>GRID}}
}
#[derive(Default,Clone,Copy,Debug,Serialize,Deserialize)]
pub struct Timer {
    pub start:f32, pub lap_start:f32, pub sector_start:f32, pub sector:usize,
    pub last_split:f32,pub last_lap:f32,pub best:f32,pub finish:f32,pub laps:usize,
    pub split_at:f32, pub clean:bool, pub last_clean:bool, pub times:[f32;3],pub best_split:[f32;3],
}
impl Timer {
    fn update(&mut self,old:f32,s:f32,len:f32,now:f32,total:usize){
        if self.finish>0. || s<=old{return}
        let crossing=|mark:f32| now-DT*((s-mark)/(s-old)).clamp(0.,1.);
        if self.start<0. {
            if s>=0. {self.start=crossing(0.);self.lap_start=self.start;self.sector_start=self.start;self.clean=true;}
            return;
        }
        let gate=len*(self.laps as f32+(self.sector+1) as f32/3.);
        if s<gate{return;}
        let time=crossing(gate);
        self.last_split=time-self.sector_start;
        self.times[self.sector]=self.last_split;
        self.split_at=time;
        if self.clean && (self.last_split<self.best_split[self.sector] || self.best_split[self.sector]<=0.){
            self.best_split[self.sector]=self.last_split;
        }
        self.sector_start=time;
        self.sector+=1;
        if self.sector>=3{
            self.sector=0;self.laps+=1;
            self.last_lap=time-self.lap_start;self.last_clean=self.clean;
            if self.clean&&(self.best<=0.||self.last_lap<self.best){self.best=self.last_lap}
            self.lap_start=time;self.clean=true;
            if self.laps>=total {self.finish=time}
        }
    }
}
#[derive(Clone,Copy)]
#[derive(Debug,Serialize,Deserialize)]
pub struct Technique {
    release:i32, target:u8, earned:u8, lap:usize,
    pub perfect:bool,pub count:u8,pub at:f32,pub gain:u8,pub total:u16,
}
impl Default for Technique{
    fn default()->Self{Self{release:-COUNTDOWN,target:0,earned:0,lap:0,perfect:false,count:0,at:-12.,gain:0,total:0}}
}
impl Technique {
    pub fn launch_input(&mut self,c:&mut Car,input:Input,tick:i32){
        if input.gas<0.32 {self.release=tick;}
        if tick>0&&tick<=22&&self.release>= -28&&!self.perfect&&input.gas>=0.66&&input.stop<0.24&&!input.slide{
            self.perfect=true;
            c.launch=1.91;
            c.energy=(c.energy+0.096).min(1.);
        }
    }
}
#[derive(Clone,Copy)]
pub struct Field{
    chase:pursuit::Group,
    pub cuts:Cuts,pub skill:[Technique;2],pub challenge:crate::challenge::Progress,pub special:Special,
    pub tick:i32,pub cars:[Car;GRID],pub clock:[Timer;GRID],pub count:usize,pub order:[usize;GRID],
}
impl Field{
    pub(crate) fn reverse_sides(&mut self,t:&Track){
        debug_assert_eq!(self.count,2);
        for c in &mut self.cars[..2]{c.set_pose(t,c.s,-c.lane,0.);}
    }
    pub fn grid(t:&Track,setup:Setup)->Self{
        Self::event_grid(t,setup,0,None)
    }
    // Never randomise the physics seed. Restarts keep the exact same neighbours,
    // challenges retain their scripted starting positions and duels are symmetric.
    pub fn event_grid(t:&Track,setup:Setup,races:u32,standings:Option<[usize;GRID]>)->Self{
        let count=setup.count();
        let mut cars=std::array::from_fn(|i| {
            let mut c=Car::new([0,2,0,4,1,5,3,2][i],[0,1,3,2,5,6,8,7][i]);
            c.style=((i*23+5)%17) as f32/17.;
            c.livery=[0,6,2,4,3,7,5,1][i];
            c.mods.number=[0,8,27,61,76,39,54,12][i];c.mods.rim=[0,1,2,1,4,5,3,0][i];c
        });
        let mut order=std::array::from_fn(|i|i);
        if count==GRID{
            order.rotate_left(1);
            if matches!(setup.mode,Mode::Race|Mode::Cup){
                let step=1+(t.id+setup.weather+usize::from(t.reverse))%(GRID-2);
                order[..GRID-1].rotate_left((races as usize%(GRID-1))*step%(GRID-1));
                if let (Mode::Cup,Some(previous))=(setup.mode,standings){
                    order=previous;
                    order.reverse();
                }
            }
        }
        for (grid,&id) in order.iter().take(count).enumerate(){
            let c=&mut cars[id];
            if id==0 || setup.mode==Mode::Duel{
                let spec=setup.players[id];
                c.model=spec.model;c.paint=spec.paint;c.livery=spec.livery;c.mods=spec.mods;
            }
            let offset=if count==GRID{-6.-grid as f32*5.2}else if count==2{-8.}else{-13.};
            let lane=if count==1{0.}else if grid%2==1{2.16}else{-2.16};
            c.set_pose(t,offset,lane,0.);
        }
        let clock=[Timer{start:-1.,clean:true,..Default::default()};GRID];
        let mut field=Self{chase:Default::default(),cuts:Default::default(),special:Special{rule:setup.rule,lines:(setup.rule==Rule::Breakline).then(Default::default),..Default::default()},skill:[Technique::default();2],challenge:Default::default(),tick:-COUNTDOWN,cars,clock,count,order};
        if let Some(m)=setup.mission(){m.place(t,&mut field);}
        field
    }
    pub fn time(&self)->f32{self.tick as f32*DT}
    pub fn lap_time(&self,id:usize)->f32{
        let clock=self.clock[id];
        if clock.start<0.{return 0.}
        if clock.finish>0.{return clock.last_lap}
        let now=if self.cars[id].out_tick>0{self.cars[id].out_tick as f32*DT}else{self.time()};
        (now-clock.lap_start).max(0.)
    }
    pub fn rank(&self,id:usize)->usize{self.order.iter().position(|&a|a==id).unwrap_or(0)}
    pub fn finished(&self,id:usize)->bool{self.clock[id].finish>0.||self.cars[id].out_tick>0}
    fn style_bonus(&mut self,t:&Track,i:usize){
        if self.finished(i){return}
        let now=self.time();
        let award=&mut self.skill[i];
        let c=self.cars[i];
        if c.contact_age<0.01||c.invuln>0.||c.lane.abs()>t.half+0.68||c.vel.dot(t.road(c.s,c.lane).dir())<0.{
            award.target=0;award.count=0;
            return
        }
        if award.lap!=self.clock[i].laps{
            award.earned=0;award.lap=self.clock[i].laps;
        }
        if now-award.at>5.5{award.count=0;}
        for j in 0..self.count{
            if i==j||self.cars[j].invuln>0.||self.cars[j].out_tick!=0{continue}
            if t.apart(c.s,c.lane,self.cars[j].s,self.cars[j].lane){continue}
            let flag=1<<j;
            if award.earned&flag!=0{continue}
            let ahead=c.s-self.cars[j].s;
            if ahead< -3.5&&ahead> -75.&&c.contact_age>0.64{award.target|=flag;}
            if ahead<2.46||award.target&flag==0{continue}
            award.target&=!flag;
            if c.speed()<13.||c.contact_age<0.72||self.cars[j].speed()<8.{continue}
            award.earned|=flag;
            award.count=award.count.saturating_add(1);
            award.total=award.total.saturating_add(1);
            award.at=now;
            let power=4+award.count.min(4)*2;
            let energy=c.energy;
            self.cars[i].energy=(self.cars[i].energy+power as f32*0.01).min(1.);
            award.gain=power.min(((1.-energy)*100.).round()as u8);
        }
    }
    pub fn duel_finished(&self)->bool{
        let first=self.clock[..2].iter().map(|c|c.finish).filter(|&x|x>0.).fold(f32::MAX,f32::min);
        let both=self.finished(0)&&self.finished(1);
        (both&&self.time()-self.clock[0].finish.max(self.clock[1].finish)>3.)||self.time()>first+30.
    }
    pub fn sort(&mut self){
        let battle=self.special.rule==Rule::Battle&&(self.finished(0)||self.finished(1));
        let dnf=battle&&self.duel_finished()&&(!self.finished(0)||!self.finished(1));
        self.order[..self.count].sort_unstable_by(|&a,&b|{
            let (x,y)=(self.cars[a].out_tick,self.cars[b].out_tick);
            if x>0||y>0{
                return match (x>0,y>0){
                    (true,true)=>y.cmp(&x).then(a.cmp(&b)),
                    (true,false)=>Ordering::Greater,
                    _=>Ordering::Less
                }
            }
            if battle&&!dnf{
                let pts=self.special.points[b].cmp(&self.special.points[a]);
                if pts!=Ordering::Equal{return pts}
            }
            match (self.clock[a].finish,self.clock[b].finish){
                (x,y) if x>0. && y>0. => x.total_cmp(&y),
                (x,_) if x>0.=>Ordering::Less,
                (_,y) if y>0.=>Ordering::Greater,
                _=> self.cars[b].s.total_cmp(&self.cars[a].s)
            }.then(a.cmp(&b))
        })
    }
    pub fn advance(&mut self,t:&Track,setup:&Setup,controls:[Input;2]){
        self.tick+=1;
        if self.tick<=0 {
            for i in 0..self.count {
                let driver=if setup.mode==Mode::Duel||i==0{controls[i]}else{Input{gas:(self.tick as f32*0.061+i as f32).sin()*0.35+0.55,..Input::default()}};
                let c=&mut self.cars[i];c.brake=1.;
                if i==0||self.count==2 {self.skill[i].launch_input(c,driver,self.tick);}
                c.gas+=(driver.gas-c.gas)*0.07;
                c.rpm+=(1020.+c.gas*c.spec().redline*0.64-c.rpm)*0.14;
            }
            return;
        }
        let n=self.count;
        let moves=self.challengers(t,setup);
        let peers:[Peer;GRID]=std::array::from_fn(|i|self.cars[i].peer(t));
        let now=self.time();
        let rain=setup.rain();
        for i in 0..n{
            let done=self.finished(i);
            if self.cars[i].out_tick>0&&self.tick-self.cars[i].out_tick>117&&i!=0{continue}
            let ai=done|| (i>0&&setup.mode!=Mode::Duel);
            let c=&mut self.cars[i];
            let mut slipstream:f32=0.;
            let mut wake=None;
            for (k,p) in peers[..n].iter().enumerate(){
                if i==k||p.ghost{continue;}
                let gap=t.delta(p.s,c.s);
                let reach=(p.spd*0.87+23.).clamp(22.,133.);
                let wake_end=if n==2{(p.spd*5.1+47.).clamp(41.,725.)}else{reach};
                if gap>3.7&&gap<wake_end&&!t.apart(p.s,p.lane,c.s,c.lane)&&p.height<2.21{
                    let w=(1.-((p.lane-c.lane).abs()-0.73)/(2.84+gap*0.027).min(if n==2{7.2}else{14.})).clamp(0.,1.);
                    // A long, faint wake lets a duel stay alive after a hit.
                    // It only rewards tracking a moving car on the same road.
                    let distance=(gap-11.).max(0.);
                    let cone=1.-(distance/(reach-11.)).powi(2);
                    let trail=if n==2{0.715*(1.-(distance/(wake_end-11.)).powi(2))}else{0.};
                    let strength=w*cone.max(trail)*((p.spd-15.)/16.).clamp(0.,1.)*((gap-4.42)/2.85).clamp(0.06,1.);
                    if strength>slipstream{slipstream=strength;wake=Some(k);}
                }
            }
            c.draft+=(slipstream-c.draft)*0.045;
            let (mut input,mut assist)=if let Some(key)=moves[i]{
                (key,Assist{steer:2,manual:false,brake:false})
            }else if ai{
                let pace=if done{0.62}else if let Some(m)=setup.mission(){let base=if m.kind==crate::challenge::Kind::Hunt{0.814}else{0.785};
                    base+0.0018*m.venue as f32+0.096*c.style}else{
                    // Shift the pace envelope by road class. Rallies and
                    // highways lose more time to lifting in the wet. Keep
                    // the actual tyre model identical for every driver.
                    let terrain=if t.gravel(){0.014+0.014*rain}
                        else if !t.extreme(){0.008+0.005*rain}
                        else if t.wings(){0.003*rain}
                        else if t.id==crate::track::MERIDIAN{-0.003*rain}
                        else{-0.009};
                    let level=setup.difficulty;
                    [0.753,0.822,0.864,0.913][level]+[0.071,0.085,0.092,0.102][level]*c.style
                        +terrain*[0.29,1.,0.21,0.0][level]
                };
                let cell=if setup.rule==Rule::Rush&&!done{t.next_cell(self.special.charges[i].next,setup.laps)}else{None};
                (c.pilot(t,&peers[..n],i,(pace,rain,now),cell),Assist::default())
            }else{(controls[i],setup.players[i].assist)};
            if ai&&!done&&let Some(lines)=&self.special.lines{
                input=lines.drive(t,setup,i,c,input);
            }
            if !ai&&self.tick<=22&&c.speed()<14.{self.skill[i].launch_input(c,input,self.tick);}
            if input.reset{self.clock[i].clean=false;}
            if !ai&&setup.mission().is_some_and(|m|m.kind==crate::challenge::Kind::Speed&&c.s>=m.end()-500.){
                assist.brake=false;
            }

            if done{input.slide=false;input.boost=false;c.coast_after_finish();}
            if !done&&n>1{
                c.in_wake(t,&peers[..n],wake,input);
                c.watch_roof(t,&peers[..n],i,input);
            }
            c.tick(t,input,assist,rain);
            if done{c.invuln=0.5;}
        }
        for i in 0..n{
            let (prev,cars)=self.cars.split_at_mut(i);
            for other in prev {contact(t,&mut cars[0],other);}
        }
        for i in 0..n{
            if let Some(j)=self.cars[i].act.evade.target().filter(|&k|k<n){
                let other=self.cars[j];
                self.cars[i].resolve_roof(t,other);
            }
        }
        for (i,peer) in peers.iter().enumerate().take(n){
            let c=self.cars[i];
            if c.out_tick>0{continue}
            if c.impact>0.41||c.recovery>0.||c.lane.abs()>t.half+1.21{self.clock[i].clean=false;}
            if let Some(m)=setup.mission(){
                if self.finished(i){continue}
                if i==0{self.challenge.update(m,t,&mut self.cars[0],peer.s);}
                if c.s>=m.end(){
                    let time=now-DT*((c.s-m.end())/(c.s-peer.s).max(0.001)).clamp(0.,1.);
                    self.clock[i].finish=time.max(0.001);
                    self.clock[i].laps=1;
                }
            }else{self.clock[i].update(peer.s,c.s,t.len,now,setup.laps);}
        }
        self.score_special(t,setup.laps,&peers);
        if n>1{
            self.style_bonus(t,0);
            if n==2{self.style_bonus(t,1);}
        }
        self.sort()
    }
}
pub fn stamp(v:f32)->String{
    if v<=0.||!v.is_finite(){return "--:--.---".into()}
    let t=(v*1000.).round() as u64;
    format!("{}:{:02}.{:03}",t/60000,(t/1000)%60,t%1000)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn crossing_finish_cancels_buffered_combat_and_drift(){
        let t=Track::new(0,false);
        let setup=Setup{mode:Mode::Duel,laps:1,..Default::default()};
        let mut f=Field::grid(&t,setup);
        f.tick=6000;
        let a=&mut f.cars[0];
        a.set_pose(&t,t.len+2.,0.,63.);
        a.act.hops=8;a.act.stomps=2;a.act.uppers=1;
        a.act.hop=true;a.arc.airborne=0.917;a.arc.height=0.27;a.arc.vz=-10.;
        a.tick(&t,Input{slide:true,..Default::default()},Assist::default(),0.);
        a.act.arm=1;a.drift.charge=2.;a.drift.exits=5;
        f.clock[0].laps=1;f.clock[0].finish=50.;
        for _ in 0..300{
            f.advance(&t,&setup,[Input{gas:1.,slide:true,..Default::default()};2]);
            let a=f.cars[0];
            assert_eq!((a.act.hops,a.act.stomps,a.act.uppers,a.drift.exits),(8,2,1,5));
        }
    }
    #[test]
    fn launch_window(){
        let t=Track::new(0,false);let setup=Setup{mode:Mode::Trial,..Default::default()};
        let run=|press:i32|{
            let mut f=Field::grid(&t,setup);
            for _ in 0..COUNTDOWN+360{
                let input=Input{gas:if f.tick>=press{1.}else{0.},..Default::default()};
                f.advance(&t,&setup,[input;2]);
            }
            println!("press {press} ticks, {:.2}m @ {:.1}km/h",f.cars[0].s,f.cars[0].speed()*3.6);
            (f.cars[0].s,f.skill[0].perfect)
        };
        let early=run(-380);let perfect=run(-11);let green=run(0);let late=run(32);
        assert!(!early.1&&!late.1&&perfect.1&&green.1);
        assert!(perfect.0>early.0+2.&&green.0>early.0);
    }
    #[test]
    fn overtake_requires_clean_run(){
        let t=Track::new(0,false);
        let setup=Setup{mode:Mode::Duel,..Default::default()};
        let mut f=Field::grid(&t,setup);
        f.tick=800;
        let move_to=|f:&mut Field,gap:f32,hit:bool|{
            f.cars[0].set_pose(&t,138.+gap,-2.,40.);
            f.cars[0].contact_age=if hit{0.}else{1.};
            f.cars[1].set_pose(&t,138.,2.,29.);
            f.style_bonus(&t,0);f.tick+=80;
        };
        move_to(&mut f,-8.,false);
        move_to(&mut f,0.,true);move_to(&mut f,5.,false);
        assert_eq!(f.skill[0].total,0);
        for _ in 0..3{move_to(&mut f,-11.,false);move_to(&mut f,4.,false);}
        assert_eq!(f.skill[0].total,1);
        assert_eq!(f.skill[0].gain,6);
        assert!((f.cars[0].energy-0.81).abs()<0.001);
        f.clock[0].laps=1;
        move_to(&mut f,-11.,false);move_to(&mut f,4.,false);
        assert_eq!(f.skill[0].total,2);
    }
    #[test]fn start_and_lap(){
        let t=Track::new(0,false);let setup=Setup{laps:1,..Default::default()};
        let mut field=Field::grid(&t,setup);
        let start=field.cars[0].s;
        for _ in 0..COUNTDOWN{field.advance(&t,&setup,[Input{gas:1.,..Default::default()};2]);}
        assert_eq!(field.cars[0].s,start);
        assert_eq!(field.rank(0),7);
        let mut hits=0;
        for _ in 0..120*200{
            let peers=field.cars.map(|c|c.peer(&t));
            let now=field.time();
            let mut input=field.cars[0].driver(&t,&peers,0,0.973,0.,now);
            input.ai=true;
            field.advance(&t,&setup,[input,Input::default()]);
            if field.cars[0].impact>0.4{hits+=1}
            if field.clock.iter().all(|p|p.finish>0.){break}
        }
        println!("full grid {:?} impacts {hits}, times {:?}",field.order,field.clock.map(|p|p.finish));
        for p in field.clock{
            assert!((72.0..150.0).contains(&(t.len/p.finish)),"lap time {}",p.finish);
            assert!(p.times.iter().all(|&v|v>0.));
            assert_eq!(p.laps,1);
            assert!((p.times.iter().sum::<f32>()-p.last_lap).abs()<0.0001);
        }
    }
}
