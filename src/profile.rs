//! All mutable data lives outside of the install directory. Friends can copy that
//! directory without copying a driver's records or any network session state.
use crate::{car::{Car,DT,GRID},race::{Setup,Field,Choice},track::angle_wrap};
use serde::{Deserialize,Serialize};
use std::{path::{Path,PathBuf},collections::VecDeque,fs,io};
use bytemuck::{Pod,Zeroable};
mod ghost;
mod replay;
mod motion;
pub use ghost::Ghost;
pub use replay::{Replay,Library,Highlight,Exchange};

pub fn folder()->PathBuf{
    #[cfg(target_os = "macos")]
    let root = std::env::var_os("HOME").map(PathBuf::from)
        .map(|home| home.join("Library/Application Support"));
    #[cfg(not(target_os = "macos"))]
    let root = std::env::var_os("LOCALAPPDATA").or_else(||std::env::var_os("HOME")).map(PathBuf::from);
    root.unwrap_or_else(std::env::temp_dir).join("AstraGT").join("Airborne")
}
pub fn atomic_save(path:&Path,data:&[u8])->io::Result<()>{
    fs::create_dir_all(path.parent().unwrap_or(Path::new(".")))?;
    let tmp=path.with_extension(format!("{}.tmp",std::process::id()));
    fs::write(&tmp,data)?;
    fs::rename(tmp,path)
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(default)]
pub struct Profile{
    pub input:crate::controls::bindings::Layout,
    pub network:crate::link::Network,pub optics:crate::camera::Optics,
    pub garage:[Option<Choice>;crate::car::CAR_COUNT],
    pub setup:Setup, pub camera:usize, pub quality:usize, pub resolution:usize,pub antialias:usize, pub fullscreen:bool, pub vsync:bool,
    pub hud:usize, pub line:bool, pub motion:usize, pub shake:bool, pub rumble:bool, pub mirror:usize,
    pub studio:usize,pub engine:usize,pub rivals:usize,pub ambience:usize,pub radio:usize,pub master:usize,pub music:usize,pub fx:usize, pub guide:bool,
    pub selected_mission:usize,pub challenges:Vec<f32>,
    pub target:usize,pub best:Vec<f32>,pub ghost:Vec<f32>,pub series:usize,pub cup:Vec<i32>,pub wins:u32,pub races:u32,pub km:f64,
    pub best_kph:f32,pub first_run:bool,
}
impl Default for Profile{
    fn default()->Self{Self{input:Default::default(),network:Default::default(),optics:Default::default(),garage:[None;crate::car::CAR_COUNT],setup:Setup::default(),camera:0,quality:1,resolution:0,antialias:0,fullscreen:true,vsync:true,
        hud:0,line:true,motion:1,shake:true,rumble:true,mirror:0,studio:0,engine:8,rivals:8,ambience:7,radio:0,master:8,music:5,fx:9,guide:true,
        selected_mission:0,challenges:vec![0.;crate::challenge::COUNT],target:0,best:vec![0.;Self::RECORDS],ghost:vec![0.;Self::RECORDS],series:0,cup:vec![0;Self::CUP_SCORES],wins:0,races:0,km:0.,best_kph:0.,first_run:true}}
}
impl Profile{
    const RECORDS:usize=crate::track::TRACK_COUNT*2*crate::race::SKIES;
    const CUP_SCORES:usize=crate::race::SERIES.len()*crate::game::LEVELS.len();
    pub const LAP_PAGES:usize=crate::track::TRACK_COUNT.div_ceil(3);
    pub const PAGES:usize=Self::LAP_PAGES*2+1;
    pub fn load()->Self{Self::read_at(&folder())}
    fn read_at(root:&Path)->Self{
        let read=|path:&Path|->Option<Self>{
            let file=path.join("driver.json");
            if fs::metadata(&file).ok()?.len()>1_048_576{return None}
            serde_json::from_slice(&fs::read(file).ok()?).ok()
        };
        // New physics and medal targets get their own records and clips.
        // Keep the original edition read-only, even if import is interrupted.
        let mut p=read(root).unwrap_or_else(||{
            let mut p=root.parent().and_then(read).unwrap_or_default();
            let fresh=Self::default();
            let mut car=p.setup.players[0];
            car.assist.brake=false;car.assist.manual=false;
            p.setup=Setup{players:[car,fresh.setup.players[1]],..fresh.setup};
            p.first_run=true;
            p.series=6;p.target=0;p.selected_mission=0;
            p.best=fresh.best;p.ghost=fresh.ghost;p.challenges=fresh.challenges;p.cup=fresh.cup;
            p.best_kph=0.;p.km=0.;p.races=0;p.wins=0;
            p
        });
        p.best.resize(Self::RECORDS,0.);p.ghost.resize(Self::RECORDS,0.);
        p.selected_mission=p.selected_mission.min(crate::challenge::COUNT-1);
        p.challenges.resize(crate::challenge::COUNT,0.);
        p.target=p.target.min(6);p.series=p.series.min(crate::race::SERIES.len()-1);p.cup.resize(Self::CUP_SCORES,0);
        if !p.setup.valid(){p.setup=Setup::default();}
        for (model,slot) in p.garage.iter_mut().enumerate(){
            if slot.is_some_and(|v|!v.valid()||v.model!=model){*slot=None;}
        }
        p.optics.sanitize();p.input.sanitize();
        p.camera=p.camera.min(4);p.quality=p.quality.min(2);p.resolution=p.resolution.min(3);p.antialias=p.antialias.min(2);
        p.hud=p.hud.min(2);p.mirror=p.mirror.min(2);p.motion=p.motion.min(2);
        p.studio=p.studio.min(3);p.engine=p.engine.min(10);p.rivals=p.rivals.min(10);p.ambience=p.ambience.min(10);p.radio=p.radio.min(crate::audio::PLAYLIST.len()-1);
        p.master=p.master.min(10);p.music=p.music.min(10);p.fx=p.fx.min(10);p
    }
    pub fn save(&self)->io::Result<()>{
        atomic_save(&folder().join("driver.json"),&serde_json::to_vec_pretty(self)?)
    }
    pub fn key(s:&Setup)->usize{Self::record(s.track,s.reverse,s.weather)}
    pub fn record(track:usize,rev:bool,weather:usize)->usize{
        // First four sky conditions on the coastal tracks occupy slots 0..48.
        let route=track*2+usize::from(rev);
        if track>=crate::track::ROAD_COUNT{route*crate::race::SKIES+weather}
        else if weather<4{route*4+weather}else{crate::track::ROAD_COUNT*8+route*(crate::race::SKIES-4)+weather-4}
    }
}
// Store successful lap runs independently of the player's currently selected car.
#[repr(C)]
#[derive(Clone,Copy,Debug,Pod,Zeroable)]
struct Pose{
    s:f32,lane:f32,yaw:f32,vx:f32,vz:f32,rpm:f32,steer:f32,
    roll:f32,pitch:f32,axle:f32,heave:f32,brake:f32,gas:f32,
    gear:f32,boost:f32,omega:f32,skid:f32,impact:f32,scrape:f32,hx:f32,hz:f32,rail:f32,
    air:f32,altitude:f32,rate:f32,ang:[f32;3],last:f32,turns:f32,through:f32,trick:f32,
    land:f32,force:f32,launch:f32,pad:f32,tap:f32,push:f32,meters:f32,active:f32,
}
impl Pose{
    fn new(c:&Car)->Self{Self{
        s:c.s,lane:c.lane,yaw:c.yaw,vx:c.vel.x,vz:c.vel.y,rpm:c.rpm,steer:c.steer,
        roll:c.roll,pitch:c.pitch,axle:c.axle,heave:c.heave,brake:c.brake,gas:c.gas,
        gear:c.gear as f32,boost:c.boost,omega:c.omega,skid:c.skid,impact:c.impact,scrape:c.scrape,
        hx:c.touch.x,hz:c.touch.y,rail:c.rail as i32 as f32,
        air:c.arc.airborne,altitude:c.arc.height,rate:c.arc.vz,ang:c.arc.angles,last:c.arc.last as f32,turns:c.arc.turns as f32,
        through:c.arc.hoop_hits() as f32,trick:c.arc.trick as f32,land:c.arc.land,force:c.arc.impact,launch:c.arc.launch,
        pad:c.arc.pad,tap:c.arc.tap,push:c.arc.overdrive as u8 as f32,meters:c.arc.distance,active:c.arc.phase,
    }}
    fn valid_air(&self)->bool{
        self.air>=0.&&self.air<13.&&self.rate.abs()<86.&&self.altitude>=0.&&self.altitude<=72.
         &&self.ang.iter().all(|q|q.abs()<7.)&&self.last.abs()<=3.&&self.trick.abs()<=3.
         &&(0.0..=8.).contains(&self.turns)&&self.land.abs()<4.&&self.force.abs()<=1.2
         &&self.launch.abs()<=1.&&self.pad.abs()<=2.&&self.tap.abs()<1.&&self.active.abs()<1.1
    }
    fn interpolate(&self,b:&Self,f:f32,c:&mut Car,dt:f32){
        let mix=|a:f32,b:f32|a+(b-a)*f;
        c.s=mix(self.s,b.s);c.lane=mix(self.lane,b.lane);c.yaw=self.yaw+angle_wrap(b.yaw-self.yaw)*f;
        c.vel.x=mix(self.vx,b.vx);c.vel.y=mix(self.vz,b.vz);c.rpm=mix(self.rpm,b.rpm);
        c.roll=mix(self.roll,b.roll);c.pitch=mix(self.pitch,b.pitch);c.steer=mix(self.steer,b.steer);
        let expected=(self.vx*self.yaw.cos()+self.vz*self.yaw.sin())*dt/0.35;
        let phase=angle_wrap(b.axle-self.axle);
        let turns=((expected-phase)/std::f32::consts::TAU).round();
        c.axle=self.axle+(phase+turns*std::f32::consts::TAU)*f;c.heave=mix(self.heave,b.heave);c.brake=mix(self.brake,b.brake);
        c.gas=mix(self.gas,b.gas);c.gear=self.gear as i32;c.boost=mix(self.boost,b.boost);
        c.omega=mix(self.omega,b.omega);c.skid=mix(self.skid,b.skid);c.impact=mix(self.impact,b.impact);c.scrape=mix(self.scrape,b.scrape);
        c.touch=glam::vec2(self.hx,self.hz);c.rail=self.rail!=0.;
        let discrete=if f<0.5{self}else{b};
        let mut arc=crate::car::flight::Rush::default();
        if discrete.air>0.{
            arc.angles=std::array::from_fn(|i|self.ang[i]+angle_wrap(b.ang[i]-self.ang[i])*f);
            if self.air>0.&&b.air>0.{
                arc.airborne=mix(self.air,b.air);arc.height=mix(self.altitude,b.altitude);arc.vz=mix(self.rate,b.rate);
            }else{
                arc.airborne=discrete.air;arc.height=discrete.altitude;arc.vz=discrete.rate;
            }
        }
        arc.last=discrete.last as i8;arc.trick=discrete.trick as i8;arc.turns=discrete.turns as u8;
        arc.phase=discrete.active;arc.chain=discrete.through.clamp(0.,3.)as u8;
        arc.distance=mix(self.meters,b.meters);
        arc.start=c.s-arc.distance;
        arc.pad=mix(self.pad,b.pad);arc.land=discrete.land;arc.launch=discrete.launch;
        arc.impact=mix(self.force,b.force);
        arc.overdrive=discrete.push>0.5;arc.tap=mix(self.tap,b.tap);c.arc=arc;
    }
}

