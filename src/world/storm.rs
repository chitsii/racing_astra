//! The storm runs on the race clock, independently of visual frame rate.
//! Each listener hears thunder when the wave front reaches their car.
use glam::{Vec3,vec3};

#[derive(Clone,Copy)]
pub(crate) struct Strike{
    pub number:i32,
    pub base:Vec3,
    pub age:f32,
}
impl Strike{
    const INTERVAL:f32=17.21;
    fn at(seconds:f32,number:i32)->Self{
        let (x,z,dt)=match number.rem_euclid(9){
            0=>(1395.,-468.,0.31),1=>(2342.,1269.,2.14),2=>(1762.,2188.,0.714),
            3=>(280.,2362.,1.72),4=>(-94.,707.,0.13),5=>(-1386.,2484.,1.36),
            6=>(-1589.,444.,2.7),7=>(1047.,-883.,0.11),_=>(2341.,-512.,1.79),
        };
        let stamp=number as f32*Self::INTERVAL+9.57+dt;
        Self{number,base:vec3(x,0.64,z),age:seconds-stamp}
    }
    pub fn latest(seconds:f32)->Self{
        let number=((seconds-9.57)/Self::INTERVAL).floor()as i32;
        let latest=Self::at(seconds,number);
        if latest.age<0.{Self::at(seconds,number-1)}else{latest}
    }
    pub fn light(self)->f32{
        if self.number<0||self.age<0.||self.age>0.963{return 0.;}
        let t=(self.age*17.).clamp(0.,1.);
        t*t*(3.-2.*t)*(-self.age*5.41).exp()*1.312
    }
    pub fn heard(seconds:f32,ear:Vec3)->Self{
        let light=Self::latest(seconds);
        let reached=|s:Self|s.age*343.>=ear.distance(s.base);
        if reached(light){light}else{Self::at(seconds,light.number-1)}
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn moves_at_the_speed_of_sound(){
        let front=Strike::latest(10.);
        assert_eq!(front.number,0);
        assert!(front.light()>0.55);
        let near=front.base+Vec3::X*343.;
        let far=front.base+Vec3::Z*1372.;
        assert!(Strike::heard(10.,near).number<0);
        assert_eq!(Strike::heard(11.,near).number,0);
        assert!(Strike::heard(13.,far).number<0);
        assert_eq!(Strike::heard(14.,far).number,0);
    }
}
