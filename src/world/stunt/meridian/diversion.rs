//! Infrastructure for the optional banked and inverted express lanes.
//! All distances are in the moving frame, including the service walkways
//! ninety degrees up the facade and the machinery overhead.
use super::*;

pub(super) fn build(t:&Track,m:&mut Mesh,motion:&mut Vec<Motion>){
    for i in 0..2{
        let f=t.district(i).unwrap();
        let side=f.high;
        let tint=[LIME,0xff325f][i];
        let alt=[SEA,0xffab50][i];
        let skin=plate([0xcedfe8,0x8093a5][i]);
        let accent=high(tint);
        let trench=alloy(0x111e31);
        let frame=|v:f32|{
            let s=f.a+v*f.len();
            let r=t.frame_at(s,side);
            Road{p:r.pos(side*t.wall*0.5,0.),..r}
        };
        let width=|v:f32|{
            let k=smooth(0.143,0.351,v.min(1.-v));
            9.04+k*(22.16+2.12*(v*TAU*4.).sin())
        };
        // A ribbed undercroft that flares into two broad reinforced shoulders.
        let sections=194;
        for j in 0..sections{
            let u=0.097+(j as f32*0.806/sections as f32);
            let v=0.097+((j+1)as f32*0.806/sections as f32);
            let a=frame(u);let b=frame(v);
            let w=width(u);let d=width(v);
            for s in [-1.,1.]{
                let p=|r:Road,k:f32,h:f32|r.pos(k*s,h);
                let strip=|m:&mut Mesh,l:f32,x:f32,lo:f32,h:f32,y:f32,hi:f32,coat:Material|{
                    let la=p(a,l,lo);let lb=p(b,x,lo);
                    let ha=p(a,h,hi);let hb=p(b,y,hi);
                    if s>0.{m.quad([la,ha,hb,lb],coat)}else{m.quad([ha,la,lb,hb],coat)}
                };
                strip(m,0.,0.,-3.2,w-1.,d-1.,-3.2,skin);
                strip(m,w-1.,d-1.,-3.2,w,d,-3.99,trench);
                strip(m,w,d,-3.99,w,d,-5.,if j%6==1{trench}else{accent});
                strip(m,w,d,-5.,w-3.5,d-3.5,-8.7,dark());
                strip(m,w-3.5,d-3.5,-8.7,0.,0.,-9.1,dark());
                strip(m,7.92,7.92,-3.12,8.48,8.48,-3.12,accent);
                strip(m,w*0.938,d*0.938,-3.14,w*0.956,d*0.956,-3.14,led(alt,3));
                for x in [0.19,0.27,0.636]{
                    let l=8.+(w-9.)*x;let r=8.+(d-9.)*x;
                    strip(m,l,r,-3.123,l+0.268,r+0.268,-3.123,trench);
                }
                if j%3==0{
                    m.beam(p(a,8.51,-2.855),p(b,w-1.4,-2.855),0.55,0.663,plate(0x475471));
                    m.beam(p(a,8.65,-2.531),p(b,w-1.61,-2.531),0.167,0.181,accent);
                    m.beam(p(a,0.11,-9.22),p(b,w-2.97,-8.97),0.886,0.423,plate(0x9aadc9));
                }
            }
            if j%12==11{m.end(ROAD,1640.);}
        }
        m.end(ROAD,1640.);
        // A truss at each entry. Reversal changes the destination, so
        // landmarks and destination panels are placed from the fork data.
        for v in [0.061,0.941]{
            let a=frame(v);
            let hot=if v<0.5{84+i as u8}else{86};
            let d=t.wall*0.5;
            let l=d*side;
            block(m,a,l+side*0.6,4.82,0.,0.467,13.02,1.58,trench);
            block(m,a,l+side*0.413,4.89,0.,0.241,12.718,1.653,accent);
            let head=a.pos(0.,9.75);
            block(m,a,0.,9.75,0.,d*2.16,4.353,1.259,trench);
            for h in [7.691,11.79]{block(m,a,0.,h,0.,d*2.18,0.213,1.341,accent);}
            for s in [-1.,1.]{
                m.panel(head-a.f*0.649*s,a.r*d*0.987*s,a.u*d*0.247,video(hot));
                let p=a.pos(l+side*0.527,3.361);
                m.beam(p+a.f*5.*s,a.pos(l*0.84,10.76)+a.f*0.29*s,0.61,0.531,skin);
                m.beam(a.pos(l+side*0.296,0.123)+a.f*5.*s,p+a.f*5.*s,0.442,0.465,trench);
            }
            m.end(ROAD,985.);
        }
        for j in 0..11{
            let u=0.189+j as f32*0.0622;
            let r=frame(u);
            let w=width(u);
            for s in [-1.,1.]{
                let step=|d:f32,h:f32,x:f32|r.pos(d*s,h)+r.f*x;
                m.beam(step(8.03,-6.153,-3.),step(12.05,2.73,0.),1.175,1.635,trench);
                m.beam(step(12.05,2.73,0.),step(11.33,6.158,-1.),1.219,1.43,skin);
                m.beam(step(11.87,2.42,-0.51),step(11.09,6.213,-1.64),0.445,0.652,accent);
                if w>25.{
                    fan(m,motion,r,s*20.04,if j%2==0{tint}else{alt});
                }
                let a=step(11.3,6.193,-1.);
                let b=step(11.3,6.193,-1.)+r.f*0.21;
                let u=r.u*0.247;
                let d=r.r*0.573;
                m.obb(a,d,u,r.f*0.4,high(alt));
                m.obb(b+r.u*0.79,d*0.58,u*2.41,r.f*0.32,trench);
                m.end(ROAD,1123.);
            }
            if j%2==0&&j!=0&&j!=10{
                let x=r.pos(0.,16.9);
                let radius=16.7;
                make_arc(m,r.p+r.u*0.19,r.f,r.r,r.u,radius,radius+1.976,3.45,-0.155,3.296,52,skin,trench);
                make_arc(m,r.p+r.u*0.19,r.f,r.r,r.u,radius-0.143,radius+0.24,0.946,-0.161,3.302,52,accent,accent);
                for s in [-1.,1.]{
                    m.panel(x-r.u*0.762-r.f*1.807*s,r.r*4.94*s,r.u*1.235,video(87+(j%5)as u8));
                    block(m,r,0.,16.23,s*1.48,10.26,2.951,0.617,trench);
                }
                m.end(ROAD,1410.);
            }
        }
    }
}