#[cfg(test)]
#[test]
fn new_handling_inherits_garage_and_controls_only_once(){
    let temp=std::env::temp_dir().join(format!("astra-migrate-{}-{}",std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&temp).unwrap();
    let previous=temp.join("driver.json");
    let root=temp.join("Airborne");
    let mut p=Profile::default();
    p.setup.players[0].assist.brake=true;
    p.setup.players[0].paint=4;
    p.garage[0]=Some(p.setup.players[0]);
    p.music=3;p.camera=2;p.first_run=false;
    p.best[0]=70.;p.challenges[1]=201.;p.races=82;p.cup[0]=3;
    let bytes=serde_json::to_vec(&p).unwrap();
    atomic_save(&previous,&bytes).unwrap();
    let mut migrated=Profile::read_at(&root);
    assert_eq!(migrated.music,3);
    assert_eq!(migrated.camera,2);
    assert_eq!(migrated.setup.players[0].paint,4);
    assert!(migrated.garage[0].is_some()&&!migrated.setup.players[0].assist.brake);
    assert!(migrated.first_run&&migrated.races==0);
    assert_eq!(migrated.challenges[1],0.);
    assert_eq!(migrated.best[0],0.);assert_eq!(migrated.cup[0],0);
    migrated.best[0]=36.;migrated.races=1;migrated.first_run=false;
    migrated.setup.players[0].assist.brake=true;
    atomic_save(&root.join("driver.json"),&serde_json::to_vec(&migrated).unwrap()).unwrap();
    let again=Profile::read_at(&root);
    assert_eq!(again.best[0],36.);assert_eq!(again.races,1);
    assert!(!again.first_run&&again.setup.players[0].assist.brake);
    assert_eq!(fs::read(&previous).unwrap(),bytes);
    fs::remove_file(previous).unwrap();
    fs::remove_file(root.join("driver.json")).unwrap();
    fs::remove_dir(root).unwrap();fs::remove_dir(temp).unwrap();
}


