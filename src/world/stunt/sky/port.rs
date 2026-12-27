use super::*;

pub(super) fn build(t:&Track,m:&mut Mesh,rng:&mut Rng,motion:&mut Vec<Motion>){
    let n=(t.len/92.).round()as i32;
    for i in 0..n{
        let s=i as f32*t.len/n as f32;
        if on_ramp(t,s){continue}
        let r=t.frame(s);
        let dark=alloy(0x283545);
        let y=Vec3::Y;
        let in_water=r.p-y*(r.p.y+6.);
        if i%3==0{
            m.frustum(in_water,r.p-y*26.,5.15,2.66,dark,11);
            m.frustum(r.p-y*26.,r.p-y*19.,2.66,3.04,alloy(STEEL),11);
            m.cylinder(r.p-y*21.,r.p-y*20.58,3.15,led(CYAN,4),12);
            for sign in [-1.,1.]{
                let base=r.p-y*19.;
                m.beam(base,r.pos(sign*10.46,-1.5),1.41,1.93,alloy(WHITE));
                m.beam(base-y*4.,r.pos(sign*5.,-1.5),1.24,0.86,dark);
                m.cylinder(in_water+r.r*sign*4.,base+r.r*sign*1.8,0.36,alloy(ORANGE),7);
            }
        }else{
            for z in [-1.,1.]{
                let outer=r.pos((t.wall+4.67)*z,-6.36);
                m.beam(outer,r.pos(z*8.1,-1.05),1.51,2.41,alloy(WHITE));
                m.beam(outer,r.pos(z*11.1,-1.19)+r.f*7.34,0.55,0.51,alloy(GRAPHITE));
                let radius=if i%2==0{3.47}else{2.65};
                m.frustum(outer-y*2.3,outer-y*0.86,radius*0.74,radius,dark,16);
                m.cylinder(outer-y*0.86,outer+y*0.3,radius,alloy(WHITE),16);
                m.cylinder(outer-y*2.5,outer-y*2.07,radius*0.77,led(CYAN,6),16);
                m.cylinder(outer-y*0.17,outer,radius*1.031,flat(ORANGE),16);
                m.panel(outer-r.f*(radius+0.05)-y*0.23,r.r*1.56,y*0.37,sign(45));
            }
        }
        m.end(ROAD,2350.);
    }
    for (index,j) in t.features.jumps.iter().enumerate(){
        for s in [j.at-7.,j.exit()+7.]{
            let a=t.frame(s);
            let z=if s<j.at{-1.}else{1.};
            let gate=s<j.at;
            for i in [-1.,1.]{
                let wall=t.wall*i;
                block(m,a,wall+2.*i,0.,0.,4.,2.61,12.,alloy(0x39455c));
                block(m,a,wall+2.*i,1.35,0.,3.93,0.146,12.,flat(WHITE));
                block(m,a,wall+2.*i,1.45,-4.51,3.97,0.15,1.59,flat(ORANGE));
                let r=a.pos(wall+3.*i,0.);
                let up=Vec3::Y;
                let rect=alloy(0xaeb9c9);
                let end=r+up*16.2+a.r*i*3.+a.f*z*1.3;
                let strut=end-up*5.;
                m.beam(r,end,1.12,1.18,rect);
                m.beam(r+a.f*z*4.16,strut,0.65,0.85,alloy(GRAPHITE));
                m.beam(end-up*3.,end+up*0.47,0.71,0.84,flat(if gate{ORANGE}else{0x036ea8}));
                m.obb(end+up*0.28,a.f*0.64,up*0.113,a.r*0.52,led(0xff2513,4));
                let label=if gate{42}else{45};
                m.obb(strut,a.f*1.22,up*3.81,a.r*1.074,alloy(WHITE));
                m.panel(strut-a.f*1.39,-up*3.6,a.r*1.,video(label));
                for k in 0..4{
                    let p=r.lerp(end,0.32+k as f32*0.12);
                    m.beam(p-a.r*i*1.06-a.f*0.7,p-a.r*i*2.03-a.f*1.,0.414,0.36,led(if gate{YELLOW}else{CYAN},5));
                }
                for j in 0..9{
                    let s=s+z*(6.+4.41*j as f32);
                    let road=t.frame(s);
                    block(m,road,wall+0.5*i,1.379,0.,0.46,1.894,0.42,alloy(GRAPHITE));
                    block(m,road,wall+0.5*i,2.331,0.,0.529,0.36,0.466,led(if gate{ORANGE}else{CYAN},4));
                }
                let hub=a.pos((t.wall+9.06)*i,-4.32);
                for dx in [-2.39,2.39]{
                    m.beam(hub+a.f*dx,a.pos((t.wall+1.7)*i,-1.32)+a.f*dx,0.54,0.65,alloy(0xdce8ed));
                }
                m.cylinder(hub-Vec3::Y*1.27,hub-Vec3::Y*0.73,4.89,alloy(GRAPHITE),32);
                m.cylinder(hub-Vec3::Y*1.61,hub-Vec3::Y*1.31,4.61,led(0x1be6ff,4),32);
                fan(m,hub,Vec3::Y,a.r,Vec3::Y.cross(a.r).normalize(),5.21,if i<0.{2.3}else{-2.1},motion,rng);
            }
            m.end(ROAD,1660.);
        }
        let r=t.frame(j.exit()+j.incline+83.);
        if index%2==0{
            for k in 0..3{
                let s=j.exit()+j.incline+130.+k as f32*17.;
                let a=t.frame(s);
                let base=a.p;
                make_arc(m,base,a.f,a.r,a.u,18.2,19.1,1.08,0.,TAU*0.5,46,alloy(GRAPHITE),alloy(0x48627b));
                make_arc(m,base-a.f*0.38,a.f,a.r,a.u,18.1,18.4,0.53,0.,TAU*0.5,46,led(CYAN,4),alloy(WHITE));
                for z in [-1.,1.]{
                    block(m,a,z*15.,-0.76,0.,9.4,1.55,3.27,alloy(GRAPHITE));
                    block(m,a,z*18.68,1.,0.,2.49,3.71,2.24,alloy(ORANGE));
                }
            }
        }else{
            for side in [-1.,1.]{
                let hub=r.pos((t.wall+21.)*side,5.);
                fan(m,hub,r.f,r.r,r.u,14.5,side*0.71,motion,rng);
                m.beam(hub-r.u*15.,r.pos(8.*side,-1.32),2.4,2.6,alloy(0xc9d4e5));
            }
        }
        m.end(ROAD,1700.);
    }
    for j in -6..9{
        let s=16.*j as f32;
        let r=t.frame(s);
        let can=alloy(0xd8e7f8);
        for z in [-1.,1.]{
            let x=19.8*z;
            block(m,r,x,-1.31,0.,17.6,2.74,16.1,can);
            block(m,r,x,-0.43,0.,17.65,0.46,16.13,alloy(0x223044));
            block(m,r,x,2.,0.,12.5,3.952,15.92,alloy(0x171d29));
            block(m,r,x,4.11,0.,13.4,0.52,16.05,can);
            block(m,r,x,5.92,0.,11.,3.28,15.98,mat(0x375572,15,4,61,68));
            block(m,r,x,7.69,0.,12.92,0.43,16.08,alloy(WHITE));
            block(m,r,x-0.92*z,7.55,0.,11.74,0.17,16.05,led(ORANGE,3));
            m.panel(r.pos(z*13.07,2.47),r.f*z*5.21,r.u*1.265,video(rng.pick(&[39,4,1,9,7,45])));
            for k in [-2,2]{
                block(m,r,z*13.27,1.89,k as f32*3.78,0.313,4.,0.38,can);
            }
            block(m,r,14.64*z,7.9,0.,0.24,6.87,0.28,can);
            m.panel(r.pos(14.608*z,10.74)+r.f*z*1.82,r.f*z*1.87,r.u*0.49,mat(0xffffff,17,if j%2==0{1}else{18},0,174));
        }
        m.end(ROAD,1290.);
    }
}
pub(in crate::world::stunt) fn fan(m:&mut Mesh,o:Vec3,f:Vec3,r:Vec3,u:Vec3,radius:f32,rate:f32,motion:&mut Vec<Motion>,rng:&mut Rng){
    let r=(r-f*f.dot(r)).normalize();
    let base=alloy(WHITE);let dark=alloy(0x212b3d);
    let v=radius;
    make_arc(m,o,f,r,u,v*0.89,v,v*0.28,0.,TAU,51,base,dark);
    make_arc(m,o-f*(v*0.17),f,r,u,v*0.912,v*0.936,v*0.069,0.,TAU,48,led(CYAN,4),base);
    for k in 0..6{
        let a=k as f32*TAU/6.;
        let dir=r*a.cos()+u*a.sin();
        m.beam(o+f*(v*0.16),o+dir*v+f*(v*0.063),v*0.058,v*0.059,dark);
        make_arc(m,o-f*v*0.189,f,r,u,v*0.955,v*1.016,v*0.128,a,a+0.25,5,alloy(ORANGE),base);
    }
    m.end(ROAD,1620.);
    for k in 0..10{
        let a=k as f32*TAU/10.;
        let dir=r*a.cos()+u*a.sin();
        let tangent=u*a.cos()-r*a.sin();
        let inside=o+dir*(v*0.187);
        let tip=o+(dir*0.82+tangent*0.25)*v;
        let wing=(tangent*0.12+f*0.067)*v;
        m.quad([inside-wing*0.34,tip-wing*0.76,tip+wing,inside+wing*0.34],base);
        m.beam(tip-wing*0.83,tip+wing,0.13,0.18,alloy(ORANGE));
    }
    m.cylinder(o-f*v*0.19,o+f*v*0.13,v*0.187,dark,16);
    m.frustum(o-f*v*0.176,o-f*v*0.22,v*0.186,0.001,alloy(0xfc4b0b),18);
    m.end_at(DETAIL,0.,1106.,(FX_ID+motion.len())as u32);
    motion.push(Motion::Rotor{hub:o,axis:f,rad_s:rate,phase:rng.unit()*TAU});
}
