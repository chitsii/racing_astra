use super::*;
mod rock;
mod temples;
mod fleet;
const BRASS:u32=0xd9a444;
const BLUE:u32=0x194c99;
const IVORY:u32=0xffeed5;
const MARINE:u32=0x082b4a;
pub(super) fn make(t:&Track,m:&mut Mesh,rng:&mut Rng,motion:&mut Vec<Motion>){
    land::mountains(t,m,rng);
    rock::archipelago(t,m,rng,motion);
    temples::terminal(t,m,rng,motion);
    fleet::build(t,m,rng,motion);
    for &jump in &t.features.jumps{
        for hoop in jump.hoops(){ring(t,m,jump,hoop);}
    }
}

pub(super) fn ring(t:&Track,m:&mut Mesh,j:Jump,h:Hoop){
    let r=t.frame(j.at+h.distance);
    let hub=r.pos(h.side,h.height+0.64);
    let (main,band)=match h.kind{
        HoopType::Power=>(0xffae18,0xff5c11),
        HoopType::Dive=>(0x1be7ff,0x046bde),
        HoopType::Entry=>(0x13ffbc,0x079ac7),
        HoopType::Landing=>(0x80ff38,0x02db9c),
    };
    for k in 0..16{
        let a=TAU*k as f32/16.;let b=a+TAU/16.;
        make_arc(m,hub+r.f*0.087,r.f,r.r,r.u,7.064,8.062,0.12,a,b,5,alloy(0x172b4a),alloy(0x172b4a));
        let col=if k%4==0{0xfffbce}else{main};
        make_arc(m,hub,r.f,r.r,r.u,7.18,7.68,0.323,a+0.009,b-0.009,5,led(col,4),alloy(band));
        make_arc(m,hub+r.f*0.25,r.f,r.r,r.u,7.65,7.94,0.232,a+0.022,b-0.022,5,led(band,3),alloy(0x122334));
        if k%4==0{
            let p=hub+(r.r*a.cos()+r.u*a.sin())*8.39;
            let dir=(hub-p).normalize();
            let y=dir.cross(r.f);
            for x in 0..2{
                for d in [-1.,1.]{
                    let v=p-dir*x as f32;
                    m.beam(v,v+y*d*1.54-dir*0.71,0.23,0.28,led(main,4));
                }
            }
        }
    }
    for v in &mut m.verts[m.base..]{
        if v.mat[0]!=47{v.mat[1]=0;}
        v.mat[0]=49;
    }
    m.end(ROAD,1550.);
}