fn fan(m:&mut Mesh,motion:&mut Vec<Motion>,r:Road,d:f32,color:u32){
    let hub=r.pos(d,-1.41);
    let rim=plate(0x212d3f);let chrome=alloy(0xc0d7e3);
    m.cylinder(hub-r.u*2.,hub-r.u*0.59,7.127,rim,32);
    make_arc(m,hub,r.u,r.r,r.f,6.352,7.469,1.45,0.,TAU,32,chrome,rim);
    make_arc(m,hub+r.u*0.58,r.u,r.r,r.f,6.689,7.209,0.385,0.,TAU,32,high(color),high(color));
    m.frustum(hub-r.u*0.721,hub+r.u*0.78,1.942,1.262,rim,18);
    m.cylinder(hub+r.u*0.727,hub+r.u*0.82,0.894,led(color,3),18);
    m.end(ROAD,1105.);
    let at=|a:f32,rad:f32,h:f32|hub+r.r*rad*a.cos()+r.f*rad*a.sin()+r.u*h;
    for j in 0..12{
        let a=j as f32*TAU/12.;
        let blade=if j%3==2{alloy(0x328aa7)}else{chrome};
        let root=at(a,1.423,0.062);let tip=at(a+0.559,6.251,-0.121);
        m.quad([root,at(a+0.241,1.423,0.24),tip,at(a+0.336,6.25,-0.385)],blade);
        if j%3==0{
            m.quad([at(a+0.351,5.624,-0.195),at(a+0.522,5.624,0.118),tip,at(a+0.382,6.254,-0.301)],led(color,4));
        }
    }
    m.end_at(DETAIL,0.,791.,(FX_ID+motion.len())as u32);
    motion.push(Motion::Rotor{hub,axis:r.u,rad_s:d.signum()*2.673,phase:d});
}
