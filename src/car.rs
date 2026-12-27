//! Fixed-step road vehicle simulation. Metres, seconds, radians, newtons and kilograms.
use crate::track::{Track, Road, heading, angle_wrap};
use glam::{Vec2,Vec3Swizzles,vec2};
use serde::{Serialize,Deserialize};

pub mod tune;
pub mod action;
mod traffic;
mod magnetic;
mod drift;
pub mod flight;
pub use tune::Mods;
pub const DT:f32=1./120.;
pub const GRID:usize=8;
#[derive(Clone, Copy, Debug)]
pub struct Spec {
    pub name:&'static str,
    pub maker:&'static str,
    pub drive:&'static str,
    pub mass:f32,
    pub kw:f32,
    pub redline:f32,
    pub base:f32,
    pub mu:f32,
    pub aero:f32,
    pub cd:f32,
    pub front:f32,
    pub gears:[f32;7], // speed at limiter, km/h
    pub cyl:u32,
}
pub const CAR_COUNT:usize=6;
pub const FILES:[&str;CAR_COUNT]=["vela","roku","lynx","kestrel","nova","arden"];
pub const SPECS:[Spec;CAR_COUNT]=[
    Spec{name:"Vela GT",maker:"SOLARE",drive:"MR",mass:1390.,kw:432.,redline:8500.,base:2.80,mu:1.33,aero:0.00060,cd:0.000318,front:0.44,gears:[86.,125.,164.,206.,250.,295.,354.],cyl:10},
    Spec{name:"Roku RS",maker:"TATSUMI",drive:"AWD",mass:1510.,kw:386.,redline:7800.,base:2.65,mu:1.315,aero:0.00042,cd:0.000345,front:0.54,gears:[78.,113.,152.,191.,232.,276.,331.],cyl:6},
    Spec{name:"Lynx R",maker:"HALCYON",drive:"FR",mass:1320.,kw:465.,redline:7550.,base:2.76,mu:1.33,aero:0.00048,cd:0.000302,front:0.499,gears:[91.,130.,172.,218.,266.,310.,370.],cyl:8},
    Spec{name:"Kestrel RX",maker:"FORGE",drive:"AWD",mass:1185.,kw:319.,redline:7450.,base:2.532,mu:1.303,aero:0.00031,cd:0.000408,front:0.568,gears:[74.,109.,143.,182.,216.,254.,307.],cyl:4},
    Spec{name:"Nova LM",maker:"ORBITAL",drive:"MR",mass:1130.,kw:418.,redline:9180.,base:2.956,mu:1.295,aero:0.00096,cd:0.00039,front:0.458,gears:[96.,129.,171.,212.,253.,296.,355.],cyl:8},
    Spec{name:"Arden V12",maker:"MONARCH",drive:"FR",mass:1455.,kw:474.,redline:8150.,base:2.833,mu:1.34,aero:0.000295,cd:0.000284,front:0.507,gears:[83.,128.,170.,215.,269.,317.,378.],cyl:12},
];
pub const LIVERIES:[&str;8]=["Pure","Sprint","Apex","Heritage","Pulse","Stardust","Works","Hexwave"];
pub const FINISH:[&str;4]=["Gloss","Satin","Liquid Metal","Prism"];
pub const WHEELS:[&str;7]=["Original","Vector","Crosslace","AeroDisc","Five Star","Alpine","Razor"];
pub const BRAKES:[&str;6]=["Original","Azure","Acid","Amber","Black","Gold"];
pub const RIMS:[&str;6]=["Original","Obsidian","Bronze","Snow","Titanium","Body"];
pub const PAINTS:[(u32,&str);20]=[
    (0xff5814,"Solar Flare"),(0x1485ff,"Tidal Blue"),(0xf3f2ea,"Pearl White"),
    (0xce0b24,"Rosso Corsa"),(0x112439,"Midnight"),(0x1aceaa,"Sea Glass"),
    (0xffc218,"Yellow Flash"),(0x975bff,"Iris"),(0x8693a2,"Titanium"),(0x184a37,"Evergreen"),
    (0x17171a,"Obsidian"),(0x82360f,"Canyon"),(0x651128,"Velvet"),(0xe54592,"Sakura"),
    (0x57257e,"Amethyst"),(0x121c73,"Cobalt"),(0x27bde7,"Glacier"),(0x056764,"Lagoon"),
    (0x97d313,"Viper"),(0xb5a28a,"Sandstone")
];

