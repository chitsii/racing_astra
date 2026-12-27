mod land;
mod circuit;
mod places;
mod audience;
mod landmarks;
mod villas;
mod rocks;
mod motion;
pub(crate) mod storm;
pub(crate) mod shipping;
pub(crate) mod transit;
pub(crate) const DAY_ORIGIN:f32=164.;
mod mesa;
mod nordlys;
mod mirai;
mod stunt;
#[cfg(test)] mod tests;
pub use motion::Motion;
pub(crate) use stunt::cascade::{FALLS,mist};
pub(crate) use stunt::caldera::{heat_lights,vent_radiance,chimneys};

use crate::{track::Track,mesh::*,gpu::Result};
use glam::{Vec2,Vec3,Vec3Swizzles,vec2,vec3};
use std::f32::consts::TAU;

pub struct World{
    pub magnet:std::ops::Range<u32>,
    pub wings:[std::ops::Range<u32>;2],
    pub mesh:Mesh, pub wheels:Model, pub models:[Model;crate::car::CAR_COUNT],pub motion:Vec<Motion>,
}

impl World{
    pub fn generate(t:&Track)->Result<Self>{
        let mut mesh=Mesh::default();
        let mut rng=Rng(23007+t.id as u32*1781);
        let motion=if t.extreme(){
            stunt::make(t,&mut mesh,&mut rng)?
        }else{
        let terrain=land::Ground::make(t,&mut mesh,&mut rng);
        circuit::road(t,&mut mesh,&mut rng);
        for &v in &t.features.pads{stunt::pad(t,&mut mesh,v);}
        let mut motion=places::build(t,&terrain,&mut mesh,&mut rng);
        if matches!(t.id,3|4){rocks::build(t,&terrain,&mut mesh,&mut rng)?;}
        if t.id==3{mesa::build(t,&terrain,&mut mesh,&mut rng,&mut motion);}
        if t.id==4{nordlys::build(t,&terrain,&mut mesh,&mut motion);}
        if t.id==5{mirai::build(t,&terrain,&mut mesh,&mut motion);}
        motion
        };
        mesh.end(DETAIL,1000.);
        let mut models=std::array::from_fn(|_|Model::default());
        for (slot,&key) in models.iter_mut().zip(&crate::car::FILES){*slot=mesh.load_vehicle(key)?;}
        let wheels=mesh.load_vehicle("wheels")?;
        let wings=mesh.aero_pack();
        let magnet=mesh.mag_coil();
        println!("{} vertices, {} triangles, {} sections",mesh.verts.len(),mesh.inds.len()/3,mesh.batches.len());
        assert!(motion.len()+FX_ID<=WING_ID);
        Ok(Self{mesh,wheels,models,motion,wings,magnet})
    }
}

#[derive(Clone)]
struct Rng(u32);
impl Rng{
    fn next(&mut self)->u32{let mut x=self.0;x^=x<<13;x^=x>>17;x^=x<<5;self.0=x;x}
    fn unit(&mut self)->f32{(self.next()>>8) as f32/16777216.}
    fn range(&mut self,a:f32,b:f32)->f32{a+(b-a)*self.unit()}
    fn chance(&mut self,q:f32)->bool{self.unit()<q}
    fn pick<T:Copy>(&mut self,table:&[T])->T{table[(self.next()as usize)%table.len()]}
}
fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
fn smooth(a:f32,b:f32,x:f32)->f32{let u=((x-a)/(b-a)).clamp(0.,1.);u*u*(3.-2.*u)}
fn hash(a:i32,b:i32)->f32{
    let mut v=(a as u32).wrapping_mul(3266489917)^(b as u32).wrapping_mul(668265263);
    v=(v^(v>>15)).wrapping_mul(2246822519);v^=v>>13;v=v.wrapping_mul(3266489917);
    (v^(v>>16))as f32/4294967296.
}
fn noise(p:Vec2)->f32{
    let i=p.floor().as_ivec2();let f=p-p.floor();let f=f*f*(3.-2.*f);
    let at=|x,y|hash(i.x+x,i.y+y);
    mix(mix(at(0,0),at(1,0),f.x),mix(at(0,1),at(1,1),f.x),f.y)
}
fn fbm(mut p:Vec2)->f32{
    let mut sum=0.;let mut amp=0.54;
    for _ in 0..6{
        sum+=amp*noise(p);
        p=vec2(p.x*1.64-p.y*1.26,p.y*1.64+p.x*1.26)+13.1;
        amp*=0.49;
    }
    sum
}
