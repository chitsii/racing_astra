//! Calibrate every event against the actual digital controls on a stock
//! profile. The baseline never presses nitro or jump. Later attempts choose
//! their own line, braking, tricks and timing at 7–10 decisions a second.
use super::*;
use crate::car::{Input,action::pacer::Pacer};

#[derive(Default)]
struct Driver{
    follow:Pacer,next:i32,last:Input,jump_at:f32,tap:u8,dir:f32,deployed:bool,
}

impl Driver{
    fn at(&mut self,f:&Field,t:&Track,s:&Setup,k:usize)->Input{
        if f.tick<0{return Input::default()}
        let m=s.mission().unwrap();
        let c=f.cars[0];
        let v=c.speed();
        let remain=m.end()-c.s;
        let mode=if k==0{0}else if k==1{1}else if k==2{3}else{4};
        let use_pace=matches!(m.kind,Stage|Hunt|Strike|Flux)||m.kind==Drift&&k<5;
        let effort=if use_pace{mode}else if k==0{0}else{1};
        let mut a=self.follow.at(t,f,s,0,effort,(k+2)as i32);
        if k==0{
            a.gas=1.;a.stop=0.;a.slide=false;
            return a
        }
        if use_pace{return a}
        if f.tick<self.next{return self.last}
        self.next=f.tick+12+((k*17+f.tick as usize*13)%6)as i32;
        let hold=|a:&mut Input|{a.gas=1.;a.stop=0.;};
        match m.kind{
            Slalom=>{
                let gate=f.challenge.gate;
                if gate<m.gate_count(){
                    let (at,lane,_)=m.gate(gate,t);
                    let road=t.road(c.s,c.lane);
                    let vy=c.vel.dot(road.dir().perp());
                    let offset=lane-c.lane-vy*0.21;
                    let bend=t.turn(c.s+v*0.12,c.lane);
                    let weight=((v*1.19+12.-(at-c.s))/(v*0.69+7.)).clamp(0.36,1.);
                    let req=offset*21.*weight+bend*v*v*0.87-vy*1.42;
                    let cap=[59.,47.,63.,71.][k%4];
                    a.turn=if req.abs()>18.{req.signum()}else{0.};
                    a.stop=if v>cap||v>c.safe(t,s.rain())*1.031{1.}else{0.};
                    a.gas=1.-a.stop;
                    if self.last.stop>0.5&&v>cap-2.{a.stop=1.;a.gas=0.;}
                }
            }
            Speed|Distance=>{
                let power_at=if k<5{[0.,18.,32.,44.,52.][k]}else{[16.,25.,32.,38.][k%4]};
                hold(&mut a);
                if k>=3&&k%2==0&&v>c.safe(t,s.rain())*1.07&&remain>220.&&!c.flying(){
                    a.stop=1.;a.gas=0.;self.deployed=false;
                }else if !self.deployed&&v>=power_at&&self.last.gas>0.5{
                    a.gas=0.;self.deployed=true;
                }
                let leap=if m.kind==Distance{
                    t.features.jumps.iter().map(|j|t.delta(j.at,c.s)).filter(|&d|d>0.).fold(f32::MAX,f32::min)
                }else{remain};
                a.slide=k>=3&&!self.last.slide&&leap<(0.43+(k%5)as f32*0.146)*v&&c.can_jump();
            }
            Air=>{
                if !c.flying()&&k>=7&&!t.wings(){
                    a.stop=(v>[39.,62.,80.][k-7])as u8 as f32;
                    a.gas=1.-a.stop;
                }
                if c.flying()&&!c.act.hop{
                    hold(&mut a);
                    if k>=7&&!t.wings(){
                        a.stop=(v>[39.,62.,80.][k-7])as u8 as f32;
                        a.gas=1.-a.stop;
                    }
                    a.slide=k>1||c.arc.turns==0;
                    if a.slide{
                        let style=if k<=2{0}else{(c.arc.turns as usize+k)%3};
                        a.turn=[0.,-1.,1.][style];
                    }
                }
            }
            Drift=>{
                let grip=c.safe(t,s.rain());
                let bend=t.turn(c.s+v*1.14,c.lane);
                let ready=(!c.flying()&&!c.act.drifting())&&c.can_jump()&&
                    v>32.&&v<grip*1.07&&f.time()>self.jump_at&&c.drift.release<0.47;
                a.slide=false;
                if ready{
                    a.slide=true;hold(&mut a);
                    self.dir=if bend.abs()>0.0011{bend.signum()}else if c.lane>0.{-1.}else{1.};
                    self.tap=3;
                    self.jump_at=f.time()+1.13;
                }else if c.act.hop{
                    hold(&mut a);
                    if c.arc.airborne>0.36&&self.tap>0{
                        a.turn=if self.tap==2{0.}else{self.dir};
                        self.tap-=1;
                    }
                }else if c.act.drifting(){
                    hold(&mut a);
                    let dir=c.act.slide as f32;
                    let done=c.drift.charge>if k%4==0{1.92}else{2.97}||c.act.slide_age>136;
                    a.turn=if done{0.}else if c.lane*dir>t.half-3.66{-dir}else{dir};
                    if v>grip*1.29{a.stop=1.;}
                }else if c.drift.charge>0.2{hold(&mut a);}
            }
            _=>{}
        }
        self.last=a;
        a
    }
}