#[derive(Debug, Clone, Copy, Default)]
pub struct Input {
    pub turn:f32, pub gas:f32, pub stop:f32, pub slide:bool,
    pub up:bool, pub down:bool, pub analog:bool, pub ai:bool, pub boost:bool, pub reset:bool,
}
#[derive(Debug,Clone,Copy,Default,Serialize,Deserialize)]
pub struct Assist {
    pub steer:u8,   // 0 purist, 1 stability, 2 road guidance
    pub brake:bool,
    pub manual:bool,
}
#[derive(Clone, Copy,Debug,Serialize,Deserialize)]
pub struct Car{
    #[serde(skip)]pub out_tick:i32,
    pub act:action::Action,
    pub model:usize,pub arc:flight::Rush,pub drift:drift::Drift,
    pub paint:usize,
    pub livery:usize,pub mods:Mods,
    pub s:f32, pub lane:f32, pub yaw:f32,
    pub vel:Vec2, pub omega:f32, pub steer:f32,
    pub axle:f32, pub roll:f32, pub pitch:f32, pub heave:f32,
    pub gear:i32, pub rpm:f32, pub rev:f32, pub shift:f32,
    pub gas:f32, pub brake:f32, pub slip:f32,
    pub skid:f32, pub impact:f32, pub curb:f32,
    pub invuln:f32, pub lat_g:f32, pub lon_g:f32,
    pub steer_cmd:f32, pub pass:f32, pub avoid_timer:f32, pub stuck:f32,
    pub recovery:f32, pub style:f32,
    pub boost_empty:bool,pub launch:f32,pub energy:f32, pub boost:f32, pub draft:f32, pub scrape:f32,
    pub touch:Vec2,pub rail:bool,pub hits:u32,pub contact_age:f32,
}
#[derive(Clone,Copy)]
pub struct Peer{
    pub s:f32,pub lane:f32,pub spd:f32,pub ghost:bool,pub lateral:f32,pub span:f32,
    pub height:f32,pub rising:f32,pub fuel:f32,pub shield:bool,pub hop:bool,pub hops:u16,
}
fn follow(x:f32,target:f32,rate:f32)->f32 { x+(target-x)*(1.-(-DT*rate).exp()) }
fn toward(x:f32,y:f32,r:f32)->f32 {x+(y-x).clamp(-r*DT,r*DT)}

