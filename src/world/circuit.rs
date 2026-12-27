use super::*;
use crate::track::Road;
pub(super) fn road(t:&Track,m:&mut Mesh,rng:&mut Rng){
    let count=t.points.len();
    let steel=alloy(0xa3aab2);let chrome=alloy(0xc3ccd7);
    let concrete=surface(2,0xe8f4ff);let dark=flat(0x222b36);
    let accent=[0xef3613,0x1664e9,0x843aff,0xe87f21,0x12bff4,0x11d6b2][t.id];
    let curb=[0xe02017,0x146bb4,0xd92660,0x24262e,0x225bd5,0x038484][t.id];
    let h=t.half;let wall=t.wall;
    for section in (0..count).step_by(36){
        let end=(section+36).min(count);
        for i in section..end{
            let (a,b)=(t.points[i],t.points[(i+1)%count]);
            let s=i as f32*t.step;let sn=s+t.step;
            let bridge=t.bridge(s);let tunnel=t.tunnel(s);
            let pavement=mat(0xffffff,10,t.id as u8,(h*10.)as u8,if tunnel{1}else if t.lamps(s){2}else{0});
            // Carry continuous rubber deposition fields in the road's otherwise
            // unused vertex colour. Keep them locked to the physics guide line.
            let vertex=|r:Road,d:f32,s:f32|{
                let mut v=pavement.v(r.pos(d,0.),r.u,vec2(d,s),1.);
                let prev=t.at(s-13.).pace;
                let next=t.at(s+13.).pace;
                let decel=(prev*prev-next*next)/52.;
                v.col[0]=((0.5+0.5*r.line/h)*255.).round()as u8;
                v.col[1]=(decel*24.).clamp(0.,255.)as u8;
                v.col[2]=(r.curve.abs()*r.pace.powi(2)*18.).clamp(0.,255.)as u8;
                v
            };
            for (left,right) in [(-h,0.),(0.,h)]{
                m.four([vertex(a,left,s),vertex(a,right,s),vertex(b,right,sn),vertex(b,left,sn)]);
            }
            for side in [-1.,1.]{
                let d=wall*side;
                let strip=|m:&mut Mesh,d1:f32,y1:f32,d2:f32,y2:f32,mt:Material| {
                    let aa=a.pos(side*d1,y1);let ab=a.pos(side*d2,y2);
                    let ba=b.pos(side*d1,y1);let bb=b.pos(side*d2,y2);
                    let n=(ab-aa).cross(ba-aa).normalize_or_zero()*side;
                    let v=|p,uv,ao|mt.v(p,n,uv,ao);
                    let w=(ab-aa).length()/3.;
                    m.four([v(aa,vec2(0.,s/3.),1.),v(ab,vec2(w,s/3.),1.),v(bb,vec2(w,sn/3.),1.),v(ba,vec2(0.,sn/3.),1.)])
                };
                let color=if (s/2.55).floor()as i32%2==0{0xf5f5ee}else{curb};
                let raised=a.curve.abs()>0.0026&&!tunnel;
                if raised {
                    let mt=mat(color,11,0,0,160);
                    strip(m,h,0.,h+0.47,0.063,mt);
                    strip(m,h+0.47,0.063,h+0.87,0.07,mt);
                    strip(m,h+0.87,0.07,h+0.91,-0.013,dark);
                }else{strip(m,h,0.0,h+0.92,-0.014,surface(10,0x858889))}
                strip(m,h+0.895,-0.016,wall+0.62,-0.036,if t.urban()||bridge||tunnel{surface(2,0xceced9)}else if t.id==4{mat(0xf0f8ff,12,4,0,205)}else if t.id==3{surface(91,0xffc57a)}else{surface(7,0xebe7ca)});
                strip(m,wall+0.58,-0.036,wall+0.58,if bridge{-1.59}else{-4.},concrete);
                if !bridge&&!tunnel{
                    strip(m,wall+0.56,-0.045,wall+4.2,-0.93,if t.urban(){concrete}else if t.id>=3{mat(0xffffff,12,t.id as u8,0,230)}else{surface(4,0xe9ffca)});
                }
                let pit=t.delta(s,0.).abs()<101.;
                if t.urban()||pit||bridge||tunnel {
                    strip(m,wall,0.,wall+0.12,0.91,concrete);
                    strip(m,wall+0.12,0.91,wall+0.54,0.91,flat(0x93969b));
                    strip(m,wall+0.54,0.91,wall+0.54,-0.13,concrete);
                    strip(m,wall+0.016,0.098,wall+0.023,0.195,flat(if (i/4)%2==0{accent}else{0xf8efd7}));
                    if !tunnel{
                        strip(m,wall+0.175,1.12,wall+0.178,1.21,steel);
                        strip(m,wall+0.176,1.21,wall+0.29,1.21,chrome);
                    }
                }else{
                    // Corrugated galvanized barrier with separated crests catching the sun.
                    for j in 0..2 {
                        let y=0.275+j as f32*0.269;
                        strip(m,wall+0.081,y,wall,y+0.066,steel);
                        strip(m,wall,y+0.066,wall+0.026,y+0.124,chrome);
                        strip(m,wall+0.026,y+0.124,wall,y+0.189,steel);
                        strip(m,wall,y+0.189,wall+0.106,y+0.25,chrome);
                        strip(m,wall+0.106,y+0.25,wall+0.11,y+0.27,steel);
                    }
                    strip(m,wall+0.11,0.812,wall+0.21,0.812,chrome);
                }
                if t.id==5&&!tunnel{
                    let stripe=if side<0.{0x008bc3}else{0x00b88a};
                    strip(m,wall+0.091,0.79,wall+0.107,0.832,glow(stripe,if i%19>3{2}else{0}));
                }
                if t.id==4&&!bridge&&!tunnel&&!pit{
                    let bank=|r:Road|0.7+noise(r.p.xz()*0.115)*0.86;
                    let snow=mat(0xf3f8ff,12,4,0,240);
                    let points=|r:Road|[r.pos((wall+0.74)*side,-0.36),r.pos((wall+1.24)*side,bank(r)*0.82),r.pos((wall+1.9)*side,bank(r)),r.pos((wall+4.5)*side,-0.8)];
                    let p=points(a);let q=points(b);
                    for j in 0..3{m.quad([p[j],p[j+1],q[j+1],q[j]],snow);}


                }
                if !tunnel && i%3==0{
                    let top=if t.urban()||pit||bridge{1.22}else{0.844};
                    m.obb(a.pos((wall+0.23)*side,top*0.5),a.f*0.081,a.u*top*0.51,a.r*0.06,steel);
                    if i%9==0&&!pit{
                        m.obb(a.pos(d,top-0.051),a.f*0.019,a.u*0.047,a.r*0.08,glow(if side<0.{0xffd584}else{0xff4820},1));
                    }
                }
                if bridge {
                    strip(m,wall+0.58,-1.59,0.,-1.59,flat(0x515560));
                    strip(m,wall+0.6,-0.43,wall+0.6,-1.34,alloy(if t.id==0{0xd6d9da}else{0x394456}));
                    if i%21==0{
                        let p=a.pos(side*wall*0.71,-1.36);
                        m.obb(p-Vec3::Y*36.,a.f*1.5,Vec3::Y*36.5,a.r*1.35,concrete);
                    }
                }
                if tunnel{
                    let stone=surface(2,0xadb7c6);
                    let maxy=6.85;
                    strip(m,wall+0.41,0.81,wall+0.41,4.85,stone);
                    strip(m,wall+0.41,4.85,wall-1.63,maxy,stone);
                    strip(m,wall-1.63,maxy,0.,maxy,stone);
                    strip(m,wall+0.399,1.33,wall+0.398,1.51,glow(0x18ceff,2));
                    strip(m,wall*0.52,maxy-0.043,wall*0.52+0.075,maxy-0.043,glow(0xf9bf68,4));
                    if i%6==0{
                        m.obb(a.pos(side*wall*0.74,6.55),a.f*2.03,a.u*0.072,a.r*0.24,glow(0xffddd1,14));
                        m.beam(a.pos(side*(wall+0.28),0.8),a.pos(side*(wall+0.28),4.76),0.21,0.17,steel);
                    }
                    if !t.tunnel(s-t.step)||!t.tunnel(sn){
                        let e=if t.tunnel(sn){a}else{b};
                        m.obb(e.pos(d+side*1.3,3.67),e.f*0.91,e.u*3.9,e.r*1.27,concrete);
                        m.obb(e.pos(d*0.54,7.29),e.f*1.15,e.u*0.82,e.r*wall*0.67,concrete);
                        m.obb(e.pos(d*0.54,6.59),e.f*1.29,e.u*0.065,e.r*wall*0.67,glow(0x40e4fc,5));
                    }
                }
            }
        }
        m.end(ROAD,1540.);
        for i in section..end{
            let a=t.points[i];let s=i as f32*t.step;
            let delta=t.delta(s,0.);let pit=delta.abs()<101.;
            if t.tunnel(s){continue}
            for side in [-1.,1.]{
                let d=(wall+0.38)*side;
                if pit||t.urban()&&!t.bridge(s)||delta.abs()<190.{
                    let b=t.at(s+t.step);
                    let f=mat(0x575f6b,20,0,126,114);
                    let points=[a.pos(d,0.75),b.pos(d,0.75),b.pos(d,3.41),a.pos(d,3.41)];
                    let n=-a.r*side;
                    m.four([f.v(points[0],n,vec2(s,0.),1.),f.v(points[1],n,vec2(s+t.step,0.),1.),
                      f.v(points[2],n,vec2(s+t.step,2.7),1.),f.v(points[3],n,vec2(s,2.7),1.)]);
                    if i%4==0{
                        m.cylinder(a.pos(d,0.78),a.pos(d,3.51),0.045,steel,5);
                        m.cylinder(a.pos(d,3.51),a.pos(d-0.5*side,4.13),0.045,steel,5);
                        m.beam(a.pos(d,3.46),t.at(s+t.step*4.).pos(d,3.46),0.044,0.044,chrome);
                    }
                }
                if i%4==0&&(pit||i%143<24)&&!t.bridge(s){
                    let p=t.at(s+2.*t.step);
                    let sw=side*(wall-0.045);
                    let board=if pit {1+((i/12)%9)as u8}else{2+((i/143)%8)as u8};
                    m.panel(p.pos(sw,if pit{0.55}else{1.53}),p.f*(-2.*t.step*side),p.u*if pit{0.42}else{0.605},sign(board));
                }
                if i%12==0 && ((a.curve>0.008&&side<0.)||(a.curve< -0.008&&side>0.)){
                    let eye=-a.f*0.71-a.r*side*0.71;
                    let x=Vec3::Y.cross(eye);
                    let p=a.pos((wall+1.6)*side,1.92);
                    m.cylinder(p-Vec3::Y*1.99,p+Vec3::Y*0.35,0.05,steel,6);
                    let mt=sign(16);
                    m.panel(p,x*(-side)*1.92,Vec3::Y*0.57,mt);
                }
            }
        }
        m.end(CUTOUT,490.);
    }
    // Braking distance boards tied to the AI brake envelope.
    let mut last=-200.;
    for i in 0..count{
        let p=t.points[i];let s=i as f32*t.step;
        if p.pace>40.||t.at(s-9.).pace<p.pace||t.at(s+9.).pace<p.pace||s-last<122.{continue}
        last=s;
        let side=if p.curve>0.{-1.}else{1.};
        for (j,d) in [50.,100.,150.].iter().enumerate(){
            if t.tunnel(s-*d){continue;}
            let r=t.at(s-*d);
            let a=r.pos(side*(wall+0.39),1.916);
            m.cylinder(a-Vec3::Y*2.01,a+Vec3::Y*0.26,0.045,steel,6);
            m.panel(a,r.r*1.12,Vec3::Y*0.535,sign(13+j as u8));
        }
        m.end(DETAIL,640.);
    }
    gantry(t,m,0.,[10,11,12,24,25,26][t.id],true);
    for i in 1..3{let s=t.len*(i as f32/3.);if !t.tunnel(s){gantry(t,m,s,rng.pick(&[2,4,6,7,8,9]),false)}}
    for i in 0..27 {
        let s=(i as f32-14.)*7.5;
        for side in [-1.,1.]{flag(m,t.at(s),side,wall+1.35,if i%3==2{18}else{17},6.9);}
    }
    m.end(DETAIL,605.);
    for i in 0..(t.len/85.)as i32{
        let s=i as f32*85.;
        if t.tunnel(s)||t.bridge(s)||t.delta(s,0.).abs()<125.{continue}
        let r=t.at(s);let side=if r.curve>0.{-1.}else{1.};
        if rng.chance(0.57){
            let n=(-r.f-side*r.r*0.8).normalize();let x=Vec3::Y.cross(n);
            let p=r.pos(side*(wall+7.4),4.2);
            m.obb(p,x*6.35,Vec3::Y*1.65,n*0.078,dark);
            m.panel(p+n*0.09,x*6.25,Vec3::Y*1.55,sign(rng.pick(&[1,2,3,4,5,6,7,9,[20,21,22,27,28,29][t.id]])));
            for side in [-1.,1.]{m.beam(p+x*side*4.4-Vec3::Y*1.36,p+x*side*4.4-Vec3::Y*10.,0.21,0.21,steel);}
        }else if rng.chance(0.47){
            for j in 0..6{flag(m,t.at(s+j as f32*6.2),side,wall+2.4,if i%2==0{18}else{17},5.62)}
        }
        m.end(DETAIL,670.);
    }
}

