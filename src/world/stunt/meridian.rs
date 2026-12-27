//! Meridian. A civic center above the cloud layer, crossed by three maglev
//! lines and an undulating raceway. Distances and window scales are meters.
use super::*;
mod district;
mod crown;
mod metro;
mod diversion;
mod plaza;
mod flywheel;
mod atlas;
mod skyport;

const SHELL:u32=0xf5f2e8;
const OCEAN:u32=0x174961;
const SLATE:u32=0x27344a;
const GOLD:u32=0xf4a036;
const SUNSET:u32=0xf7561d;
const SEA:u32=0x14fcca;
const SKY:u32=0x00bcff;
const LIME:u32=0xbeff0a;
const ROSE:u32=0xff1751;
const VIOLET:u32=0x895aff;
const EMISSIVE:[u32;9]=[SEA,SKY,0x52aaff,GOLD,ROSE,VIOLET,0xffb14e,SUNSET,0x9ef1fb];
const CROWN:Vec3=vec3(1596.,0.,310.);

fn glass(color:u32,lot:u8)->Material{mat(color,61,lot,152,51)}
fn plate(color:u32)->Material{mat(color,62,0,76,111)}
fn dark()->Material{plate(SLATE)}
fn high(color:u32)->Material{led(color,4)}
fn pulse(color:u32,axis:u8)->Material{mat(color,65,axis,77,47)}
fn cut(m:&mut Mesh,p:Vec3,w:f32,d:f32,h:f32,clamp:f32,skin:Material,roof:Material){
    let c=clamp.min(w.min(d)*0.945);
    let shape=[
        vec2(w,-d+c),vec2(w,d-c),vec2(w-c,d),vec2(-w+c,d),
        vec2(-w,d-c),vec2(-w,-d+c),vec2(-w+c,-d),vec2(w-c,-d),
    ];
    let y=Vec3::Y*h;
    for i in 0..8{
        let a=p+crate::track::lift(shape[i],0.);
        let b=p+crate::track::lift(shape[(i+1)%8],0.);
        let n=y.cross(b-a).normalize();
        m.face([a,b,b+y,a+y],n,skin,a.distance(b),h);
        if i%2==0{
            let c=p+crate::track::lift(shape[(i+2)%8],0.);
            m.face([p+y,a+y,b+y,c+y],Vec3::Y,roof,w,d);
        }
    }
}
fn halo(m:&mut Mesh,p:Vec3,rad:f32,w:f32,h:f32,coat:Material,segments:usize){
    make_arc(m,p,Vec3::Y,Vec3::X,Vec3::Z,rad-w,rad,h,0.,TAU,segments,coat,coat);
}
fn circular(p:Vec3,a:f32,rad:f32,h:f32)->Vec3{p+vec3(a.cos()*rad,h,a.sin()*rad)}

/// Clearance from both branches at each height. Towers can rise right up
/// under the track when it passes overhead.
struct Path(Vec<(Vec3,f32)>);
impl Path{
    fn new(t:&Track)->Self{
        let mut sample=vec![];
        for i in (0..t.points.len()).step_by(9){
            let s=i as f32*t.step;
            if let Some(alt)=t.fork_at(s){
                for d in alt.lanes(){
                    let q=t.frame_at(s,d).pos(t.wall*0.5*d,0.);
                    sample.push((q,t.wall*0.5));
                }
            }else{sample.push((t.frame(s).p,t.wall));}
        }
        Self(sample)
    }
    fn nearest(&self,spot:Vec3,r:f32)->(f32,f32){
        let mut headroom=1200f32;let mut d=1e9f32;
        for &(p,w) in &self.0{
            let delta=p.xz().distance_squared(spot.xz());
            d=d.min(delta);
            if delta<(r+w+31.).powi(2){headroom=headroom.min(p.y-w-25.)}
        }
        (headroom,d.sqrt())
    }
}
pub(super) fn make(t:&Track,m:&mut Mesh,rng:&mut Rng,motion:&mut Vec<Motion>){
    let path=Path::new(t);
    district::build(m,&path,rng);
    crown::build(m,motion,rng);
    metro::build(m,motion);
    diversion::build(t,m,motion);
    plaza::build(m,rng);
    flywheel::build(t,m,motion);
    atlas::build(m,motion);
    skyport::build(m,motion);
}
