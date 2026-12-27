use super::*;
mod islands;
mod port;
pub(super) use port::fan;
mod planes;
pub(super) fn make(t:&Track,m:&mut Mesh,rng:&mut Rng,motion:&mut Vec<Motion>)->Result<()>{
    land::mountains(t,m,rng);
    islands::build(t,m,rng);
    for j in &t.features.jumps{
        launch(t,m,*j);
    }
    port::build(t,m,rng,motion);
    planes::build(t,m,rng,motion);
    Ok(())
}

pub(super) fn launch(t:&Track,m:&mut Mesh,j:Jump){
    let r=t.frame(j.ring());
    let hub=r.pos(j.side,j.altitude()+0.64);
    for i in 0..12{
        let a=TAU*i as f32/12.;let b=a+TAU/12.;
        let c=if i%3==0{0xffb108}else{0xff570a};
        make_arc(m,hub,r.f,r.r,r.u,6.36,6.884,0.39,a+0.009,b-0.009,7,led(c,4),alloy(0xcd3408));
        make_arc(m,hub-r.f*0.22,r.f,r.r,r.u,6.343,6.405,0.056,a+0.006,b-0.006,7,led(0xffebb2,6),led(0xff7516,1));
        make_arc(m,hub+r.f*0.24,r.f,r.r,r.u,6.96,7.08,0.21,a+0.022,b-0.022,7,led(c,3),alloy(0x992508));
    }
    // The target is a non-solid projection. Mark both faces so the material
    // fades as the vehicle passes through it, including when missing a ring.
    for v in &mut m.verts[m.base..]{
        v.mat[1]=if v.mat[0]==47{v.mat[1]}else{0};
        v.mat[0]=49;
    }
    m.end(ROAD,1340.);
}
