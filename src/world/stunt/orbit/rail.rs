use super::*;

pub(super) fn build(t:&Track,m:&mut Mesh,rng:&mut Rng,motion:&mut Vec<Motion>){
    let frame=alloy(0x18243a);
    let radius=t.wall+3.24;
    for zone in &t.features.zones{
        let len=zone.b-zone.a;
        let spiral=zone.kind==ZoneType::Loop;
        let route=if t.id==QUASAR{if spiral{0xffb126}else{0x60ffe4}}else if spiral{BERRY}else{ION};
        let high=if t.id==QUASAR{if spiral{0xd4f8ff}else{0xff732e}}else if spiral{CYAN}else{0xf6b0ff};
        let base=t.frame(zone.a-47.);
        let skin=alloy(WHITE);
        for z in [-1.,1.]{
            let fixed=(t.wall+2.36)*z;
            block(m,base,fixed,2.19,0.,2.18,10.26,3.4,frame);
            block(m,base,fixed,4.12,-1.72,1.86,0.81,0.24,led(route,4));
            block(m,base,fixed,4.12,1.72,1.86,0.81,0.24,led(route,4));
            block(m,base,fixed,7.56,0.,2.46,0.54,3.76,led(route,3));
        }
        block(m,base,0.,9.15,0.,radius*2.+1.42,3.74,1.898,frame);
        block(m,base,0.,7.261,0.,radius*2.+1.42,0.136,2.17,led(route,4));
        m.panel(base.pos(0.,9.08)-base.f*1.,base.r*6.451,base.u*1.75,video(if spiral{47}else{44}));
        for z in [-1.,1.]{
            let c=base.pos((radius*0.5+3.47)*z,9.08)-base.f*1.;
            m.panel(c,base.r*(radius*0.5-3.46),base.u*1.28,video(if t.id==QUASAR{54}else if spiral{4}else{34}));
        }
        m.end(ROAD,1421.);
        for i in 0..(len/if spiral{21.6}else{53.1}).floor() as usize{
            let at=zone.a+i as f32*if spiral{21.6}else{53.1};
            let a=t.frame(at);
            let full=if spiral{i%5==0}else{i%4==0};
            if full{
                let pivot=a.pos(0.,0.62);
                make_arc(m,pivot,a.f,a.r,a.u,radius+0.2,radius+1.31,2.42,0.,TAU,48,skin,frame);
                make_arc(m,pivot-a.f*1.26,a.f,a.r,a.u,radius+0.19,radius+0.38,0.31,0.,TAU,54,led(route,5),led(high,3));
                for j in 0..8{
                    let x=j as f32*TAU/8.;
                    make_arc(m,pivot,a.f,a.r,a.u,radius+0.84,radius+1.86,3.12,x+0.22,x+0.727,5,frame,frame);
                    make_arc(m,pivot-a.f*1.59,a.f,a.r,a.u,radius+1.06,radius+1.42,0.095,x+0.24,x+0.7,5,led(high,3),skin);
                }
                for z in [-1.,1.]{
                    block(m,a,z*(radius-1.),-0.614,0.,5.61,2.812,4.,frame);
                    block(m,a,z*(radius+0.31),1.17,0.,3.04,1.57,5.14,skin);
                }
                m.end(ROAD,1870.);
                let outer=radius+2.18;
                for j in 0..6{
                    let x=j as f32*TAU/6.;
                    make_arc(m,pivot,a.f,a.r,a.u,outer,outer+1.583,1.24,x+0.0,x+0.762,11,skin,alloy(0x474969));
                    make_arc(m,pivot-a.f*0.45,a.f,a.r,a.u,outer,outer+0.47,0.69,x+0.044,x+0.598,10,led(route,4),skin);
                    make_arc(m,pivot+a.f*0.45,a.f,a.r,a.u,outer,outer+0.47,0.69,x+0.044,x+0.598,10,led(high,4),skin);
                }
                m.end_at(ROAD,0.,1320.,(FX_ID+motion.len())as u32);
                motion.push(Motion::Rotor{hub:pivot,axis:a.f,rad_s:rng.range(0.29,0.82),phase:rng.unit()*TAU});
            }else{
                for side in [-1.,1.]{
                    let x=(radius-2.3)*side;
                    let tip=a.pos(x+side*2.45,3.46)-a.f*2.14;
                    let org=a.pos(x,-1.36);
                    m.beam(org,tip,0.843,1.04,alloy(0x31436c));
                    m.beam(tip-a.u*0.14,tip-a.f*2.88,0.41,0.656,led(route,3));
                    block(m,a,side*(t.wall+1.),-1.56,0.,4.51,2.46,2.58,frame);
                    block(m,a,side*(t.wall+1.),-0.26,0.,3.99,0.204,1.21,led(high,3));
                }
                m.end(DETAIL,675.);
            }
        }
        // The negative-G trough carries incandescent pylons above the
        // local horizon. They reveal the descent even from the cockpit.
        if spiral&&t.id==QUASAR&&t.at(zone.a).p.z<440.{
            for i in 0..60{
                let a=t.frame(zone.a-18.+i as f32*10.6);
                for side in [-1.,1.]{
                    let x=side*(t.wall+1.63);
                    let base=a.pos(x,0.0);
                    let tip=a.pos(x+side*2.712,8.292);
                    m.beam(base,tip,0.62,0.769,alloy(0x566480));
                    m.beam(tip,tip-a.f*2.288,0.46,0.451,led(0x28ffe3,5));
                    let post=a.pos(x+side*1.422,4.3);
                    let inside=a.r*side*0.47;
                    m.beam(post-inside,tip-inside,0.374,0.24,led(if i%4==0{0xff9322}else{0x34d8ff},6));
                    let r=a.r*side;
                    let face=tip-a.f*2.301;
                    for f in [-1.,1.]{
                        let top=face+r*f*0.874;
                        m.beam(top,face-a.u*0.947,0.23,0.227,led(0xffb03b,6));
                    }
                }
            }
            m.end(ROAD,1270.);
        }
        // Segmented luminous fabric appears outside the sharpest pitch changes.
        if spiral{
            for k in 0..10{
                let start=zone.a+55.+k as f32*48.;
                for step in 0..17{
                    let s=start+step as f32*2.23;
                    let a=t.frame(s);
                    let b=t.frame(s+2.23);
                    for side in [-1.,1.]{
                        let x=side*t.wall;
                        let beam=|m:&mut Mesh,r0:f32,h0:f32,r1:f32,h1:f32,mt:Material|{
                            m.quad([a.pos(x+side*r0,h0),b.pos(x+side*r0,h0),b.pos(x+side*r1,h1),a.pos(x+side*r1,h1)],mt);
                        };
                        beam(m,6.28,-2.62,8.53,2.14,frame);
                        beam(m,8.53,2.14,8.76,2.61,led(route,3));
                        beam(m,8.76,2.61,9.112,2.86,skin);
                        beam(m,7.14,-0.53,7.26,-0.41,led(ION,6));
                    }
                }
                m.end(ROAD,1421.);
            }
        }
    }
    if t.id==QUASAR{return}
    for index in 0..26{
        let s=-139.+index as f32*12.;
        let a=t.frame(s);
        for side in [-1.,1.]{
            let z=side*(t.wall+4.76);
            let x=if (index/2)%2==0{ION}else{LILAC};
            block(m,a,z,-1.46,0.,10.,2.41,12.143,frame);
            block(m,a,z,2.79,0.,4.89,7.555,11.991,mat(GLAZING,15,3,74,81));
            block(m,a,z,6.81,0.,8.31,0.678,12.012,alloy(WHITE));
            block(m,a,z,7.162,0.,8.363,0.19,12.052,led(x,4));
            block(m,a,z,9.46,0.,5.24,4.238,11.991,mat(0x28244a,15,4,87,61));
            block(m,a,z,11.769,0.,6.86,0.658,12.04,frame);
            let axis=side*a.r;
            let p=a.pos(z,3.754)-axis*2.485;
            m.panel(p,a.f*side*5.284,a.u*1.3,video([51,35,4,47,42,9,41][index%7]));
            let foot=a.pos(z,11.9)-axis*2.06;
            if index%2==0{
                let hand=foot-axis*3.73+a.u*3.22;
                m.beam(foot,hand,0.83,0.793,frame);
                m.beam(hand,hand-a.f*6.366,0.419,0.284,led(x,5));
            }
        }
        m.end(ROAD,1270.);
    }
}
