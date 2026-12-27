//! Magnetic knuckle in the wheel's local frame. The drum remains fixed as
//! the spoke mesh spins inside it. Its positive Z face flips up on deployment.
use super::*;
use std::f32::consts::TAU;
impl Mesh{
    pub(crate) fn mag_coil(&mut self)->Range<u32>{
        let start=self.inds.len() as u32;
        let carbon=mat(0x141d2a,0,0,74,109);
        let alloy=mat(0x91acbf,0,0,171,78);
        let paint=mat(0x253846,50,0,68,97);
        let blue=mat(0x31adff,54,0,83,47);
        let glow=mat(0x8fffff,54,1,57,55);
        let hot=mat(0xfe9a34,54,2,47,79);
        let p=|r:f32,a:f32,z:f32|vec3(a.cos()*r,a.sin()*r,z);
        // Vertical axis through wheel bearings, lower field plate, segmented
        // electromagnets with twin cooling channels around the tyre.
        self.cylinder(Vec3::Z*(-0.184),Vec3::Z*(-0.135),0.333,carbon,32);
        self.cylinder(Vec3::Z*(-0.192),Vec3::Z*(-0.182),0.291,blue,32);
        self.cylinder(Vec3::Z*(-0.197),Vec3::Z*(-0.185),0.194,alloy,28);
        self.cylinder(Vec3::Z*(-0.201),Vec3::Z*(-0.195),0.156,glow,28);
        let n=48;
        for i in 0..n{
            let a=i as f32*TAU/n as f32;
            let b=(i+1)as f32*TAU/n as f32;
            let tab=i%4!=3;
            let plate=if i%8<4{paint}else{carbon};
            for (r,z,s,h,m) in [
                (0.318,-0.157,0.371,-0.163,carbon),
                (0.371,-0.163,0.384,-0.136,alloy),
                (0.384,-0.136,0.384,-0.084,blue),
                (0.384,-0.084,0.372,-0.074,carbon),
                (0.372,-0.074,0.372,0.082,carbon),
                (0.372,0.082,0.384,0.093,alloy),
                (0.384,0.093,0.384,0.135,glow),
                (0.384,0.135,0.361,0.159,plate),
                (0.361,0.159,0.326,0.173,plate),
                (0.326,0.173,0.308,0.173,if tab{blue}else{carbon}),
                (0.308,0.173,0.286,0.167,carbon),
                (0.286,0.167,0.279,0.121,alloy)
            ]{
                self.quad([p(r,a,z),p(r,b,z),p(s,b,h),p(s,a,h)],m);
            }
            if tab{
                let mid=(a+b)*0.5;
                let normal=p(1.,mid,0.);
                let tangent=vec3(-mid.sin(),mid.cos(),0.);
                let h=if i%4==1{0.053}else{0.029};
                self.obb(normal*0.381,normal*0.012,tangent*0.023,Vec3::Z*0.089,plate);
                self.obb(normal*0.396,normal*0.004,tangent*0.017,Vec3::Z*h,if i%12==1{hot}else{blue});
            }
        }
        // Pierced outboard fins form an aerodynamic cowl on the field side.
        for i in 0..8{
            let a=(i as f32+0.5)*TAU/8.;
            let u=p(1.,a,0.);
            let v=vec3(-a.sin(),a.cos(),0.);
            let tip=u*0.421+v*0.087;
            self.beam(u*0.353-v*0.074,tip,0.057,0.053,paint);
            self.beam(u*0.365-v*0.014-Vec3::Z*0.111,tip,0.043,0.039,alloy);
            self.beam(tip-v*0.047,tip+v*0.039,0.009,0.022,glow);
        }
        start..self.inds.len()as u32
    }
}