fn attempt(i:usize,k:usize,t:&Track,s:Setup)->(f32,usize,u32,u16,u16,u16){
    let m=s.mission().unwrap();
    let mut f=Field::grid(t,s);
    let mut driver=Driver::default();
    assert_eq!(f.rank(0),m.count()-1);
    for _ in 0..120*250{
        let v=driver.at(&f,t,&s,k);
        assert!(!v.analog&&!v.ai&&!v.boost&&!v.reset&&!v.up&&!v.down);
        assert!([v.gas,v.stop,v.turn.abs()].iter().all(|&n|n==0.||n==1.));
        f.advance(t,&s,[v,Input::default()]);
        if f.finished(0){break}
    }
    assert!(f.finished(0),"event {i}, run {k}");
    let value=m.value(&f);
    assert!(value.is_finite());
    let c=f.cars[0];
    (value,m.stars(value),c.hits,c.act.stomps+c.act.uppers,c.act.taken,c.drift.exits)
}

#[test]
fn challenge_routes(){challenge_stats(true)}
#[test]
#[ignore="measure keyboard paths without medal assertions"]
fn recalibrate(){challenge_stats(false)}
fn challenge_stats(check:bool){
    std::thread::scope(|pool|{
        let jobs:Vec<_>=(0..crate::track::TRACK_COUNT).map(|venue|pool.spawn(move||{
            for i in venue*PER_PAGE..(venue+1)*PER_PAGE{
                let m=MISSIONS[i];
                let s=configure(i,&Profile::default());
                assert!(s.valid());
                let t=Track::new(venue,s.reverse);
                let stats:[_;10]=std::array::from_fn(|k|attempt(i,k,&t,s));
                println!("MISSION {i:02} {:?} {stats:?}",m.kind);
                if check{assert!(stats.iter().any(|s|s.1==3),"gold unreachable in {i} {stats:?}");}
                if m.kind==Drift{
                    assert_eq!(stats[0].0,0.);
                    assert!(stats.iter().any(|d|d.5>0));
                }
                if m.kind==Strike{
                    assert_eq!(stats[0].0,0.);
                    assert!(stats.iter().all(|d|d.0==0.||d.3>0));
                }
                for (j,&par) in m.medals.iter().enumerate(){
                    assert_eq!(m.stars(par),1+j);
                }
            }
        })).collect();
        for job in jobs{job.join().unwrap();}
    })
}
