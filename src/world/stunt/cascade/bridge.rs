//! Suspension viaducts follow the rising deck, including the bank of the
//! carriageway. The cable and vertical hangers share attachment points.
use super::*;
use crate::track::routes::Fork;
const VERMILION:u32=0xf24c15;
const SLATE:u32=0x203348;
const TEAL:u32=0x00a393;
const CONCRETE:u32=0xbcc6c9;
const VANILLA:u32=0xffdeb4;

pub(super) fn build(t:&Track,m:&mut Mesh){
    // Preserve foundations in world space when the course is reversed.
    let n=(t.len/67.).ceil()as usize;
    for i in 0..n{
        let s0=(i as f32+0.13)*t.len/n as f32;
        let s=if t.reverse{t.len-s0}else{s0};
        if t.features.jumps.iter().any(|j|t.delta(s,j.at)> -48.&&t.delta(s,j.at)<j.span+42.){continue}
        if let Some(f)=t.fork_at(s){
            let u=(s-f.a)/f.len();
            if u.min(1.-u)<0.047{continue}
            pier(m,t.frame_at(s,-f.high),-f.high*t.wall*0.5,t.wall*0.497,i%4==1);
            if u.min(1.-u)<0.183{pier(m,t.frame_at(s,f.high),f.high*t.wall*0.5,t.wall*0.498,false);}
        }else{pier(m,t.frame(s),0.,t.wall*0.967,i%5==0)}
        if i%3==2{m.end(ROAD,1540.);}
    }
    m.end(ROAD,1540.);
    for (i,fork) in t.forks.iter().enumerate(){
        let id=if t.reverse{t.forks.len()-1-i}else{i};
        suspension(t,m,fork,id);
    }
}
fn pier(m:&mut Mesh,r:Road,mid:f32,w:f32,alt:bool){
    let (x,y)=(r.r,Vec3::Y);
    let p=r.pos(mid,-2.23);
    let stone=surface(1,CONCRETE);
    let hull=alloy(SLATE);
    let warn=alloy(if alt{TEAL}else{VERMILION});
    let height=p.y.max(12.);
    let base=p-y*height;
    let limb=(w*0.298).max(1.74);
    m.frustum(base-y*5.6,base+y*5.7,limb*1.65,limb*1.27,stone,10);
    m.frustum(base+y*5.3,p-y*6.7,limb*0.937,limb*0.684,stone,10);
    for s in [5.7,height-9.47]{
        m.cylinder(base+y*s,base+y*(s+0.94),limb*1.062,warn,10);
        m.cylinder(base+y*(s+0.94),base+y*(s+1.23),limb*1.070,hull,10);
    }
    m.cylinder(base+y*2.16,base+y*2.5,limb*1.568,alloy(WHITE),10);
    m.obb(p,x*w*0.953,r.u*0.962,r.f*1.581,hull);
    for z in [-1.,1.]{
        m.beam(p-y*(w*0.94+4.3),p+x*w*0.816*z,limb*0.9,limb*0.78,stone);
        m.beam(p-y*7.,p+x*w*0.34*z,limb*0.72,limb*0.86,hull);
        m.obb(p+x*w*z*0.87,x*0.37,r.u*1.077,r.f*1.76,warn);
    }
}
fn suspension(t:&Track,m:&mut Mesh,fork:&Fork,id:usize){
    let color=[VERMILION,TEAL,0xf49f08][id%3];
    let paint=alloy(color);
    let alloy_dark=alloy(SLATE);
    let trim=alloy(VANILLA);
    let core=alloy(0x6a7880);
    let concrete=surface(1,CONCRETE);
    let lamp=led(0xfff0b9,3);
    let offset=t.wall*0.5*fork.high;
    let gap=t.wall*0.5+1.723;
    let station=|a:f32|t.frame_at(fork.a+fork.len()*a,offset);
    let y=Vec3::Y;
    let rise=if id==0{43.}else{56.};
    for frac in [0.27,0.73]{
        let r=station(frac);
        let p=r.pos(offset,0.);
        let z=r.f.cross(y).normalize();
        let u=y.cross(z);
        let span=gap+3.83;
        let cap=p+y*(rise+6.3);
        for sign in [-1.,1.]{
            let ankle=p+z*span*sign;
            let toe=ankle-y*(p.y+8.);
            let apex=cap+z*gap*sign;
            let knee=ankle+y*1.37;
            m.frustum(toe,toe+y*15.,4.412,3.462,concrete,10);
            m.frustum(toe+y*14.,knee-y*5.,2.718,2.154,concrete,10);
            for a in [knee-y*7.,knee-y*13.,toe+y*14.]{
                m.cylinder(a,a+y*1.64,2.967,alloy_dark,10);
                m.cylinder(a+y*1.64,a+y*1.93,2.972,paint,10);
            }
            for face in [-1.,1.]{
                let at=knee-y*7.1+u*face*1.85;
                let peak=apex+u*face*0.82;
                m.beam(at,peak,1.65,2.21,paint);
                m.beam(at+u*face*1.09,peak+u*face*1.09,0.58,0.35,alloy_dark);
                m.beam(at+u*face*1.31,peak+u*face*1.31,0.14,0.125,lamp);
                let a=ankle-y*(p.y*0.59)+u*face*1.16;
                m.beam(a,p+u*face*1.16-y*5.2,1.55,1.368,alloy_dark);
            }
            for j in 0..=8{
                let point=(knee-y*7.1).lerp(apex,j as f32/8.);
                m.obb(point,u*(2.97-0.138*j as f32),y*0.347,z*1.01,if j%2==0{trim}else{paint});
            }
            m.obb(apex,u*1.97,y*0.73,z*1.286,alloy_dark);
            m.frustum(apex,apex+y*2.11,0.4,0.093,paint,8);
            m.cylinder(apex+y*2.09,apex+y*2.53,0.205,led(PINK,7),10);
            m.beam(p+z*span*sign-y*4.8,p+z*(gap-0.37)*sign-y*2.6,2.77,1.29,alloy_dark);
            m.beam(ankle-y*9.,p+y*(12.+rise*0.54)+z*(gap+0.97)*sign,1.33,1.47,paint);
        }
        m.obb(p-y*3.8,z*(span+1.48),u*1.76,y*1.27,core);
        let a=cap-y*3.;
        m.obb(a,z*(gap+1.12),u*0.936,y*1.225,paint);
        for sign in [-1.,1.]{
            m.beam(a-z*sign*2.1,a+z*sign*(gap+0.71)-y*11.51,1.67,1.38,paint);
            m.obb(a-y*1.57,z*gap,u*0.697,y*0.22,trim);
            m.obb(a-y*1.86,z*gap,u*0.579,y*0.121,lamp);
        }
        for s in [-1.,1.]{
            let p=cap-y*(rise*0.62);
            m.obb(p,z*(gap+1.67),u*1.08,y*1.27,paint);
            m.obb(p+u*s*1.125,z*6.57,u*0.23,y*1.88,alloy_dark);
            m.panel(p+u*s*1.395,z*(-s)*6.24,y*1.61,video(if id==0{73}else if id==1{67}else{75}));
            m.beam(p+z*(gap+1.96)*s-y*6.7,p+z*4.51*s,0.912,1.184,paint);
        }
        m.end(ROAD,2020.);
    }
    for sign in [-1.,1.]{
        let ground=|s:f32|{
            let r=station(s);
            r.pos(offset,0.)+r.f.cross(y).normalize()*(sign*gap)
        };
        for (n,a,b,p0,p1,slack) in [(20,0.068,0.27,2.,rise+6.,8.5),(46,0.27,0.73,rise+6.,rise+6.,rise-0.42),(20,0.73,0.932,rise+6.,2.,8.5)]{
            let cable=|i:usize|{
                let f=i as f32/n as f32;
                let base=ground(mix(a,b,f));
                base+y*(mix(p0,p1,f)-slack*4.*f*(1.-f))
            };
            for i in 0..n{
                let s=mix(a,b,i as f32/n as f32);
                let v=ground(s);
                let p=cable(i);let next=cable(i+1);
                m.cylinder(p,next,0.208,trim,7);
                m.beam(v-y*2.,p,0.099,0.113,core);
                let r=station(s);
                let at=r.pos(offset+sign*(gap-2.87),-2.13);
                m.beam(v-y*1.86,at,0.594,0.427,alloy_dark);
                m.obb(p,r.r*0.302,y*0.32,r.f*0.328,paint);
                if i%3==0{
                    m.obb(p+y*0.47,r.r*0.235,y*0.141,r.f*0.24,lamp);
                    m.beam(v+y*1.44,v-y*1.82,0.23,0.29,paint);
                }
            }
            m.end(ROAD,1630.);
        }
    }
}
