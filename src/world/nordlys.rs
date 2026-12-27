use super::*;
use super::{land::Ground,motion::Span};
use crate::track::lift;

pub(super) fn build(t:&Track,g:&Ground,m:&mut Mesh,motion:&mut Vec<Motion>){
    let direction=if t.reverse{-1.}else{1.};
    let y=Vec3::Y;
    // The cables cross the road obliquely. Each terminal is on a measured flat
    // shoulder, safely beyond the driving surface of this bend and its neighbors.
    for (i,(frac,lean)) in [(0.071,0.71),(0.248,-0.4),(0.356,0.46),(0.558,-0.8),(0.653,0.64),(0.765,0.69),(0.913,-0.4)].into_iter().enumerate(){
        let r=t.at(frac*t.len*direction);
        let line=((r.r+r.f*lean)*direction).with_y(0.).normalize();
        let side=y.cross(line);
        let endpoint=|k:f32|{
            let mut best=(f32::MAX,Vec3::ZERO);
            for a in 0..66{
                let d=66.+a as f32*2.;
                let p=(r.p+k*d*line).xz();
                if g.distance(p)<36.{continue}
                let ground=g.height(p);
                let slope=(g.height(p+line.xz()*3.)-ground).abs()+(g.height(p+side.xz()*4.)-ground).abs();
                let difference=(ground-r.p.y-11.).abs()*0.51+slope+(d-116.).abs()*0.101;
                if difference<best.0{best=(difference,lift(p,ground));}
            }
            best
        };
        let (e1,a)=endpoint(-1.);
        let (e2,b)=endpoint(1.);
        if e1>69.||e2>69.{continue}
        let sag=a.distance(b)*0.049;
        let mut path=Span{a:a+y*24.,b:b+y*25.,sag};
        let mut up=0f32;
        for j in 0..60{
            let p=path.point(j as f32/60.);
            let clearance=if g.distance(p.xz())<23.{19.}else{8.};
            up=up.max(g.height(p.xz())+clearance-p.y);
        }
        up=up.max(r.p.y+19.-path.point(a.distance(r.p)/(a.distance(b))).y);
        path.a+=y*up;path.b+=y*up;
        for (p,h) in [(path.a,a.y),(path.b,b.y)]{
            let base=p.with_y(h-3.);
            mast(m,base,p,line,side);
            terminal(m,p,line,side);
            m.end(DETAIL,1310.);
        }
        for lane in [-1.,1.]{
            let x=side*3.77*lane;
            let span=Span{a:path.a+x,b:path.b+x,sag};
            for j in 0..52{
                let a=span.point(j as f32/52.);let b=span.point((j+1)as f32/52.);
                m.cylinder(a,b,0.062,alloy(0x191d24),5);
                m.cylinder(a+y*0.53,b+y*0.53,0.037,alloy(0x424e5a),5);
            }
            m.end(DETAIL,1140.);
            for k in 0..5{
                let u=(k as f32+if lane<0.{0.57}else{0.127})/5.;
                let p=span.point(u);
                let color=[0xee261c,0xe24c14,0x015ad7,0xe32739][i%4];
                cabin(m,p,line,side,color);
                m.end_at(DETAIL,0.,743.,(FX_ID+motion.len())as u32);
                motion.push(Motion::Gondola(span,u,lane*6.4));
            }
        }
    }
    // Tall orange snow stakes show both road edges even in a blizzard.
    for i in 0..(t.len/16.)as i32{
        let s=i as f32*16.;
        if t.bridge(s)||t.tunnel(s)||t.delta(s,0.).abs()<123.{continue}
        let r=t.at(s);
        for k in [-1.,1.]{
            let base=r.pos((t.wall+0.91)*k,0.62);
            m.cylinder(base,base+y*2.04,0.049,flat(0xdb3414),5);
            m.cylinder(base+y*1.51,base+y*1.78,0.052,glow(0xffefbc,1),5);
            m.cylinder(base+y*1.94,base+y*2.16,0.078,glow(0xff4716,2),6);
        }
        if i%6==0{m.end(DETAIL,322.);}
    }
    m.end(DETAIL,322.);
}
fn mast(m:&mut Mesh,p:Vec3,top:Vec3,x:Vec3,z:Vec3){
    let y=Vec3::Y;
    let h=top.y-p.y;
    let steel=alloy(0x536474);let rail=alloy(0x899aab);
    m.obb(p+y*2.,x*3.89,y*2.21,z*4.5,surface(2,0x918f8a));
    let legs=|n:usize,u:f32|{
        p+y*(u*h)+x*(if n<2{-1.}else{1.})*(2.76-1.34*u)+z*(if n==0||n==3{-1.}else{1.})*(2.78-1.01*u)
    };
    let count=(h/4.3).ceil()as usize;
    for n in 0..4{
        m.beam(legs(n,0.),legs(n,1.),0.524,0.524,steel);
        for i in 0..count{
            let u=i as f32/count as f32;let v=(i+1)as f32/count as f32;
            let a=legs(n,u);let b=legs((n+1)%4,u);
            m.beam(a,b,0.16,0.156,rail);
            m.beam(a,legs((n+1)%4,v),0.17,0.17,rail);
            m.beam(b,legs(n,v),0.17,0.17,rail);
        }
    }
}
fn terminal(m:&mut Mesh,p:Vec3,x:Vec3,z:Vec3){
    let y=Vec3::Y;
    m.obb(p-y*4.48,x*6.37,y*0.46,z*6.79,flat(0x324151));
    m.obb(p-y*1.3,x*6.01,y*2.79,z*6.45,mat(0x2b465c,15,4,0,101));
    m.obb(p+y*1.58,x*7.14,y*0.36,z*7.7,flat(0xbe2414));
    m.obb(p+y*2.1,x*7.1,y*0.21,z*7.68,mat(0xffffff,12,4,0,243));
    for side in [-1.,1.]{
        m.panel(p+z*6.46*side-y*1.17,x*4.11*side,y*0.956,sign(28));
        m.obb(p+y*1.1+z*6.97*side,x*5.9,y*0.069,z*0.08,glow(0xffd384,5));
    }
}
fn cabin(m:&mut Mesh,p:Vec3,x:Vec3,z:Vec3,color:u32){
    let y=Vec3::Y;
    let frame=alloy(0x243140);
    let tint=mat(0x293f54,0,0,172,54);
    let coat=mat(color,0,0,48,71);
    let body=p-y*2.72;
    m.obb(p,x*0.776,y*0.15,z*0.159,frame);
    m.beam(p,p+z*0.37-y*0.54,0.18,0.18,frame);
    m.beam(p+z*0.37-y*0.54,body+y*1.11,0.16,0.18,frame);
    m.obb(body-y*1.21,x*1.34,y*0.19,z*1.12,frame);
    m.obb(body-y*0.81,x*1.53,y*0.36,z*1.36,coat);
    m.obb(body+y*0.303,x*1.49,y*0.77,z*1.35,tint);
    m.obb(body+y*1.159,x*1.58,y*0.17,z*1.375,coat);
    for k in [-1.,1.]{
        m.obb(body+z*1.367*k+y*0.922,x*1.44,y*0.048,z*0.024,glow(0xffe0a4,2));
        for j in [-1.,0.,1.]{
            m.obb(body+x*1.41*j+z*1.344*k+y*0.32,x*0.048,y*0.803,z*0.047,frame);
        }
    }
}
