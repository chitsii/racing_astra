//! Route markings use the physical splitter. The two symbols and colours
//! keep the short road legible even in mist or with the HUD hidden.
use super::*;
const ICE:u32=0x05dff9;
const GOLD:u32=0xffad08;
pub(super) fn build(t:&Track,m:&mut Mesh){
    let dark=alloy(0x1b2332);
    let steel=alloy(0xabb2be);
    for fork in &t.forks{
        for side in fork.lanes(){
            let turbo=side==fork.high;
            let tint=if turbo{ICE}else{GOLD};
            let mt=led(tint,4);
            let span=t.wall;
            let panel_id=if turbo{71}else{70};
            for (s,id) in [(fork.a-59.,panel_id),(fork.b-87.,72)]{
                let r=t.frame_at(s,side);
                let p=r.pos(side*(span+0.86),-0.94);
                let q=r.pos(side*(span+0.83),8.72);
                let w=if id==72{4.72}else{5.74};
                let mid=r.pos(side*span*0.494,7.91);
                for l in [-0.44,0.44]{
                    m.beam(p+l*r.f,q+l*r.f,0.385,0.371,dark);
                    m.beam(p+l*r.f+r.u*2.51,q+l*r.f-r.r*side*5.7,0.293,0.33,dark);
                }
                m.beam(q-r.r*side*(span+0.84),q,0.86,0.94,steel);
                m.obb(mid,r.r*(w+0.176),r.u*(w*0.25+0.17),r.f*0.51,dark);
                m.obb(mid-r.u*(w*0.25+0.168),r.r*(w+0.185),r.u*0.058,r.f*0.545,mt);
                m.panel(mid-r.f*0.531,r.r*w,r.u*w*0.25,video(id));
                m.panel(mid+r.f*0.531,-r.r*w,r.u*w*0.25,video(75));
                block(m,r,side*(span+0.17),3.74,0.,0.173,5.61,0.54,mt);
                for j in (-1)..=1{
                    let marker=mid+r.r*(2.62*j as f32)-r.u*(w*0.25+0.475);
                    m.beam(marker-r.r*0.492-r.u*0.09,marker-r.u*0.33,0.194,0.128,mt);
                    m.beam(marker+r.r*0.492-r.u*0.09,marker-r.u*0.33,0.194,0.128,mt);
                }
                m.end(ROAD,1140.);
            }
            for i in 0..7{
                let s=fork.a-11.-i as f32*11.95;
                let r=t.frame(s);
                let lane=side*(6.28-i as f32*0.277);
                let center=r.pos(lane,0.054)+r.f*0.991;
                let v=(r.f+r.r*side*0.319).normalize();
                let pr=v.cross(r.u);
                for d in [-1.,1.]{
                    let a=center-pr*d*1.85-v*2.19;
                    let b=center-pr*d*1.85-v*3.14;
                    m.quad([a,b,center-v*0.95,center],led(tint,2));
                }
            }
            for j in 0..63{
                let r=t.frame_at(fork.a+1.25+j as f32*1.25,side);
                let sign=if j%6<=3{led(tint,3)}else{alloy(0x172337)};
                block(m,r,side*(span-0.03),0.48,0.,0.184,0.68,1.27,sign);
                if j%12==0{
                    let pole=r.pos(side*(span+0.33),0.37);
                    let tip=pole+r.u*4.39-r.f*0.9;
                    m.beam(pole,tip,0.287,0.341,dark);
                    m.beam(pole+r.u*1.23-r.f*0.252,tip,0.339,0.357,mt);
                }
            }
            m.end(DETAIL,535.);
        }
    }
}
