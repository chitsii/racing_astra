//! A suspended ribbon threads two vertical helices and the outer orbital
//! district. A 3-D exclusion volume keeps towers below the vehicle envelope.
use super::*;
mod spires;
mod rail;
mod traffic;
mod quasar;

const INDIGO:u32=0x0b163b;
const LILAC:u32=0x7d4cff;
const ION:u32=0x13cbff;
const BERRY:u32=0xff0068;

const BLUE:u32=0x085dff;
const GLAZING:u32=0x16438a;
const NEON:[u32;7]=[ION,LILAC,BERRY,0x1bffdf,BLUE,0xff4212,0x5b45ff];

fn ring(m:&mut Mesh,o:Vec3,radius:f32,tube:f32,depth:f32,skin:Material,segments:usize){
    make_arc(m,o,Vec3::Y,Vec3::X,Vec3::Z,radius-tube,radius,depth,0.,TAU,segments,skin,skin);
}
pub(super) fn make(t:&Track,m:&mut Mesh,rng:&mut Rng,motion:&mut Vec<Motion>)->Result<()>{
    if t.id==QUASAR{
        rail::build(t,m,rng,motion);
        quasar::build(t,m,rng,motion);
        rocks::belt(t,m,rng,motion)?;
        return Ok(())
    }
    spires::build(t,m,rng);
    rail::build(t,m,rng,motion);
    traffic::build(t,m,rng,motion);
    Ok(())
}
