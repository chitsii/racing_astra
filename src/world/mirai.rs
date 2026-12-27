//! Grade-separated urban loop with overhead rail, directional signage and towers.
use super::*;
use super::land::Ground;
use crate::track::lift;

const RAIL:[(Vec3,Vec3);2]=[
    (vec3(287.,45.,-402.),vec3(543.,45.,318.)),
    (vec3(-390.,60.,-251.),vec3(63.,60.,1148.)),
];
const TOWER:Vec3=vec3(839.,4.7,116.);
pub(super) fn reserved(p:Vec2)->bool{
    if p.distance(TOWER.xz())<55.{return true;}
    RAIL.iter().any(|&(a,b)|{
        let v=b.xz()-a.xz();let d=p-a.xz();
        let u=(d.dot(v)/v.length_squared()).clamp(-0.08,1.08);
        (d-v*u).length()<if (0.14..=0.86).contains(&u){28.}else{39.}
    })
}
pub(super) fn build(t:&Track,g:&Ground,m:&mut Mesh,motion:&mut Vec<Motion>){
    for (i,(a,b)) in RAIL.into_iter().enumerate(){
        rail(g,m,motion,i,a,b);
    }
    tower(m,TOWER);
    let sign_positions=[(0.042,30,31),(0.117,31,30),(0.196,31,32),(0.332,32,31),(0.466,32,33),
                        (0.531,32,33),(0.618,33,30),(0.76,33,30),(0.851,30,33),(0.947,30,31)];
    for (f,left,right) in sign_positions{
        let road=t.at(t.len*f*if t.reverse{-1.}else{1.});
        gantry(m,road,t.wall,left,right);
        m.end(DETAIL,970.);
    }
    let direction=if t.reverse{-1.}else{1.};
    // Staggered illuminated louvers on bends, open skyline along the straights.
    for (i,r) in t.points.iter().enumerate(){
        let s=i as f32*t.step;
        if t.tunnel(s)||!t.bridge(s){continue;}
        let f=t.fraction(s);
        let side=if (0.072..0.166).contains(&f)||(0.58..0.616).contains(&f){1.}
            else if (0.41..0.535).contains(&f)||(0.88..0.932).contains(&f){-1.}
            else{0.};
        if side!=0.{
            let side=direction*side;
            let y=Vec3::Y;let d=(t.wall+0.58)*side;
            let p=r.pos(d,0.93);
            let next=t.at(s+t.step).pos(d,0.93);
            let steel=alloy(0x54617a);
            m.beam(p,next,0.32,0.22,steel);
            m.beam(p+y*2.31,next+y*2.31,0.19,0.17,steel);
            for j in 0..6{
                let a=p+y*(0.18+j as f32*0.387);
                let b=next+y*(0.18+j as f32*0.387);
                let mt=if j==4{glow(if side>0.{0x009caf}else{0x2565bf},1)}else{flat(0x47546a)};
                m.beam(a,b,0.091,0.193,mt);
            }
            if i%3==0{m.beam(p-y*0.24,p+y*2.48,0.21,0.21,steel);}
        }
        if i%42==0{m.end(DETAIL,409.);}
    }
    m.end(DETAIL,409.);
}
fn gantry(m:&mut Mesh,r:crate::track::Road,wall:f32,left:u8,right:u8){
    let steel=alloy(0x7e899e);let dark=flat(0x21364a);
    let x=r.f;let y=r.u;let z=r.r;
    let edge=wall+1.24;
    let span=edge*1.01;
    let top=r.p+y*7.18;
    for k in [-1.,1.]{
        let p=top+z*k*edge;
        m.cylinder(p-y*8.32,p+y*1.6,0.24,steel,8);
        m.obb(p-y*6.8,x*0.69,y*1.72,z*0.683,surface(2,0xaab2c1));
        m.beam(p-y*2.1,p-z*k*2.1-y*0.86,0.184,0.251,steel);
        m.obb(p+y*1.59,x*0.239,y*0.073,z*0.239,glow(0xff4b2b,4));
    }
    for l in [-1.,1.]{
        m.obb(top+y*1.171*l,x*0.25,y*0.105,z*span,steel);
        m.obb(top+x*l*0.27+y*1.86,x*0.032,y*0.039,z*span,steel);
        for j in -11..=11{
            let p=top+z*j as f32;
            m.beam(p+x*l*0.27+y*1.13,p+x*l*0.27+y*1.81,0.048,0.04,steel);
        }
    }
    for j in -10..11{
        let p=top+z*j as f32;let sign=if j%2==0{1.}else{-1.};
        m.beam(p-y*1.2*sign,p+y*1.2*sign+z,0.155,0.155,steel);
    }
    for (id,side) in [(left,-1.),(right,1.)]{
        let center=top+z*side*4.81;
        m.obb(center,x*0.454,y*1.249,z*4.69,dark);
        m.panel(center-x*0.466,z*4.59,y*1.157,sign(id));
        for k in [-1.,0.,1.]{
            let p=center+z*k*3.1-y*1.25;
            m.beam(p,p-x*1.15,0.069,0.087,steel);
            m.obb(p-x*1.14,x*0.115,y*0.071,z*0.64,glow(0xc9faff,3));
        }
    }
}

