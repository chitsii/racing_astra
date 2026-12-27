//! Timetables are shared by the visual train and its positional sound.
//! The endpoints of each spline are concealed by the station buildings.
use glam::{Vec3,vec3};

use super::DAY_ORIGIN;
#[derive(Clone,Copy)]
pub(crate) struct Line{
    pub start:Vec3,pub end:Vec3,pub color:u32,pub line:u8,pub velocity:f32,
}
pub(crate) const LINES:[Line;3]=[
    Line{start:vec3(-346.,132.,-58.),end:vec3(1293.,132.,-58.),color:0x08efd2,line:0,velocity:72.73},
    Line{start:vec3(1927.,235.,1694.),end:vec3(488.,235.,1694.),color:0xff8721,line:1,velocity:104.1},
    Line{start:vec3(-1494.,105.,1740.),end:vec3(-1494.,105.,202.),color:0x73e5fc,line:2,velocity:83.7},
];
pub(crate) const CLOCK:f32=DAY_ORIGIN+crate::race::COUNTDOWN as f32*crate::car::DT;
#[derive(Clone,Copy)]
pub(crate) struct Departure{
    pub a:Vec3,pub b:Vec3,pub speed:f32,pub phase:f32,
}
impl Departure{
    pub fn axis(self)->Vec3{(self.b-self.a).normalize()}
    pub fn position(self,time:f32)->Vec3{
        self.a.lerp(self.b,(self.phase+time*self.speed/self.a.distance(self.b)).rem_euclid(1.))
    }
    pub fn sound(self,seconds:f32,ear:Vec3)->(Vec3,Vec3){
        let center=self.position(CLOCK+seconds);
        let dist=(ear-center).dot(self.axis()).clamp(-81.,81.);
        (center+self.axis()*dist,self.axis()*self.speed)
    }
}
impl Line{
    pub fn service(self)->[Departure;4]{
        let right=(self.end-self.start).cross(Vec3::Y).normalize();
        let length=self.end.distance(self.start);
        std::array::from_fn(|i|{
            let from=i%2==0;
            let offset=right*if from{6.48}else{-6.48};
            let speed=self.velocity*if from{1.}else{0.896};
            let (a,b)=if from{(self.start,self.end)}else{(self.end,self.start)};
            let early=if from{0.063}else{0.362};
            let phase=(early+(i/2)as f32*0.5-CLOCK*speed/length).rem_euclid(1.);
            Departure{a:a+offset,b:b+offset,speed,phase}
        })
    }
}
