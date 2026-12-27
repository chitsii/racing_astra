//! Open-slot induction chimney. The rotating notches and the longitudinal
//! light rails move in different frames so the player can read the dive.
use super::*;

pub(super) fn build(t:&Track,m:&mut Mesh,motion:&mut Vec<Motion>){
    let path=|distance:f32|t.frame(if t.reverse{t.len-distance}else{distance});
    let shell=plate(SHELL);
    let dark=plate(0x202942);
    let chrome=alloy(0x9babbc);
    let cyan=pulse(SEA,1);
    let blade=plate(0x24496a);
    let core=|v:f32|path(10409.+834.*v);
    let n=140;
    for j in 0..n{
        let start=j as f32/n as f32;
        let end=(j+1)as f32/n as f32;
        let a=core(start);let b=core(end);
        let turn=|v:f32|v*TAU*if t.reverse{-0.24}else{0.24};
        let tint=if j<36||j>99{0xff880a}else{SEA};
        let ring=high(tint);
        let point=|r:Road,h:f32,d:f32|r.p+(r.r*h.cos()+r.u*h.sin())*d;
        let rib=|m:&mut Mesh,r:f32,u:f32,v:f32,col:Material|{
            let p=point(a,u+turn(start),r);
            let q=point(b,u+turn(end),r);
            let s=point(a,v+turn(start),r);
            let t=point(b,v+turn(end),r);
            m.quad([p,q,t,s],col);
        };
        for k in 0..8{
            let angle=k as f32*(TAU/8.);
            if j%7==1||j%7==6{
                rib(m,26.755,angle,angle+0.172,blade);
                rib(m,26.755,angle+0.172,angle+0.34,blade);
            }else{
                rib(m,26.755,angle,angle+0.172,dark);
                rib(m,26.755,angle+0.172,angle+0.34,chrome);
            }
            rib(m,26.619,angle+0.041,angle+0.083,if k%2==0{cyan}else{pulse(tint,1)});
            rib(m,26.609,angle+0.189,angle+0.204,high(0xd8f7ff));
            rib(m,26.601,angle+0.274,angle+0.306,if j%3==2{dark}else{led(tint,3)});
            if j%4==0{
                let w=turn(start)+angle+0.341;
                m.beam(point(a,w,26.57),point(b,w+0.421,26.482),0.687,0.986,chrome);
            }
        }
        if j%7==0{
            make_arc(m,a.p,a.f,a.r,a.u,25.567,28.474,2.677,0.,TAU,48,shell,dark);
            make_arc(m,a.p,a.f,a.r,a.u,25.316,25.7,0.636,0.,TAU,48,ring,ring);
            m.end(ROAD,1430.);
        }
    }
    m.end(ROAD,1540.);
    for (i,u) in [-0.247,-0.146,-0.067,0.011,0.216,0.487,0.754,0.987,1.107,1.202,1.312].into_iter().enumerate(){
        let r=core(u);
        let color=if (4..=6).contains(&i){SEA}else if i%2==0{GOLD}else{0xff4e28};
        rotor(m,motion,r,color,if i%2==0{0.527}else{-0.731});
    }
}
fn rotor(m:&mut Mesh,motion:&mut Vec<Motion>,r:Road,color:u32,speed:f32){
    let rim=plate(0x243340);
    let hot=high(color);
    let shell=plate(SHELL);
    let bright=high(0xe9f6ff);
    let at=|a:f32,rad:f32,d:f32|r.p+(r.r*a.cos()+r.u*a.sin())*rad+r.f*d;
    let ring=|m:&mut Mesh,d:f32,inset:f32,width:f32,deep:f32,a:f32,b:f32,count,skin:Material,back:Material|{
        make_arc(m,r.p+d*r.f,r.f,r.r,r.u,inset,inset+width,deep,a,b,count,skin,back)
    };
    for s in [-1.,1.]{
        ring(m,s*3.645,22.871,2.494,1.814,0.,TAU,48,shell,rim);
        ring(m,s*3.714,22.591,0.317,0.363,0.,TAU,48,bright,hot);
        let pc=r.pos(0.,19.179)+r.f*(3.388*s);
        m.obb(pc,r.r*6.113,r.u*1.646,r.f*0.88,rim);
        m.panel(pc+r.f*s*0.912,-s*r.r*5.81,r.u*1.454,video(86));
        for a in [-0.31,0.31]{
            let u=TAU*0.25+a;
            m.beam(at(u,22.991,3.67*s),pc+r.r*a.signum()*-4.46,0.875,1.05,shell);
        }
    }
    m.end(ROAD,1120.);
    ring(m,0.,24.353,1.038,4.918,0.,TAU,48,rim,rim);
    for j in 0..9{
        let a=j as f32*TAU/9.;
        ring(m,0.,21.021,3.51,4.62,a,a+0.529,7,shell,rim);
        ring(m,0.,20.628,0.574,4.728,a,a+0.529,7,hot,hot);
        ring(m,0.,19.93,0.954,3.38,a,a+0.165,4,rim,bright);
        for h in [-2.352,2.352]{
            ring(m,h,21.783,1.135,0.29,a+0.099,a+0.427,5,rim,rim);
            ring(m,h*1.078,21.937,0.826,0.34,a+0.105,a+0.275,5,hot,hot);
        }
    }
    m.end_at(ROAD,0.,1130.,(FX_ID+motion.len())as u32);
    motion.push(Motion::Rotor{hub:r.p,axis:r.f,rad_s:speed,phase:r.p.z*0.051});
}