fn tower(m:&mut Mesh,p:Vec3){
    let y=Vec3::Y;let x=Vec3::X;let z=Vec3::Z;
    let red=flat(0xdc2e1b);let white=flat(0xefeddf);
    let strip=glow(0xff5910,4);
    let body=|u:f32,d:usize|{
        let t=d as f32*TAU/4.+TAU/8.;
        let r=3.1+28.*(1.-u).powf(3.07);
        p+y*u*173.+vec3(t.cos(),0.,t.sin())*r
    };
    for i in 0..24{
        let k=i as f32/24.;let l=(i+1)as f32/24.;
        let mat=if i%7<=3{red}else{white};
        for d in 0..4{
            let a=body(k,d);let b=body(k,d+1);let c=body(l,d+1);let e=body(l,d);
            m.beam(a,e,1.08,1.08,mat);
            m.beam(a,b,0.731,0.65,mat);
            m.beam(a,c,0.39,0.43,mat);m.beam(b,e,0.39,0.43,mat);
            m.cylinder(a,e,0.773,strip,6);
        }
    }
    for (h,r) in [(81.,13.),(142.,7.8)]{
        let q=p+y*h;
        m.frustum(q-y*2.,q+y*0.3,r*0.68,r,white,20);
        m.cylinder(q,q+y*6.91,r,mat(0x354658,15,1,43,67),24);
        for j in [0.,3.16,6.56]{m.cylinder(q+y*j,q+y*(j+0.29),r+0.19,glow(0xff9966,5),24);}
        m.cylinder(q+y*6.88,q+y*7.65,r+1.,red,24);
        m.frustum(q+y*7.6,q+y*9.51,r+0.95,r*0.41,white,24);
        for d in [-1.,1.]{m.obb(q+x*r*d+y*5.,x*0.336,y*2.61,z*0.281,strip);}
    }
    for j in 0..10{
        let q=p+y*(172.+j as f32*7.);
        m.frustum(q,q+y*7.,2.14-0.192*j as f32,1.961-0.192*j as f32,if j%2==0{red}else{glow(0xffe9dc,3)},8);
        if j%2==0{m.obb(q,x*2.49,y*0.24,z*2.41,red);}
    }
    m.cube(p+y*242.,vec3(1.37,2.21,1.37),glow(0xff1804,18));
    m.end(DETAIL,3210.);
}