impl Car{
    pub fn new(model:usize,paint:usize)->Self{
        Self{
            out_tick:0,model,act:Default::default(),drift:Default::default(),arc:flight::Rush::default(),paint,livery:0,mods:Mods::default(),s:0.,lane:0.,yaw:0.,vel:Vec2::ZERO,omega:0.,steer:0.,
            axle:0.,roll:0.,pitch:0.,heave:0.,gear:1,rpm:1020.,rev:0.,shift:0.,
            gas:0.,brake:0.,slip:0.,skid:0.,impact:0.,curb:0.,invuln:0.,lat_g:0.,lon_g:0.,
            steer_cmd:0.,pass:0.,avoid_timer:0.,stuck:0.,recovery:0.,style:0.
            ,boost_empty:false,launch:0.,energy:0.75,boost:0.,draft:0.,scrape:0.,touch:Vec2::ZERO,rail:false,hits:0,contact_age:1.
        }
    }
    pub fn set_pose(&mut self,t:&Track,s:f32,lane:f32,v:f32){
        self.arc=Default::default();self.drift=Default::default();self.act=Default::default();self.s=s;
        let lane=if t.divider(s)>0.&&lane.abs()<1.34{t.wall*0.43*lane.signum()}else{lane};
        self.lane=lane; let r=t.road(s,lane);
        self.yaw=r.heading();self.vel=r.dir()*v;self.steer=0.;self.omega=0.;
        self.gear=1;
        let ratio=self.mods.tune.ratio();
        while self.gear<7 && self.spec().gears[self.gear as usize-1]/ratio<v*3.7{self.gear+=1}
        self.rpm=(v*3.6/(self.spec().gears[self.gear as usize-1]/ratio)*self.spec().redline).max(1020.);
        self.shift=0.; self.rev=0.;self.roll=0.;self.pitch=0.;self.slip=0.;self.skid=0.;
        self.launch=0.;self.impact=0.;self.stuck=0.;self.steer_cmd=0.;self.pass=0.;self.avoid_timer=0.;
    }
    /// Fractional-step presentation leaves the deterministic race untouched.
    pub fn predict_pose(&mut self,t:&Track,dt:f32){
        if dt<=0.0||self.speed()<0.1{return}
        let d=dt.min(DT);
        if t.magnetic(){self.advance_magnetic(t,t.road(self.s,self.lane),d);}
        else{(self.s,self.lane)=t.project_from(self.pos(t)+self.vel*d,self.s,self.lane);}
        self.lane=self.lane.clamp(1.-t.wall,t.wall-1.);
        self.axle=(self.axle+self.vel.dot(heading(self.yaw))*d/0.35).rem_euclid(std::f32::consts::TAU);
        self.yaw=angle_wrap(self.yaw+self.omega*d);
        if self.act.hop{
            self.arc.height=(self.arc.height+self.arc.vz*d).max(0.);
        }else{self.arc.predict(t,self.s,d,self.speed());}
    }
    pub fn spec(&self)->&'static Spec {&SPECS[self.model]}
    pub(crate) fn dimensions(&self,t:&Track)->(f32,f32){
        let (length,width)=[(2.16,0.982),(2.16,0.982),(2.196,0.988),(2.061,0.993),(2.389,1.035),(2.29,0.982)][self.model];
        (length,width+0.557*t.induction(self.s))
    }
    pub fn speed(&self)->f32 {self.vel.length()}
    pub fn peer(&self,t:&Track)->Peer {
        let axis=t.road(self.s,self.lane).dir();
        let sin=axis.perp_dot(heading(self.yaw)).abs();
        let width=self.dimensions(t).1;
        Peer{s:self.s,lane:self.lane,spd:self.vel.dot(axis),ghost:self.invuln>0.,
            height:self.road_height(t),rising:self.arc.vz,fuel:self.energy,shield:self.act.guard>0,hop:self.act.hop,hops:self.act.hops,
            lateral:self.vel.dot(axis.perp()),span:width+(sin*1.82).min(0.884)}
    }
    pub fn pos(&self,t:&Track)->Vec2 {t.road(self.s,self.lane).pos(self.lane,0.).xz()}
    pub fn recover(&mut self,t:&Track) {
        let s=self.s;
        let s=if let Some(j)=t.jump(s){s-t.delta(s,j.at)-32.}else{s};
        let stats=self.arc;
        let counters=self.act;let exits=self.drift.exits;
        let lane=if t.fork_at(s).is_some(){self.lane.signum()*t.wall*0.46}else{0.};
        self.set_pose(t,s,lane,if self.speed()>20.{14.}else{0.});
        self.act.evade.count=counters.evade.count;
        self.act.stomps=counters.stomps;self.act.uppers=counters.uppers;self.act.hops=counters.hops;self.act.taken=counters.taken;
        self.drift.exits=exits;self.arc.last_tile=stats.last_tile;
        self.arc.pads=stats.pads;self.arc.rings=stats.rings;self.arc.tricks=stats.tricks;self.arc.jumps=stats.jumps;
        self.invuln=2.;self.recovery=2.;
    }
    pub fn safe(&self,t:&Track,rain:f32)->f32{

        t.approach(self.s,self.lane)*(self.spec().mu/1.318*(1.-rain*0.134)).sqrt()
    }
    pub fn driver(&mut self,t:&Track,others:&[Peer],idx:usize,skill:f32,rain:f32,time:f32)->Input{
        self.pilot(t,others,idx,(skill,rain,time),None)
    }
    /// Cars are driven by a cooldown pilot after the line. The pilot may not
    /// claim new combat or drift moves while the other player is finishing.
    pub fn coast_after_finish(&mut self){
        self.act.queued=0;self.act.arm=0;self.act.slide=0;
        self.drift.cancel();self.invuln=0.5;
    }
    pub fn tick(&mut self,t:&Track,input:Input,assist:Assist,rain:f32){
        if input.reset&&self.recovery<=0.{self.recover(t);}
        let v=self.input_edges(input);
        self.begin_move(t,v);
        self.drift.tick();
        if self.flying()&&!self.act.hop{
            self.airborne(t,v,assist,rain);
            if !self.flying(){self.landing();}
        }else{self.road_step(t,v,assist,rain);}
    }
    pub fn wall(&mut self,t:&Track){
        let road=t.road(self.s,self.lane);let rel=angle_wrap(self.yaw-road.heading());
        let (length,width)=self.dimensions(t);
        let extent=width+0.028+(length-width-0.028)*rel.sin().abs();
        let inner=self.lane.abs()<t.wall-extent;
        let fence=if inner{t.divider(self.s)}else{1.};
        if inner&&self.lane.abs()>=(extent+0.19)*fence{return}
        let side=self.lane.signum();
        self.lane=side*if inner{(extent+0.19)*fence}else{t.wall-extent};
        if inner&&fence<0.87{return}
        if self.contact_age>0.23&&self.speed()>1.{self.hits=self.hits.wrapping_add(1);}
        self.contact_age=0.;
        self.scrape=(self.speed()/24.).min(1.);
        let sign=if inner{-side}else{side};
        let rail=if inner{side*0.215}else{side*(t.wall-0.125)};
        self.rail=true;
        self.touch=road.pos(rail,0.).xz()+road.dir()*(sign*rel.sin()*9.).clamp(-1.65,1.65);
        let n=road.dir().perp()*sign;
        let dv=self.vel.dot(n);
        if dv>0.{
            if self.act.wall_grace==0&&dv>1.2{
                self.act.wall_grace=48;
                let toll=(0.061+0.0093*dv).min(0.229)*(1.07-(self.spec().mass-1130.)*0.00057);
                self.vel-=road.dir()*self.vel.dot(road.dir())*toll;
            }
            self.impact=self.impact.max((dv/12.).min(1.));
            self.vel=(self.vel-n*dv*1.17)*(1.-(dv*0.015).min(0.42));
        }
        let straighten=if self.vel.dot(road.dir())>=0.{0.}else{std::f32::consts::PI};
        self.yaw=angle_wrap(self.yaw+angle_wrap(straighten-rel)*(0.16+0.018*dv.max(0.)).min(0.6));
        self.omega*=0.38;
    }
}

