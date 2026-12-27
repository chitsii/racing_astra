use super::*;
use crate::track::lift;
pub(super) fn build(t:&Track,m:&mut Mesh,rng:&mut Rng){
    let path:Vec<Vec3>=(0..t.points.len()).step_by(5).map(|i|t.frame(t.step*i as f32).p).collect();
    let center=vec2(714.,482.);
    let count=27_i32;
    for z in -count..=count{
        for x in -count..=count{
            let district=vec2(x as f32,z as f32);
            let p=center+(district+vec2(rng.unit(),rng.unit())*0.22)*91.;
            let noise=noise(district*0.153+3.91);
            let dist=p.distance(center);
            if noise<0.218||dist>2420.||rng.chance(if dist>1384.{0.72}else{0.258}){continue}
            let size=rng.range(13.,31.);
            let mut y=(rng.range(0.1,1.61)*noise*380.+36.)*(1.28-0.63*dist/2500.);
            let keep=if p.y> -213.&&p.y<518.&&p.x>162.{157.}else{628.};
            let mut min=f32::MAX;
            for &q in &path{
                let d=q.xz().distance_squared(p);
                min=min.min(d);
                if d<(size*1.69+43.).powi(2){y=y.min(q.y-77.);}
            }
            y=y.min(keep);
            for (lane,h) in traffic::ROUTES{if (lane-p.x).abs()<size*1.51+22.{y=y.min(h-52.)}}
            if y<26.{continue}
            let flag=rng.pick(&NEON);
            let origin=lift(p,0.);
            let near=dist<1540.||min<792.*792.;
            let spin=rng.range(-0.17,0.17);
            let dark=mat(rng.pick(&[0x082456,0x224271,0x29315a,0x134766,0x433468]),15,rng.pick(&[3,4,5]),72,66);
            let architecture=if near{rng.next()%7}else{0};
            if architecture<=2{
                terrace(m,origin,size,y,dark,flag,rng,near,spin);
            }else if architecture<=4{
                needle(m,origin,size,y,dark,flag,spin,architecture==4);
            }else{
                halo(m,origin,size,y,dark,flag,rng);
            }
            m.end(if near{LAND}else{SKYLINE},3900.);
        }
    }
}
fn terrace(m:&mut Mesh,o:Vec3,size:f32,height:f32,skin:Material,accent:u32,rng:&mut Rng,near:bool,spin:f32){
    let up=Vec3::Y;
    let l=vec3(spin.cos(),0.,spin.sin());
    let w=l.cross(up);
    let depth=rng.range(0.57,1.);
    let s=size;
    let org=o+up*(height*0.5-4.);
    m.obb(org,l*s,up*(height*0.5+4.),w*s*depth,skin);
    let top=o+up*height;
    let trim=led(accent,2);
    m.obb(top,l*(s*1.031),up*0.74,w*(s*1.031*depth),trim);
    m.obb(top+up*4.36,l*(s*0.86),up*4.9,w*(s*0.84*depth),alloy(0x121e37));
    if !near{return}
    for i in [-1.,1.]{
        m.obb(org+l*(i*s),l*0.78,up*(height*0.5+7.),w*(s*0.332*depth),alloy(0x213457));
        m.obb(org+l*(i*(s+0.81)),l*0.24,up*(height*0.5+7.),w*0.37,trim);
        m.obb(org+w*(i*depth*s),l*(s*0.51),up*(height*0.499+1.),w*1.44,alloy(INDIGO));
        let ad=top-up*(height*0.417)+w*(i*(s*depth+1.49));
        let word=rng.pick(&[34,35,47,48,51,4]);
        m.panel(ad,up*(0.389*height).min(s*1.755),l*(0.093*height).min(s*0.438),video(word));
        let pole=top+l*(s*0.68*i)+w*(s*depth*0.735);
        m.cylinder(pole,pole+up*25.,0.59,alloy(STEEL),6);
        m.cylinder(pole+up*24.,pole+up*26.,0.76,led(PINK,4),6);
    }
    for k in 1..4{
        let p=top-up*height*(k as f32*0.24);
        m.obb(p,l*(s*1.037),up*1.48,w*(s*depth*1.034),alloy(GRAPHITE));
        m.obb(p+up*1.46,l*(s*1.039),up*0.24,w*(s*depth*1.036),trim);
    }
}
fn needle(m:&mut Mesh,origin:Vec3,s:f32,h:f32,skin:Material,color:u32,spin:f32,bright:bool){
    let u=Vec3::Y;
    let d=vec3(spin.cos(),0.,spin.sin());let r=d.cross(u);
    let top=origin+u*h;
    m.obb(origin+u*(h*0.51-3.1),d*(s*0.69),u*(h*0.51+3.4),r*(s*0.69),skin);
    for j in 0..4{
        let a=j as f32*0.25*TAU;
        let normal=d*a.cos()+r*a.sin();
        let tangent=normal.cross(u);
        let foot=origin+normal*s*0.916-u*3.;
        let fin=top+normal*s*0.86-u*h*0.11;
        let spire=top+u*28.;
        let skin=if bright{alloy(0xa3b2d1)}else{alloy(0x192c55)};
        m.obb((foot+fin)*0.5,tangent*(s*0.44),(fin-foot)*0.5,normal*(s*0.222),skin);
        m.beam(fin,spire,s*0.439,s*0.35,skin);
        m.beam(foot+normal*s*0.232,fin+normal*s*0.232,0.89,0.86,led(color,3));
        m.beam(fin+normal*s*0.232,spire+normal*s*0.082,0.72,0.71,led(color,2));
    }
    m.cylinder(top,top+u*39.,1.74,alloy(0x3d5163),8);
    m.cylinder(top+u*38.,top+u*42.,0.98,led(PINK,4),8);
    if bright{
        ring(m,top-u*h*0.34,s*1.37,7.,5.,alloy(WHITE),24);
        ring(m,top-u*h*0.34,s*1.379,2.,1.37,led(color,2),24);
    }
}
fn halo(m:&mut Mesh,o:Vec3,size:f32,h:f32,skin:Material,color:u32,rng:&mut Rng){
    let y=Vec3::Y;
    let top=o+y*h;
    let crown=rng.range(0.48,0.91);
    let shell=alloy(0x203362);
    m.frustum(o-y*4.,top,size*0.68,size*crown,skin,20);
    m.frustum(top,top+y*1.77,size*crown,0.01,shell,20);
    let floors=(h/39.).ceil()as usize;
    for i in 0..floors{
        let t=(i+1)as f32/floors as f32;
        let q=o+y*h*t;
        let rad=if i==floors-1{size*1.18}else{size*1.04};
        m.frustum(q-y*11.,q-y*3.,rad*0.76,rad,shell,20);
        m.cylinder(q-y*3.,q,rad,led(color,1),20);
        m.frustum(q,q+y*0.085,rad,size*0.48,alloy(0x677788),20);
    }
    ring(m,top+y*6.,size*1.45,1.15,0.92,led(color,3),28);
    m.cylinder(top,top+y*20.,size*0.37,alloy(0x646e98),12);
    m.frustum(top+y*20.,top+y*37.,size*0.22,0.13,led(0x509dfb,1),12);
}
