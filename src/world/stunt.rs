//! Extreme series. All load-bearing geometry is swept along the same
//! orientation field used by physics presentation. Surface vertices include
//! lane load and wetness to shade tracks on even the inverted sections.
use super::*;
use crate::track::{Road,stunt::*};
mod deck;
mod crossroads;
pub(crate) mod cascade;
mod sky;
mod rally;
mod orbit;
mod zephyr;
mod typhoon;
mod meridian;
pub(crate) mod caldera;

const GRAPHITE:u32=0x162037;
const WHITE:u32=0xe4eaef;
const CYAN:u32=0x18eefa;
const ORANGE:u32=0xff420e;
const PINK:u32=0xff0454;
const STEEL:u32=0x63758c;
const YELLOW:u32=0xffb51d;
fn led(col:u32,n:u8)->Material{mat(col,47,n,26,94)}
fn video(id:u8)->Material{mat(0xffffff,21,id,31,111)}
fn make_arc(m:&mut Mesh,o:Vec3,f:Vec3,r:Vec3,u:Vec3,inner:f32,outer:f32,depth:f32,a:f32,b:f32,steps:usize,skin:Material,back:Material){
    let tangent=|x:f32|r*x.cos()+u*x.sin();
    for i in 0..steps{
        let prev=tangent(mix(a,b,i as f32/steps as f32));
        let next=tangent(mix(a,b,(i+1)as f32/steps as f32));
        let front=o-f*depth*0.5;
        let rear=o+f*depth*0.5;
        m.face([front+prev*inner,front+prev*outer,front+next*outer,front+next*inner],-f,skin,1.,1.);
        m.face([rear+prev*inner,rear+prev*outer,rear+next*outer,rear+next*inner],f,back,1.,1.);
        for (rad,normal) in [(outer,1.),(inner,-1.)]{
            m.four([back.v(front+prev*rad,prev*normal,Vec2::ZERO,1.),
                back.v(rear+prev*rad,prev*normal,Vec2::X,1.),
                back.v(rear+next*rad,next*normal,Vec2::ONE,1.),
                back.v(front+next*rad,next*normal,Vec2::Y,1.)]);
        }
        if i==0||i==steps-1{
            let v=if i==0{prev}else{next};
            m.quad([front+v*inner,rear+v*inner,rear+v*outer,front+v*outer],back);
        }
    }
}
fn block(m:&mut Mesh,r:Road,lane:f32,h:f32,x:f32,width:f32,height:f32,length:f32,skin:Material){
    m.obb(r.pos(lane,h)+r.f*x,r.f*length*0.5,r.u*height*0.5,r.r*width*0.5,skin)
}
fn surface_cut(t:&Track,s:f32)->bool{t.aerial()&&t.jump(s).is_some()}
fn on_ramp(t:&Track,s:f32)->bool{
    t.features.jumps.iter().any(|j|t.delta(s,j.at)> -j.incline-9.&&t.delta(s,j.exit())<j.incline+15.)
}
pub(super) fn pad(t:&Track,m:&mut Mesh,v:Pad){
    let ns=(v.long*1.2).ceil()as usize;
    let width=v.half;
    let k=if t.gravel(){1}else if t.magnetic(){2}else{0};
    let plate=mat(0xa4c9db,46,k,0,95);
    for i in 0..ns{
        let vertex=|j:usize,side:f32|{
            let p=j as f32/ns as f32;
            let s=v.at+v.long*(p-0.5);
            let r=t.frame_at(s,v.lane);
            plate.v(r.pos(v.lane+width*side,if t.gravel(){0.084}else{0.046}),r.u,vec2(side,p),1.)
        };
        m.four([vertex(i,-1.),vertex(i,1.),vertex(i+1,1.),vertex(i+1,-1.)]);
    }
    for side in [-1.,1.]{
        let r=t.frame_at(v.at,v.lane);
        let x=v.lane+side*(width+0.11);
        for offset in [-0.36,0.,0.36]{
            let pos=t.frame_at(v.at+offset*v.long,v.lane);
            block(m,pos,x,0.069,0.,0.18,0.057,1.6,led(if t.gravel(){YELLOW}else{CYAN},4));
        }
        if !t.gravel(){
            if t.fork_at(v.at).is_some()&&side*v.lane<0.{continue}
            let sign=side*t.wall;
            block(m,r,sign,0.47,0.,0.61,1.04,2.31,alloy(0x21364e));
            block(m,r,sign,1.08,0.,0.58,0.27,2.26,led(CYAN,6));
        }
    }
    m.end(ROAD,725.);
}

pub(super) fn make(t:&Track,m:&mut Mesh,rng:&mut Rng)->Result<Vec<Motion>>{
    let mut animation=vec![];
    if t.gravel(){
        rally::make(t,m,rng,&mut animation)?;
    }else{
        deck::surface(t,m);
        if !t.forks.is_empty(){crossroads::build(t,m);}
        if t.id==crate::track::CASCADE{cascade::make(t,m,rng,&mut animation)?;}
        else if t.id==crate::track::TYPHOON{typhoon::make(t,m,rng,&mut animation)?;}
        else if t.wings(){zephyr::make(t,m,rng,&mut animation);}else if t.aerial(){sky::make(t,m,rng,&mut animation)?;}
        if t.id==crate::track::MERIDIAN{meridian::make(t,m,rng,&mut animation);}
        else if t.magnetic(){orbit::make(t,m,rng,&mut animation)?;}
    }
    for &v in &t.features.pads{pad(t,m,v);}
    circuit::gantry(t,m,0.,if t.id>=crate::track::CASCADE{64+(t.id-crate::track::CASCADE)as u8}else if t.id<ZEPHYR{36+(t.id-SKYBREAK)as u8}else{52+(t.id-ZEPHYR)as u8},true);
    Ok(animation)
}
