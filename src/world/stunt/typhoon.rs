//! Typhoon. The four open-water jumps follow shipping lanes through a
//! working terminal. Ships yaw with the swell and hoists travel between
//! actual pick-up / drop-off bays, driven from the replay clock.
use super::*;
mod fleet;
mod rig;
mod beacons;
mod structure;
mod terminal;
use crate::track::lift;

const INK:u32=0x192538;
const RUST:u32=0xc83c20;
const CREAM:u32=0xffeed3;
const SIGNAL:u32=0xffac21;
const PORT:u32=0x18e5e4;
const WATERLINE:u32=0x34434c;
const STACKS:[u32;15]=[0x26365d,0x059d9b,0xcd4623,0x416792,0x0b6c7b,0xb83825,0xadbbb5,0xca532c,0x16747c,0x29548c,0xe7941b,0xa5322e,0x537361,0x134479,0xdaddc7];
fn enamel(color:u32)->Material{mat(color,58,0,148,98)}
fn iron(color:u32)->Material{mat(color,58,1,131,132)}
fn ridges(color:u32)->Material{mat(color,58,2,141,105)}
fn grip(color:u32)->Material{mat(color,58,3,122,147)}
fn riprap(color:u32)->Material{mat(color,58,4,11,194)}
fn glass(color:u32)->Material{mat(color,60,0,182,45)}
fn lamp(color:u32)->Material{led(color,6)}
fn rail(m:&mut Mesh,a:Vec3,b:Vec3,h:f32,step:f32,coat:Material){
    let y=Vec3::Y;
    m.beam(a+y*h,b+y*h,h*0.073,h*0.091,coat);
    m.beam(a+y*h*0.58,b+y*h*0.58,h*0.044,h*0.052,coat);
    let n=(a.distance(b)/step).ceil()as u32;
    for i in 0..=n{
        let p=a.lerp(b,i as f32/n as f32);
        m.beam(p,p+y*h,h*0.089,h*0.073,coat);
    }
}

fn intermodal(m:&mut Mesh,p:Vec3,x:Vec3,u:Vec3,z:Vec3,c:u32,top:bool,side:[bool;2],ends:[bool;2]){
    let mut face=|p:Vec3,v:Vec3,w:Vec3,n:Vec3,k:u8|{
        let mat=mat(c,59,k,81,148);
        m.face([p-v-w,p+v-w,p+v+w,p-v+w],n.normalize(),mat,1.,1.);
    };
    if top{face(p+u,x,z,u,2);}
    if side[0]{face(p-z,-x,u,-z,0);}
    if side[1]{face(p+z,x,u,z,0);}
    if ends[0]{face(p-x,z,u,-x,1);}
    if ends[1]{face(p+x,-z,u,x,1);}
}

pub(super) fn make(t:&Track,m:&mut Mesh,rng:&mut Rng,motion:&mut Vec<Motion>)->Result<()>{
    land::mountains(t,m,rng);
    fleet::populate(m,motion,rng);
    structure::bridgework(t,m);
    terminal::build(m,motion,rng);
    rig::build(m,motion,rng);
    beacons::build(m,rng);
    for &jump in &t.features.jumps{
        for hoop in jump.hoops(){zephyr::ring(t,m,jump,hoop);}
    }
    Ok(())
}
