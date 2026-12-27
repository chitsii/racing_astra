//! Small integers are part of the pre-race agreement. All derived coefficients
//! are calculated locally. No tune data is sent in the 30 Hz control stream.
use super::{Spec,Car,Input,Assist,Track,DT};
use serde::{Deserialize,Serialize};
#[cfg(test)]mod tests;
#[derive(Clone,Copy,Default,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Tune{
    pub final_drive:i8,
    pub wing:i8,
    pub brakes:i8,
    pub balance:i8,
    pub deploy:i8,
}
pub const PRESETS:[(&str,Tune);5]=[
    ("標準",Tune{final_drive:0,wing:0,brakes:0,balance:0,deploy:0}),
    ("スプリント",Tune{final_drive:3,wing:-2,brakes:-1,balance:0,deploy:4}),
    ("コーナリング",Tune{final_drive:4,wing:5,brakes:-2,balance:3,deploy:1}),
    ("高速巡航",Tune{final_drive:-3,wing:-5,brakes:0,balance:-1,deploy:-2}),
    ("ウェット",Tune{final_drive:-2,wing:4,brakes:2,balance:-3,deploy:-4}),
];
impl Tune{
    pub fn values(self)->[i8;5]{[self.final_drive,self.wing,self.brakes,self.balance,self.deploy]}
    pub fn valid(self)->bool{self.values().iter().all(|x|(-5..=5).contains(x))}
    pub fn label(self)->&'static str{
        PRESETS.iter().find(|p|p.1==self).map_or("カスタム",|p|p.0)
    }
    pub fn cycle(&mut self,d:i32){
        let n=PRESETS.len()as i32;
        let i=PRESETS.iter().position(|p|p.1==*self).map(|i|i as i32).unwrap_or(if d>0{-1}else{0});
        *self=PRESETS[(i+d).rem_euclid(n) as usize].1;
    }
    pub fn adjust(&mut self,index:usize,d:i32){
        let value=match index{0=>&mut self.final_drive,1=>&mut self.wing,2=>&mut self.brakes,3=>&mut self.balance,_=>&mut self.deploy};
        *value=(*value as i32+d).clamp(-5,5)as i8;
    }
    pub fn ratio(self)->f32{1.+self.final_drive as f32*0.022}
    pub fn downforce(self,s:&Spec)->f32{s.aero*(1.+self.wing as f32*0.085)}
    pub fn drag(self,s:&Spec)->f32{s.cd*(1.+self.wing as f32*0.042)}
    pub fn front(self)->f32{0.61+self.brakes as f32*0.016}
    pub fn response(self)->f32{self.balance as f32*0.026}
    pub fn boost(self)->f32{1.+self.deploy as f32*0.068}
    pub fn duration(self)->f32{1./(0.31*self.boost())}
}
#[derive(Clone,Copy,Default,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Mods {
    pub tune:Tune,pub finish:u8,pub rim:u8,pub number:u8,
}
impl Mods{
    pub fn valid(self)->bool{self.tune.valid()&&self.finish<4&&self.rim<252&&self.number<=99}
    // 6 paint colours × 7 wheel designs × 6 calipers share one byte.
    pub fn rim_color(self)->usize{(self.rim%6)as usize}
    pub fn wheel(self)->usize{(self.rim/6%7)as usize}
    pub fn caliper(self)->usize{(self.rim/42)as usize}
    pub fn wheels(&mut self,wheel:usize,rim:usize,caliper:usize){
        self.rim=(42*caliper+6*wheel+rim) as u8;
    }
    pub fn material(self,style:usize,model:usize)->f32{
        (style as u32|((self.finish as u32)<<4)|((self.rim_color() as u32)<<6)|((self.number as u32)<<9)|((model as u32)<<16)|((self.caliper()as u32)<<20))as f32
    }
}

#[derive(Clone,Copy,Debug,Default)]
pub struct Metrics{
    pub sprint:f32,pub quarter:f32,pub terminal:f32,pub stop:f32,pub lateral:f32,
}
impl Metrics{
    /// A rolling road reuses the real, flat opening metres of Azzurra.
    /// Automatic gearbox, stability assist, dry road, no perfect start or boost.
    pub fn measure(t:&Track,model:usize,tune:Tune)->Self{
        let mut out=Self::default();
        let mut c=Car::new(model,0);
        c.mods.tune=tune;
        out.lateral=c.side_power(t,0.,200./3.6)/9.81;
        let cfg=Assist{steer:1,..Default::default()};
        let run=Input{gas:1.,..Default::default()};
        let halt=Input{stop:1.,..Default::default()};
        c.set_pose(t,0.,0.,0.);
        let mut length=0.;
        let mut brake=None;
        for i in 0..4200{
            let old=c.speed()*3.6;
            c.s=0.;c.tick(t,run,cfg,0.);
            let kph=c.speed()*3.6;
            if kph>=100.&&out.sprint==0.{
                out.sprint=(i as f32+(100.-old)/(kph-old))*DT;brake=Some(c);
            }
            if length<402.336&&length+c.s>=402.336{
                out.quarter=(i as f32+(402.336-length)/c.s)*DT;
            }
            length+=c.s;
            if length>=1000.{out.terminal=kph;break}
        }
        if let Some(mut c)=brake{
            c.vel=c.vel.normalize()*100./3.6;
            for _ in 0..720{
                c.s=0.;c.tick(t,halt,cfg,0.);out.stop+=c.s;
                if c.speed()<0.25{break}
            }
        }
        out
    }
}
