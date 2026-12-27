//! The planetarium, an illuminated globe suspended above three schools of
//! flight. Each instrument ring spins about its own inclined axis.
use super::*;
const Y:Vec3=Vec3::Y;
const GROUND:Vec3=vec3(-360.,2.,787.);
const ORB:Vec3=vec3(-360.,278.,787.);

pub(super) fn build(m:&mut Mesh,motion:&mut Vec<Motion>){
    let stone=plate(SHELL);let metal=alloy(0x987759);
    let frame=dark();let trim=high(SUNSET);
    let glass=glass(OCEAN,23);
    let foot=|h|GROUND+Y*h;
    for (z,a,b,h,paint) in [(0.,165.,141.,42.,glass),(42.,136.,97.,26.,stone),
        (68.,98.,92.,13.,metal),(83.,84.,54.,26.,glass)]{
        crown::skin(m,foot(z),a,b,h,76,paint);
        halo(m,foot(z+h),b+2.,b+2.,1.95,frame,76);
        halo(m,foot(z+h+0.168),b+2.42,3.,1.195,if z==68.{high(SEA)}else{trim},76);
    }
    for j in 0..36{
        let a=j as f32*TAU/36.;
        let p=|a:f32,r:f32,h:f32|circular(GROUND,a,r,h);
        m.beam(p(a,166.,2.),p(a+0.189,142.,40.36),5.49,3.2,stone);
        m.beam(p(a,136.,40.2),p(a,98.,68.),1.795,1.81,metal);
        m.beam(p(a,86.,83.),p(a+0.037,58.,107.),2.179,4.,stone);
        if j%3==0{
            let spot=p(a,212.,0.);
            m.frustum(spot,spot+Y*32.,32.,19.,stone,18);
            crown::skin(m,spot+Y*27.,18.,22.,14.,18,glass);
            halo(m,spot+Y*41.,25.814,25.814,2.51,frame,18);
            halo(m,spot+Y*41.81,26.247,1.996,0.926,trim,18);
            let root=spot+Y*42.;
            let antenna=root+Y*33.;
            m.frustum(root,antenna,2.52,0.37,metal,6);
            m.cylinder(antenna,antenna+Y*2.,0.821,high(ROSE),6);
            m.beam(spot+Y*16.,p(a,136.,31.),17.46,6.452,frame);
        }
    }
    for j in 0..13{
        let v=j as f32;
        halo(m,foot(110.+v*3.),51.-v*2.417,1.918,1.284,high(if j%3==1{SKY}else{SEA}),48);
    }
    m.end(ROAD,3890.);
    let display=mat(0x051836,66,0,71,56);
    // Shared vertices with duplicated meridian for continuous interpolation.
    let n=128;let l=64;let begin=m.verts.len()as u32;
    for j in 0..=l{
        for i in 0..=n{
            let uv=vec2(i as f32/n as f32,j as f32/l as f32);
            let a=TAU*uv.x;let h=TAU*0.5*(uv.y-0.5);let r=h.cos();
            let dir=vec3(a.cos()*r,h.sin(),a.sin()*r);
            m.vertex(display.v(ORB+dir*119.,dir,uv,1.));
            if j==0||i==0{continue;}
            let now=begin+i+j*(n+1);
            let b=now-(n+1);
            m.inds.extend([now-1,now,b,b,b-1,now-1]);
        }
    }
    m.end_at(ROAD,0.,4791.,(FX_ID+motion.len())as u32);
    motion.push(Motion::Rotor{hub:ORB,axis:Y,rad_s:-0.189,phase:1.7});
    for (axis,radius,tint,speed) in [
        (vec3(0.117,1.,0.37),132.,SUNSET,0.331),
        (vec3(-0.49,1.,-0.457),150.,0xff9936,-0.276),
        (vec3(0.82,0.595,-0.135),166.,0xccefff,0.157)
    ]{
        let axis=axis.normalize();
        let x=axis.cross(Y).normalize();
        let z=x.cross(axis);
        let at=|a:f32,r:f32,h:f32|ORB+x*(a.cos()*r)+z*(a.sin()*r)+axis*h;
        let rim=high(tint);let inset=alloy(0x13273a);
        let arc=|m:&mut Mesh,h:f32,r:f32,w:f32,d:f32,a:f32,b:f32,n,material|{
            make_arc(m,ORB+axis*h,axis,x,z,radius+r,radius+r+w,d,a,b,n,material,material)
        };
        arc(m,0.,-0.87,2.26,5.56,0.,TAU,120,metal);
        for s in [-1.,1.]{arc(m,2.473*s,-0.94,2.761,0.663,0.,TAU,120,rim);}
        for j in 0..12{
            let a=j as f32*TAU/12.;
            arc(m,0.,1.051,1.96,6.469,a,a+0.39,8,inset);
            arc(m,0.,2.857,1.97,2.846,a+0.015,a+0.364,8,rim);
            if j%3==2{
                for s in [-1.,1.]{
                    let spoke=at(a+0.454,radius+2.,s*6.03);
                    m.beam(at(a+0.409,radius,1.4*s),spoke,3.471,3.166,stone);
                    m.beam(at(a+0.496,radius,1.4*s),spoke,3.471,3.166,stone);
                    m.frustum(spoke,spoke+axis*s*2.,1.593,0.933,rim,7);
                }
            }
        }
        m.end_at(ROAD,0.,3550.,(FX_ID+motion.len())as u32);
        motion.push(Motion::Rotor{hub:ORB,axis,rad_s:speed,phase:0.});
    }
}
