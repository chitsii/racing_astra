//! An operating geothermal station straddles the downhill valley.
use super::*;
const ENAMEL:u32=0xf4e7ca;
const RED:u32=0xeb340f;
const IRON:u32=0x38414b;
const INK:u32=0x111b22;
pub(crate) fn chimneys(t:&Track)->[Vec3;5]{
    [(-1.,4212.,87.,83.),(-1.,4282.,77.,98.),(-1.,4353.,91.,129.),
    (1.,4481.,62.,114.),(1.,4545.,75.,86.)].map(|(side,s,lane,h)|{
        let dir=if t.reverse{-1.}else{1.};
        t.frame(s*dir).pos(side*lane*dir,0.)+Vec3::Y*h
    })
}
pub(super) fn build(t:&Track,g:&Ground,m:&mut Mesh,motion:&mut Vec<Motion>){
    let dir=if t.reverse{-1.}else{1.};
    for (id,top) in chimneys(t).into_iter().enumerate(){
        let y=Vec3::Y;
        let h=(top.y-g.height(top.xz())).max(103.);
        let base=top-y*(h+23.);
        m.cylinder(base,top-y*68.,21.,flat(IRON),40);
        let ring=|v:f32|13.2+28.*(v-0.679).powi(2);
        for k in 0..16{
            let a=k as f32/16.;let b=a+0.0625;
            let p=top+y*(a-1.)*72.;
            let q=top+y*(b-1.)*72.;
            let rad=ring(a);let outer=ring(b);
            let skin=if k==15||k==12{RED}else if k%3==0{0xabaaaa}else{0xbfc2c2};
            m.frustum(p,q,rad,outer,flat(skin),40);
            if k%2==0{
                m.cylinder(p,p+y*0.23,rad+0.13,alloy(0x626568),40);
            }
            if k>=14{
                m.cylinder(q-y*0.33,q,outer+0.2,led(if k==14{RED}else{0xffb862},3),40);
            }
        }
        let center=top-y*35.;
        m.cylinder(center-y*2.2,center+y,ring(0.5)+0.3,flat(0x1a1a1d),36);
        let o=top+y*0.24;
        m.cylinder(o-y*0.4,o,15.98,alloy(INK),40);
        for i in 0..32{
            let a=TAU*i as f32/32.;
            let d=vec3(a.cos(),0.,a.sin());
            let e=y.cross(d);
            let p=top-y*70.+d*25.8;
            m.beam(p,p-y*23.-d*4.41+e*3.18,1.2,1.11,flat(0xaba595));
            if i%4==0{
                let mast=top+d*16.11;
                m.cylinder(mast-y*0.23,mast+y*0.93,0.39,alloy(IRON),6);
                m.cylinder(mast+y*0.93,mast+y*1.73,0.41,led(0xff0902,12),7);
                let sign=top-y*19.+d*13.931;
                m.panel(sign,e*5.,y*1.26,video(if id%2==0{53}else{62}));
            }
        }
        m.end(LAND,3148.);
    }
    let light=alloy(ENAMEL);
    let dark=alloy(IRON);
    let brace=alloy(RED);
    for side in [-1.,1.]{
        for i in 0..33{
            let s=4043.+17.*i as f32;
            let r=t.frame(s*dir);let b=t.frame((s+17.)*dir);
            let z=side*dir;
            let lane=z*(t.wall+6.38);
            let mast=r.pos(lane,0.);
            let cap=mast+r.u*9.2;
            m.obb(cap-r.u*12.,r.r*0.47,r.u*12.5,r.f*0.43,dark);
            m.obb(cap,r.f*0.51,r.u*0.48,r.r*3.,brace);
            for (y,a) in [(7.7,1.),(8.9,1.51)]{
                m.beam(mast+r.u*(y-1.41),cap+r.r*(a*z),0.251,0.28,dark);
            }
            for (k,x) in [-1.86,-0.37,1.494].into_iter().enumerate(){
                let a=r.pos(lane+x*z,10.1);
                let b=b.pos(lane+x*z,10.1);
                let delta=(b-a).normalize();
                let radius=if k==2{1.12}else{0.677};
                let white=k==1||k==2&&i%4==2;
                m.cylinder(a,b,radius,if white{light}else if k==2{brace}else{dark},10);
                m.cylinder(a-delta*0.286,a+delta*0.21,radius+0.12,dark,10);
                if k==0{
                    m.beam(a-r.r*(z*0.674),b-r.r*(z*0.674),0.138,0.182,led(0xf82801,5));
                }
            }
            if i%5==1{
                block(m,r,lane,10.,0.,6.82,3.8,2.,alloy(0x363943));
                block(m,r,lane-3.5*z,9.84,0.,0.29,3.5,2.02,led(0xffb52e,4));
            }
            if i%6==0||i==32{m.end(LAND,1103.);}
        }
    }
    for (id,at) in [4059.,4182.,4367.,4549.,4602.].into_iter().enumerate(){
        let s=at*dir;
        if t.features.jumps.iter().any(|j|t.delta(j.at+j.span*0.5,s).abs()<j.span*0.5+67.){continue}
        let r=t.frame(s);
        let width=t.wall+6.85;
        for side in [-1.,1.]{
            block(m,r,width*side,10.,0.,2.27,31.8,2.8,dark);
            block(m,r,width*side,16.,0.,2.31,9.56,2.89,brace);
            block(m,r,(width-1.25)*side,14.9,0.,0.31,2.47,3.51,led(0xffcf59,4));
            m.beam(r.pos((width-6.87)*side,17.1),r.pos(width*side,9.),0.89,0.88,dark);
            let x=r.pos(width*side,17.3);
            let z=r.f*side;
            let v=r.r*side;
            m.obb(x+z*2.22,v*3.47,r.u*3.7,r.f*0.67,alloy(0x282632));
            m.cylinder(x+z*2.77,x+z*3.112,3.54,light,32);
            m.cylinder(x+z*3.111,x+z*3.31,3.27,flat(0x090b0c),32);
            let hub=x+z*3.52;
            m.cylinder(hub-z*0.34,hub+z*0.32,0.539,led(RED,3),14);
            m.end(LAND,1330.);
            for i in 0..12{
                let a=TAU*i as f32/12.;
                let d=r.u*a.sin()+r.r*a.cos();let e=z.cross(d);
                let root=hub+d*0.47;
                let tip=hub+d*3.15+e*0.38;
                m.quad([root-e*0.07,root+e*0.12,tip+e*0.06-z*0.106,tip-e*0.61],alloy(0x928b81));
                m.beam(tip-e*0.61,tip+e*0.06-z*0.106,0.05,0.08,brace);
            }
            m.end_at(DETAIL,0.,540.,(FX_ID+motion.len())as u32);
            motion.push(Motion::Rotor{hub,axis:z,rad_s:1.06+side*0.24,phase:0.});
        }
        for (x,h,radius,skin) in [(0.,15.,1.46,brace),(-1.9,13.7,0.621,light),(1.48,13.,0.436,dark)]{
            let a=r.pos(width,h)+r.f*x;let b=r.pos(-width,h)+r.f*x;
            m.cylinder(a,b,radius,skin,16);
            for i in -4..=4{
                let at=r.pos(i as f32*3.62,h)+r.f*x;
                m.cylinder(at-r.r*0.21,at+r.r*0.21,radius+0.134,dark,16);
            }
        }
        block(m,r,0.,17.75,0.,width*2.,2.58,4.63,alloy(0x1b2128));
        block(m,r,0.,16.27,0.,width*2.,0.21,4.8,led(YELLOW,5));
        for d in [-1.,1.]{
            for i in [-1.,0.,1.]{
                let sign=if i==0.{if id%2==0{53}else{62}}else{60};
                m.panel(r.pos(i*9.,17.8)+r.f*(2.323*d),r.r*(-d*4.37),r.u*1.096,video(sign));
            }
            for h in [19.6,20.37]{
                let z=r.f*(d*1.66);
                m.beam(r.pos(-width,h)+z,r.pos(width,h)+z,0.09,0.086,brace);
            }
            for i in -7..=7{
                block(m,r,i as f32*2.02,19.68,d*1.66,0.091,1.621,0.13,dark);
            }
        }
        m.end(ROAD,1404.);
    }
}