pub(super) fn gantry(t:&Track,m:&mut Mesh,s:f32,id:u8,grid:bool){
    let r=t.frame(s);let d=t.wall+1.11;
    let fg=alloy(0xb8bfca);let bg=flat(0x111622);
    for signum in [-1.,1.]{
        let k=d*signum;
        for j in [-0.65,0.65]{
            m.beam(r.pos(k,-2.)+r.f*j,r.pos(k,8.43)+r.f*j,0.233,0.297,fg);
        }
        for i in 0..8{let y=i as f32;
            m.beam(r.pos(k,y)-r.f*0.64,r.pos(k,y+1.)+r.f*0.64,0.062,0.089,fg);
            m.beam(r.pos(k,y)+r.f*0.64,r.pos(k,y+1.)-r.f*0.64,0.062,0.089,fg);
        }
        m.obb(r.pos(k,2.59),r.f*0.91,r.u*3.26,r.r*0.49,bg);
        m.obb(r.pos(k,2.59),r.f*0.924,r.u*3.25,r.r*0.12,flat(0xed3c14));
    }
    m.obb(r.pos(0.,7.11),r.f*0.59,r.u*1.395,r.r*(d+0.62),bg);
    for side in [-1.,1.]{
        let p=r.pos(0.,7.11)+r.f*(0.607*side);
        m.panel(p,-r.r*side*5.7,r.u*1.25,sign(id));
        for x in [-1.,1.]{
            m.panel(p+r.r*(d+5.8)*0.5*x,-r.r*side*(d-5.8)*0.5,r.u*1.23,sign(if grid{1}else{18}));
        }
    }
    for h in [5.67,8.55]{m.obb(r.pos(0.,h),r.f*0.67,r.u*0.046,r.r*(d+0.6),fg);}
    if grid{
        m.obb(r.pos(0.,5.33),r.f*0.4,r.u*0.364,r.r*1.94,bg);
        for i in -2..=2{for h in [5.19,5.49]{
            m.cylinder(r.pos(i as f32*0.675,h)-r.f*0.441,r.pos(i as f32*0.675,h)-r.f*0.44,0.137,mat(0xffffff,26,(i+2)as u8,0,0),12);
            m.panel(r.pos(i as f32*0.675,h)-r.f*0.452,r.r*0.128,r.u*0.128,mat(0xffffff,26,(i+2)as u8,0,0));
        }}
    }
    m.end(DETAIL,1080.);
}

fn flag(m:&mut Mesh,r:Road,side:f32,d:f32,id:u8,height:f32){
    let p=r.pos(side*d,0.);
    let up=Vec3::Y;
    m.cylinder(p-up*2.,p+up*height,0.037,alloy(0xb1b5bc),6);
    let right=(r.r*0.67+r.f*side*0.77).normalize();
    let mt=mat(0xffffff,17,id,0,171);
    for i in 0..9{
        let v=|k:i32,x:f32|{
            let u=k as f32/9.;
            let q=p+up*(height-0.055-4.19*u)+right*(0.026+x*(1.17-0.12*u*u))+r.f*(0.128*(6.*u+x).sin()*x);
            mt.v(q,-r.f,vec2(u,1.-x),1.)
        };
        m.four([v(i,0.),v(i,1.),v(i+1,1.),v(i+1,0.)])
    }
}
