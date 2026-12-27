//! Sun skiffs and passenger airships fly well above or below the race line.
use super::*;

pub(super) fn build(t:&Track,m:&mut Mesh,rng:&mut Rng,motion:&mut Vec<Motion>){
    let focus=crate::track::lift((t.lo+t.hi)*0.5,685.);
    for i in 0..11{
        let a=i as f32*TAU/11.;
        let origin=focus+vec3(a.cos()*1060.,rng.range(-12.,116.),a.sin()*853.);
        let az=rng.unit()*TAU;
        let f=vec3(az.cos(),0.,az.sin());
        let r=f.cross(Vec3::Y);
        if i%3==0{
            for j in -2..=2{
                let z=j as f32;
                skiff(m,vec3(-z.abs()*13.,z*1.6,z*14.),i as usize%2==0);
            }
        }else{liner(m,i);}
        m.end_at(LAND,0.,3210.,(FX_ID+motion.len())as u32);
        motion.push(Motion::AirRace{
            origin,r:r*426.+Vec3::Y*rng.range(-22.,26.),f:f*779.+Vec3::Y*32.,
            period:if i%3==0{37.}else{159.},phase:a,angle:if i%3==0{-0.359}else{-0.021},
        });
    }
    for (id,j) in t.features.jumps.iter().enumerate(){
        let a=t.frame(j.ring());
        let o=a.p-a.u*71.;
        for v in -3..=3{
            let h=v as f32;
            skiff(m,vec3(-h.abs()*14.,h*0.76,h*13.),id==1);
        }
        m.end_at(LAND,0.,1560.,(FX_ID+motion.len())as u32);
        motion.push(Motion::AirRace{origin:o,r:a.r*191.+Vec3::Y*9.,f:a.f*253.,period:23.5,phase:id as f32*0.378,angle:-0.354});
    }
}

fn skiff(m:&mut Mesh,c:Vec3,red:bool){
    let w=alloy(IVORY);let g=alloy(BRASS);let dark=alloy(MARINE);
    let a=if red{0xe2481e}else{BLUE};
    let p=|x:f32,y:f32,z:f32|c+vec3(x,y,z);
    m.frustum(p(-4.,0.,0.),p(0.4,0.,0.),0.263,0.62,alloy(a),13);
    m.frustum(p(0.4,0.,0.),p(2.71,0.13,0.),0.618,0.057,w,13);
    m.frustum(p(-1.2,0.524,0.),p(0.981,0.333,0.),0.371,0.241,dark,9);
    for side in [-1.,1.]{
        m.quad([p(0.992,0.,0.),p(-0.4,0.234,5.64*side),p(-1.3,0.183,5.52*side),p(-2.,0.,0.)],w);
        m.beam(p(0.99,0.,0.),p(-0.46,0.24,5.74*side),0.19,0.16,g);
        m.quad([p(-3.,0.,0.),p(-4.,1.16,1.21*side),p(-4.51,0.74,1.8*side),p(-3.86,-0.07,0.)],alloy(a));
        m.frustum(p(-3.,0.2,1.44*side),p(1.47,0.16,1.43*side),0.48,0.161,dark,9);
        m.frustum(p(-3.04,0.2,1.44*side),p(-3.,0.2,1.44*side),0.19,0.47,led(CYAN,6),9);
    }
}

fn liner(m:&mut Mesh,id:i32){
    let skin=if id%2==0{alloy(BLUE)}else{alloy(0xa83125)};
    let marble=alloy(IVORY);let gold=alloy(BRASS);let navy=alloy(MARINE);
    for i in 0..18{
        let a=i as f32/18.;
        let b=(i+1)as f32/18.;
        let r=|a:f32|10.7*(a*TAU*0.5).sin().max(0.).sqrt()*(0.78+0.43*a);
        let x=|a:f32|Vec3::X*((a-0.5)*78.);
        m.frustum(x(a),x(b),r(a),r(b),if i<3||i>14{skin}else if matches!(i,4|7|11|14){gold}else{marble},32);
    }
    for s in [1.,-1.]{
        m.panel(vec3(1.,0.72,10.98*s),Vec3::X*(-s*10.01),Vec3::Y*2.53,video(if id%2==0{55}else{59}));
        m.beam(vec3(15.,-7.,4.*s),vec3(5.,-17.,2.*s),0.74,0.81,gold);
        m.beam(vec3(-16.,-6.2,3.*s),vec3(-7.,-17.,3.*s),0.74,0.81,gold);
        m.quad([vec3(-27.,0.,3.7*s),vec3(-39.,6.,15.*s),vec3(-45.,6.,14.*s),vec3(-39.,0.,2.*s)],skin);
        for i in -9..=9{
            let p=vec3(i as f32*1.54,-15.7,3.26*s);
            m.cube(p,vec3(1.22,2.21,0.16),led(0xffca75,3));
        }
    }
    m.cube(vec3(0.,-16.,0.),vec3(32.,4.63,6.3),navy);
    m.cube(vec3(0.,-18.2,0.),vec3(33.,0.62,7.1),gold);
}
