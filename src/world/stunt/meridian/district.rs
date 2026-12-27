//! Lots on a 134 m grid. Landmark districts replace the skyline generator.
use super::*;
const FACADE:[u32;13]=[
    0x245678,0x4c7282,0x244861,0x4982a2,0x578da0,0x508ea0,
    0x19405b,0x3a7192,0x243c7a,0x457691,0x2f4964,0x674c77,0x27687e];
const CLAD:[u32;8]=[SHELL,SHELL,0xccd8de,0xc4c4c2,0x76969f,0x526986,0x435670,SLATE];

fn reserved(p:Vec3,r:f32)->bool{
    let z=p.xz();
    for &(x,y,dist) in &[(CROWN.x,CROWN.z,344.),(-360.,787.,254.),
        (2037.,1317.,221.),(-1112.,1616.,183.),(941.,1173.,119.)]{
        if z.distance_squared(vec2(x,y))<(dist+r).powi(2){return true;}
    }
    // The westbound flight path passes close to the vertical turn.
    if p.x>2040.-r&&p.x<2408.+r&&p.z>1070.-r&&p.z<1564.+r{return true;}
    // Concourse, underpasses, start plaza, two suspended tramways.
    if p.x> -397.-r&&p.x<1374.+r&&p.z.abs()<202.+r{return true;}
    if p.x>374.-r&&p.x<2106.+r&&(p.z-1760.).abs()<203.+r{return true}
    if p.z>209.-r&&p.z<1791.+r&&(p.x+1440.).abs()<126.+r{return true}
    false
}

pub(super) fn build(m:&mut Mesh,path:&Path,rng:&mut Rng){
    let ground=mat(0x293c49,63,0,47,128);
    for x in -8..=8{
        for z in -8..=8{
            let o=vec3(402.+x as f32*763.,2.1,959.+z as f32*763.);
            let x=Vec3::X*381.51;let z=Vec3::Z*381.51;
            m.face([o-x-z,o-x+z,o+x+z,o+x-z],Vec3::Y,ground,1.,1.);
        }
        m.end(LAND,8900.);
    }
    for x in -41..=44{
        for z in -36..=50{
            let plot=vec3(x as f32*134.,2.,z as f32*134.);
            let w=rng.range(26.,51.);
            let d=rng.range(26.,51.);
            let center=plot+vec3(rng.range(-1.,1.)*(52.-w),0.,rng.range(-1.,1.)*(52.-d));
            let r=w.hypot(d)+9.;
            if reserved(center,r){continue}
            let (limit,dist)=path.nearest(center,r);
            if dist>4450.||limit<28.{continue}
            let crowded=noise(center.xz()*0.00142);
            let hot=if dist<462.{0.53}else{1.};
            let height=(rng.range(31.,143.)+(64.+crowded*631.)*rng.unit().powf(2.98)*hot)
                .min(limit-7.);
            let lot=rng.next()as u8;
            let skin=glass(rng.pick(&FACADE),lot);
            let roof=plate(rng.pick(&CLAD));
            let chamfer=rng.range(0.06,0.82);
            let luminous=rng.pick(&EMISSIVE);
            if dist>1190.{
                cut(m,center,w,d,height,chamfer*w.min(d),skin,roof);
                if height>227.||lot%3==2{
                    cut(m,center+Vec3::Y*(height-9.),w+1.,d+1.,3.11,chamfer*w.min(d),led(luminous,1),roof);
                }
                continue
            }
            lot_tower(m,rng,center,w,d,height,limit,dist,skin,roof,luminous,chamfer);
            if z%4==2{m.end(ROAD,3810.);}
        }
        m.end(ROAD,5370.);
    }
}

fn lot_tower(m:&mut Mesh,rng:&mut Rng,center:Vec3,w:f32,d:f32,h:f32,ceiling:f32,dist:f32,skin:Material,roof:Material,neon:u32,corner:f32){
    let y=Vec3::Y;
    let pod=h.min(46.)*rng.range(0.223,0.812);
    let base=dark();
    let frame=plate(rng.pick(&CLAD));
    let hue=led(neon,1);
    cut(m,center,w+3.4,d+3.4,pod,6.83,base,roof);
    let n=if h>211.{3}else if h>77.{2}else{1};
    let taper=rng.range(0.82,0.989);
    let step=(h-pod)/n as f32;
    let mut p=center+y*pod;
    let (mut w,mut d)=(w,d);
    for j in 0..n{
        let c=corner*w.min(d);
        cut(m,p,w,d,step,c,skin,roof);
        cut(m,p+y*(step-1.95),w+1.4,d+1.4,2.,c+0.818,frame,roof);
        cut(m,p+y*(step-2.6),w+1.45,d+1.45,0.82,c+0.92,hue,roof);
        if dist<456.{
            for f in [-1.,1.]{
                if rng.chance(0.692){
                    let a=p+Vec3::X*f*(w+0.39);
                    let b=a+y*step;
                    m.beam(a,b,d*0.32,2.7,frame);
                    m.beam(a+Vec3::X*f*1.41,b+Vec3::X*f*1.41,0.358,0.281,led(neon,4));
                }
                let cols=rng.pick(&[0,2,3,4,6]);
                for k in 0..cols{
                    let side=Vec3::Z*f*(d+0.15);
                    let offset=Vec3::X*((k as f32/(cols-1)as f32*2.-1.)*(w-c-0.18));
                    m.obb(p+side+offset+y*step*0.5,Vec3::X*1.08,y*step*0.5,Vec3::Z*1.48,frame);
                }
            }
        }
        p+=y*step;
        if j<n-1{w*=taper;d*=taper;}
    }
    let cap=(ceiling-h-4.).min(h*0.19);
    if cap<2.{return;}
    let crown=cap*rng.range(0.47,0.926);
    let n=p+y*crown;
    cut(m,p,w*0.75,d*0.73,crown,6.,if rng.chance(0.5){frame}else{skin},base);
    cut(m,n-y*3.4,w*0.761,d*0.743,1.26,5.89,hue,base);
    if h>231.&&ceiling>h+111.{
        let r=rng.range(19.,73.);
        let q=n+y*r;
        m.frustum(n,q,3.84,0.674,alloy(0x8998aa),8);
        m.cylinder(q,q+y*1.22,0.712,high(ROSE),8);
        if rng.chance(0.433){
            for j in 0..4{
                halo(m,n+y*(4.+j as f32*4.21),9.59-j as f32,3.87,0.78,if j%2==0{hue}else{roof},12);
            }
        }
    }else if dist<276.{
        for j in 0..4{
            let p=n+Vec3::X*w*0.239*(j as f32-1.5);
            m.cube(p+y*1.6,vec3(3.,3.21,d*0.82),plate(0x859596));
            for t in [-1.,1.]{
                let q=p+y*3.23+Vec3::Z*t*d*0.237;
                m.frustum(q,q+y*0.114,1.36,0.09,base,8);
            }
        }
    }
}

