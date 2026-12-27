//! The Crown. Stacked terraced floors sit behind a pair of independent
//! lattice shells. Twelve glass express lifts climb the outside of the tower.
use super::*;
const CORE:f32=198.;
const Y:Vec3=Vec3::Y;
fn point(a:f32,r:f32,h:f32)->Vec3{circular(CROWN,a,r,h)}
fn dir(a:f32)->Vec3{vec3(a.cos(),0.,a.sin())}

pub(super) fn skin(m:&mut Mesh,o:Vec3,r0:f32,r1:f32,h:f32,layers:usize,paint:Material){
    let at=|j:usize,z:f32| {
        let a=TAU*j as f32/layers as f32;
        let n=(dir(a)+Y*((r0-r1)/h)).normalize();
        let p=circular(o,a,r0+(r1-r0)*z,h*z);
        let uv=vec2(a*(r0+r1)*0.5,h*z);
        paint.v(p,n,uv,1.)
    };
    for k in 0..layers{
        m.four([at(k,0.),at(k,1.),at(k+1,1.),at(k+1,0.)]);
    }
}
fn tower(m:&mut Mesh){
    let shell=plate(SHELL);let concrete=plate(0x7798af);let dark=dark();
    let orange=plate(SUNSET);
    let window=glass(OCEAN,85);
    let at=|h:f32|CROWN+Y*h;
    for (a,b,r,s,cover) in [
        (-5.,41.,249.,244.,dark),(41.,66.,244.,197.,concrete),
        (66.,526.,CORE,CORE,window),(526.,569.,CORE,156.,shell),
        (569.,712.,156.,131.,glass(0x4f9aad,246)),(712.,743.,131.,94.,dark),
        (743.,798.,94.,72.,glass(0x684881,149)),(798.,867.,72.,31.,concrete),
        (867.,947.,31.,20.,shell),(947.,1098.,20.,0.58,high(SEA)),
    ]{
        skin(m,at(a),r,s,b-a,116,cover);
    }
    for i in 0..14{
        let h=70.+i as f32*34.53;
        let r=if i%4==1{232.}else{206.};
        halo(m,at(h),r,39.,4.39,shell,96);
        halo(m,at(h-2.41),r+0.17,4.,0.74,high(if i%4==1{SUNSET}else{SEA}),96);
        if i%4==1{
            skin(m,at(h+2.),r-2.,r-2.,11.,96,glass(0x378299,39));
            halo(m,at(h+13.),r+0.51,38.,1.92,concrete,96);
            halo(m,at(h+5.12),r+1.,1.4,0.413,led(SKY,3),96);
            halo(m,at(h+10.71),r+1.,1.4,0.34,led(SKY,3),96);
        }
    }
    for (level,r,finish) in [(45.,248.,orange),(548.,218.,shell),(573.,221.,dark),(581.,215.,orange),
        (717.,161.,dark),(728.,169.,orange),(807.,119.,shell),(833.,104.,dark)]{
        halo(m,at(level),r,r*0.63,9.,finish,96);
        halo(m,at(level-5.),r+1.,8.,2.43,high(SEA),96);
    }
    m.end(ROAD,5300.);
    // A scalloped diagrid keeps the cores open to the sky at the lower arc.
    for i in 0..36{
        let a=i as f32*TAU/36.;
        let radial=dir(a);let z=radial.cross(Y);
        for sign in [-1.,1.]{
            for j in 0..14{
                let k=j as f32;
                let h=71.+k*34.53;
                let twist=|k:f32|a+sign*(k+0.7)*TAU/76.;
                let r=if sign>0.{237.}else{241.};
                let u=point(twist(k),r,h);
                let v=point(twist(k+1.),r,h+34.53);
                let skin=if (i+1)%3==0{shell}else{concrete};
                m.beam(u,v,3.07,3.56,skin);
                if i%3==1{
                    let n=dir(twist(k+0.5));
                    m.beam(u+n*1.86,v+n*1.86,0.59,0.51,high(if sign>0.{LIME}else{SEA}));
                }
            }
        }
        if i%3==2{
            m.beam(point(a,242.,29.),point(a,242.,574.),8.75,6.42,orange);
        }
        for (p,q,r,s,l,h) in [(560.,713.,199.,143.,8.,4.44),(725.,815.,148.,99.,6.,4.25),(807.,913.,92.,27.,3.,3.)]{
            let u=point(a,r,p);let v=point(a,s,q);
            let n=(u-v).cross(z).normalize_or_zero();
            m.obb((u+v)*0.5,(v-u)*0.5,n*h,z*l,shell);
            if i%2==0{m.beam(u+radial*h,v+radial*h,1.4,1.4,led(GOLD,3));}
        }
        if i%6==0{
            let base=point(a,145.,711.);
            let tip=point(a,156.,926.);
            m.frustum(base,tip,7.71,2.5,shell,11);
            m.cylinder(tip,tip+Y*24.,0.976,led(ROSE,8),8);
        }
        if i%3==0{m.end(ROAD,2900.);}
    }
    m.end(ROAD,2900.);
}

fn lifts(m:&mut Mesh,motion:&mut Vec<Motion>,rng:&mut Rng){
    let ivory=plate(SHELL);let rail=dark();
    for i in 0..12{
        let a=(i as f32+0.667)*TAU/12.;
        let x=dir(a);let z=x.cross(Y);
        let p=point(a,249.4,2.);
        let stripe=if i%2==0{GOLD}else{SKY};
        for s in [-1.,1.]{
            let u=p+z*s*5.8;
            m.beam(u,u+Y*573.,2.03,3.77,ivory);
            m.beam(u+x*1.16,u+x*1.16+Y*573.,1.11,1.12,high(stripe));
        }
        m.obb(p+Y*286.-x*1.29,x*2.11,Y*286.,z*5.82,rail);
        for h in [110.,242.,378.,519.]{
            let q=p+Y*h;
            m.beam(q-x*15.,q+x*1.,6.12,9.23,plate(GOLD));
        }
        m.end(ROAD,2100.);
        let phase=rng.unit();
        let cabin=p+x*3.71+Y*268.;
        m.obb(cabin,x*3.93,Y*24.7,z*5.3,glass(0x386d84,i*15));
        for s in [-1.,1.]{
            let q=cabin+Y*s*23.3;
            m.obb(q,x*4.21,Y*2.21,z*5.38,ivory);
            let tip=q+Y*s*7.3;
            m.frustum(q,tip,5.79,3.32,ivory,10);
            m.frustum(tip,tip+Y*s*2.,3.32,0.01,high(stripe),10);
            let f=cabin+z*s*5.43;
            m.obb(f,x*3.36,Y*23.47,z*0.391,ivory);
            m.obb(f+x*3.62,x*0.329,Y*22.16,z*0.446,high(stripe));
        }
        for i in 0..6{
            m.obb(cabin+Y*(i as f32-2.5)*7.681,x*4.07,Y*0.52,z*5.33,led(stripe,1));
        }
        m.end_at(ROAD,0.,2200.,(FX_ID+motion.len())as u32);
        motion.push(Motion::Elevator{delta:Y*229.,period:rng.range(26.6,48.3),phase});
    }
}
pub(super) fn build(m:&mut Mesh,motion:&mut Vec<Motion>,rng:&mut Rng){
    tower(m);
    lifts(m,motion,rng);
}