fn sign_correct(v:f32)->f32{(v*3.).clamp(-1.,1.)}

/// Separating axes of two oriented cars, with an inelastic contact impulse.
pub fn contact(t:&Track,a:&mut Car,b:&mut Car)->bool{
    if a.act.spin>0||b.act.spin>0{return false;}
    if action::duel::vertical(t,a,b){return true}
    if a.invuln>0.||b.invuln>0.||(a.road_height(t)-b.road_height(t)).abs()>1.21||t.delta(a.s,b.s).abs()>8.||(a.lane-b.lane).abs()>5.0||t.apart(a.s,a.lane,b.s,b.lane){return false}
    let (pa,pb)=(a.pos(t),b.pos(t));let delta=pb-pa;
    let (fa,fb)=(heading(a.yaw),heading(b.yaw));
    let mut depth=10.;let mut normal=Vec2::ZERO;
    let da=a.dimensions(t);let db=b.dimensions(t);
    for n in [fa,fa.perp(),fb,fb.perp()]{
        let support=|f:Vec2,(length,width):(f32,f32)|length*f.dot(n).abs()+width*f.perp_dot(n).abs();
        let dist=delta.dot(n);
        let overlap=support(fa,da)+support(fb,db)-dist.abs();
        if overlap<=0.{return false;}
        if overlap<depth{depth=overlap;normal=n*dist.signum()}
    }
    let ma=a.spec().mass;let mb=b.spec().mass;
    let share=mb/(ma+mb);
    let speed=(a.vel-b.vel).dot(normal).max(0.);
    // The corners of the bumpers are rounded. An off-centre rear tap
    // releases the cars laterally. A door rub keeps its tangential speed.
    let ends=normal.dot(fa).abs()>0.82&&normal.dot(fb).abs()>0.82;
    let tangent=normal.perp();
    let side=(delta.dot(tangent)/(da.1+db.1)).clamp(-1.,1.);
    let mut side_speed=if ends{side*0.41*speed.min(6.)}else{0.};
    let rebound=if ends{(0.39-speed*0.022).clamp(0.17,0.34)}else{0.18};
    // In a glancing tap the contact patch can already be sliding apart.
    // Only a fraction of lost longitudinal energy can feed the deflection.
    let sliding=(a.vel-b.vel).dot(tangent);
    if sliding*side_speed<0.{
        let loss=0.63*speed*speed*(1.-rebound*rebound);
        let cap=loss/((sliding*sliding+loss).sqrt()+sliding.abs()).max(0.001);
        side_speed=side_speed.clamp(-cap,cap);
    }
    let impulse=normal*(speed*(1.+rebound))+tangent*side_speed;
    a.vel-=impulse*share;b.vel+=impulse*(1.-share);
    let knock=(speed*0.115).min(1.);
    let point=(pa+pb)*0.5;
    a.touch=point;b.touch=point;a.rail=false;b.rail=false;
    let rub=(a.vel-b.vel).dot(normal.perp()).abs();
    let grind=if ends{0.018}else{0.054};
    let strength=(knock*1.29+rub*grind).min(1.);
    for c in [&mut *a,&mut *b]{
        if (c.contact_age>0.34&&(knock>0.137||strength>0.29))||knock>c.impact+0.27{c.hits=c.hits.wrapping_add(1);}
        c.contact_age=0.;
        c.scrape=c.scrape.max(strength);
    }
    a.impact=a.impact.max(knock);b.impact=b.impact.max(knock);
    let separation=normal*(depth+0.012+speed.min(3.)*0.013);
    (a.s,a.lane)=t.project_from(pa-separation*share,a.s,a.lane);
    (b.s,b.lane)=t.project_from(pb+separation*(1.-share),b.s,b.lane);
    a.wall(t);b.wall(t);
    true
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn driver_laps(){
        for id in 0..crate::track::TRACK_COUNT{for rev in [false,true]{for rain in [0.,1.] {for model in 0..CAR_COUNT{
            let t=Track::new(id,rev);
            let mut c=Car::new(model,0);c.set_pose(&t,0.,0.,0.);
            let mut seconds=0.;let mut top:f32=0.;let mut max_off:f32=0.;
            let mut hits=0;
            for i in 0..(120*240) {
                let input=c.driver(&t,&[],0,0.968,rain,seconds);
                c.tick(&t,input,Assist::default(),rain);
                top=top.max(c.speed());max_off=max_off.max(c.lane.abs());
                if c.impact>0.1 {hits+=1}
                seconds=(i+1) as f32*DT;
                if c.s>=t.len{break;}
            }
            println!("{} {rev} wet{rain} car{model}: {:.2}s {:.0} km/h offset {:.2} hits {hits} dist {:.0}",crate::track::COURSES[id],seconds,top*3.6,max_off,c.s);
            assert!(c.s>=t.len);
        }}}}
    }
}