fn rail(g:&Ground,m:&mut Mesh,motion:&mut Vec<Motion>,i:usize,a:Vec3,b:Vec3){
    let x=(b-a).normalize();let y=Vec3::Y;let z=x.cross(y);
    let steel=alloy(0x596775);
    let concrete=surface(2,0xb8bfc4);
    let segments=(a.distance(b)/28.).round()as usize;
    for j in 0..segments{
        let p=a.lerp(b,j as f32/segments as f32);
        let q=a.lerp(b,(j+1)as f32/segments as f32);
        let center=(p+q)*0.5;
        let dx=(q-p)*0.501;
        if g.distance(p.xz())>18.{
            let base=lift(p.xz(),1.);
            m.obb((p+base)*0.5-y*2.3,x*1.74,(p-base)*0.5,z*2.21,concrete);
            m.obb(p-y*4.016,x*2.14,y*1.12,z*5.62,concrete);
            for k in [-1.,1.]{m.beam(p-y*9.,p-y*4.+z*4.87*k,1.81,1.68,concrete);}
        }
        m.obb(center-y*2.57,dx,y*0.733,z*4.82,concrete);
        m.obb(center-y*1.278,dx,y*0.579,z*5.51,steel);
        m.obb(center-y*0.543,dx,y*0.21,z*5.73,flat(0x464a52));
        for k in [-1.,1.]{
            let edge=center+z*k*5.52;
            m.obb(edge-y*0.16,dx,y*0.49,z*0.152,concrete);
            m.obb(edge-y*1.7,dx,y*0.046,z*0.16,glow(0x37b5d6,3));
            m.obb(edge+y*0.73,dx,y*0.05,z*0.06,steel);
            for l in [-1.,1.]{
                m.obb(center+z*(k*2.53+l*0.895)-y*0.263,dx,y*0.105,z*0.07,alloy(0x8c95a2));
            }
            for n in 0..13{
                m.obb(edge+y*0.47+dx*(1.-n as f32/6.25),x*0.03,y*0.31,z*0.05,steel);
            }
        }
        m.end(DETAIL,1240.);
    }
    for (p,k) in [(a,1.),(b,-1.)]{
        let hub=p+x*k*12.;
        m.obb(hub-y*(p.y*0.5+2.),x*71.,y*p.y*0.5,z*15.,mat(0x46626e,15,3,46,71));
        m.obb(hub-y*1.45,x*70.9,y*1.51,z*15.39,alloy(0x5a6379));
        m.obb(hub+y*4.,x*70.88,y*3.97,z*15.1,mat(0x314158,15,5,68,73));
        m.obb(hub+y*8.94,x*72.,y*1.61,z*16.,steel);
        m.obb(hub+x*k*71.03+y*2.41,x*0.21,y*3.21,z*5.55,flat(0x101626));
        m.obb(hub+y*7.8,x*72.12,y*0.109,z*16.08,glow(0xff8015,4));
        m.end(DETAIL,1160.);
    }
    for k in [-1.,1.]{
        let speed=k*(27.8+i as f32*4.33);
        let u=if k<0.{0.63}else{0.39};
        let time=if i==0{175.}else{236.};
        let phase=(u-time*speed/a.distance(b)).rem_euclid(1.);
        let center=a.lerp(b,phase)+z*k*2.53;
        for n in 0..6{
            let p=center+x*k*(n as f32-2.5)*17.41;
            carriage(m,p,x*k,z*k,n,i);
        }
        m.end_at(DETAIL,0.,811.,(FX_ID+motion.len())as u32);
        motion.push(Motion::Express{a,b,speed,phase});
    }
}
fn carriage(m:&mut Mesh,p:Vec3,x:Vec3,z:Vec3,n:usize,route:usize){
    let y=Vec3::Y;let iron=alloy(0x444857);
    let edge=if route==0{0x0cc9b7}else{0xe2381f};
    let paint=mat(0xdddcdc,0,0,74,88);
    m.obb(p+y*0.47,x*8.67,y*0.556,z*1.39,iron);
    m.obb(p+y*1.37,x*8.56,y*0.672,z*1.61,paint);
    m.obb(p+y*2.55,x*8.52,y*0.719,z*1.589,mat(0x212f43,0,0,123,45));
    m.obb(p+y*3.41,x*8.56,y*0.17,z*1.6,paint);
    m.obb(p+y*3.65,x*7.98,y*0.123,z*1.37,iron);
    for side in [-1.,1.]{
        m.obb(p+y*1.49+z*1.619*side,x*8.55,y*0.169,z*0.014,glow(edge,2));
        for j in -4i32..=4{
            let window=p+x*j as f32*1.849+z*side*1.596;
            let tint=if (j+n as i32).rem_euclid(3)==0{0xffc580}else{0xe4efed};
            m.obb(window+y*2.59,x*0.761,y*0.476,z*0.013,glow(tint,2));
            m.obb(window+y*2.52,x*0.042,y*0.491,z*0.036,iron);
            if j.abs()==3||j==0{
                m.obb(window+y*1.88,x*0.768,y*1.185,z*0.036,iron);
                m.obb(window+y*2.52,x*0.634,y*0.479,z*0.056,glow(0xcddad8,1));
            }
        }
    }
    if n==0||n==5{
        let dir=if n==0{-1.}else{1.};
        for k in [-1.,1.]{
            let p=p+x*dir*8.574+y*1.55+z*k*1.12;
            m.obb(p,x*0.17,y*0.121,z*0.27,glow(if n==0{0xf11309}else{0xdbf7ff},9));
        }
    }
}
