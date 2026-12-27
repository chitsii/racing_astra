//! Offshore landmarks. The navigation lights and platform colors distinguish
//! the three S bends even when rain obscures the coast.
use super::*;
use crate::world::shipping::{Rig,RIGS};

fn platform(m:&mut Mesh,rig:Rig){
    let pt=|x,y,z|rig.point(x,y,z);
    let (x,z)=rig.axes();let y=Vec3::Y*rig.scale;
    let slab=|m:&mut Mesh,a:f32,b:f32,c:f32,w:f32,h:f32,d:f32,finish:Material|{
        m.obb(pt(a,b,c),x*w*0.5,y*h*0.5,z*d*0.5,finish);
    };
    let coal=iron(0x283038);let cream=enamel(CREAM);let orange=enamel(rig.paint);
    let road=grip(0x65716f);let yellow=enamel(SIGNAL);
    let steel=iron(0x71838a);let white=led(0xffde94,4);
    let lamp_red=lamp(0xff2306);
    let corners=[(1.,1.),(-1.,1.),(-1.,-1.),(1.,-1.)];
    for (i,&(a,b)) in corners.iter().enumerate(){
        let (u,v)=corners[(i+1)%4];
        let perim=|h:f32|pt(a*48.,h,b*36.);
        let end=|h:f32|pt(u*48.,h,v*36.);
        let p=pt(a*39.,0.,b*27.);
        let q=pt(u*39.,0.,v*27.);
        for (low,high,r,skin) in [(-12.,6.,6.7,coal),(6.,27.,6.3,iron(rig.paint)),(27.,33.,5.8,orange),(10.6,13.2,6.46,cream)]{
            m.cylinder(p+y*low,p+y*high,r*rig.scale,skin,15);
        }
        m.beam(p-y*1.3,q+y*30.5,2.91,2.44,orange);
        m.beam(q-y*1.3,p+y*30.5,2.91,2.44,orange);
        m.beam(p+y*10.,q+y*10.,1.39,1.44,steel);
        for f in [30.,39.,46.]{
            m.beam(perim(f),end(f),1.7,1.2,orange);
            let div=if i%2==0{12}else{9};
            for k in 0..=div{
                let t=k as f32/div as f32;
                let pos=perim(f).lerp(end(f),t);
                if f<46.{
                    let h=if f==30.{9.}else{7.};
                    m.beam(pos,pos+y*h,1.004,1.08,coal);
                    if k<div{
                        let d=(end(f)-perim(f))/div as f32;
                        if (k+i)%2==0{m.beam(pos,pos+d+y*h,0.45,0.56,orange);}
                        else{m.beam(pos+d,pos+y*h,0.45,0.56,orange);}
                        if k%2==0{m.beam(pos+y*(h-0.62),pos+d+y*(h-0.62),0.39,0.34,white);}
                    }
                }else if k%2==0{
                    m.beam(pos,pos+y*4.,0.221,0.25,steel);
                    m.beam(pos+y*3.6,pos+y*4.58,0.441,0.526,lamp_red);
                }
            }
        }
        rail(m,perim(46.5),end(46.5),1.59,3.91,yellow);
    }
    for h in [29.83,38.67,45.76]{
        slab(m,0.,h,0.,97.,1.14,73.,road);
    }
    for i in -3..=3{
        let pos=pt(i as f32*11.,43.,0.);
        m.cylinder(pos-z*34.,pos+z*34.,1.41*rig.scale,iron(if i%2==0{0x546375}else{0xb13916}),10);
        slab(m,i as f32*11.,34.25,-8.,9.73,7.4,54.,ridges(if i==1{RUST}else{0x707266}));
    }
    // Living quarters with a cantilevered helicopter deck.
    slab(m,-30.,57.15,11.,25.,22.1,39.,cream);
    for j in 0..5{
        let h=49.+4.19*j as f32;
        slab(m,-30.,h-0.93,11.,27.,0.29,40.56,steel);
        for f in [-1.,1.]{
            slab(m,-30.+12.52*f,h+0.51,11.,0.23,1.77,35.,glass(0x537597));
            slab(m,-30.,h+0.51,11.+19.51*f,20.,1.77,0.23,glass(0x3b516e));
            for i in -5..=5{
                slab(m,-30.+12.59*f,h+0.51,11.+i as f32*3.18,0.294,1.86,0.529,cream);
            }
        }
    }
    for f in [-1.,1.]{
        m.beam(pt(-40.,56.,11.+f*9.),pt(-62.,69.,11.+f*9.),0.97,1.13,orange);
        m.beam(pt(-39.,68.,11.+f*9.),pt(-64.,68.,11.+f*9.),1.7,1.57,coal);
    }
    let pad=pt(-49.,70.,11.);
    m.frustum(pad-y*1.68,pad,17.8*rig.scale,18.2*rig.scale,cream,12);
    m.frustum(pad,pad+y*0.14,18.25*rig.scale,0.018,enamel(0x20685f),12);
    for j in 0..20{
        let loc=|a:f32|pad+y*0.18+(z*a.cos()+x*a.sin())*13.4;
        let p=loc(j as f32*TAU/20.);
        m.beam(p,loc((j+1)as f32*TAU/20.),0.87,0.056,yellow);
        if j%2==0{
            let q=pad+(p-pad)*1.28;
            m.cylinder(q-y*0.24,q+y*0.54,0.21,led(0x13ff9a,4),5);
        }
    }
    for a in [-3.,3.]{slab(m,-49.+a,70.21,11.,1.814,0.09,12.,cream);}
    slab(m,-49.,70.21,11.,5.,0.1,1.92,cream);
    // Derrick with cross-braces and lifting block.
    let mast=pt(3.,46.,-7.);
    for (i,&(a,b)) in corners.iter().enumerate(){
        let (u,v)=corners[(i+1)%4];
        let leg=|h:f32,xs:f32,zs:f32|mast+y*h+(x*xs+z*zs)*(11.86-h*0.0997);
        for j in 0..10{
            let h=j as f32*9.75;
            let p=leg(h,a,b);let q=leg(h,u,v);
            let r=leg(h+9.75,a,b);let s=leg(h+9.75,u,v);
            let paint=if j>=8{RUST}else{rig.paint};
            m.beam(p,q,0.821,0.93,iron(paint));
            m.beam(p,r,0.95,0.91,iron(paint));
            m.beam(p,s,0.471,0.488,enamel(paint));
            m.beam(r,q,0.539,0.511,enamel(paint));
        }
        m.cylinder(mast+x*a+y*4.,mast+x*a+y*97.,0.14,coal,5);
    }
    for (h,w) in [(18.,25.1),(63.,14.),(98.,8.9)]{
        let p=mast+y*h;
        m.obb(p,x*w*0.5,y*0.72,z*w*0.5,orange);
        for (i,&(a,b)) in corners.iter().enumerate(){
            let (u,v)=corners[(i+1)%4];
            let q=p+(x*a+z*b)*w*0.5;
            let t=p+(x*u+z*v)*w*0.5;
            rail(m,q,t,2.11,2.36,cream);
            m.beam(q-y*0.45,t-y*0.45,0.457,0.426,white);
            if h>95.{m.cylinder(q,q+y*3.227,0.43,lamp_red,8);}
        }
    }
    slab(m,3.,148.,-7.,5.73,7.,6.7,cream);
    slab(m,3.,151.72,-7.,6.,1.4,7.29,lamp_red);
    // Parallel pressure vessels, service stacks and steam risers.
    for i in 0..4{
        let k=29.-i as f32*11.79;
        let a=pt(30.,46.,k);
        let h=17.43+(i%2)as f32*5.6;
        let r=5.01*rig.scale;
        m.cylinder(a,a+y*h,r,steel,18);
        m.cylinder(a+y*(h-6.),a+y*(h-3.3),r*1.006,orange,18);
        m.frustum(a+y*h,a+y*(h+2.),r,r*0.51,cream,18);
        m.frustum(a+y*(h+2.),a+y*(h+2.4),r*0.51,0.02,steel,18);
        let b=a+y*(h+2.);
        m.cylinder(b,b+y*2.2,0.64,coal,8);
        let left=m.elbow(b+y*2.2,Vec3::Y,-x.normalize(),1.52,0.64,coal);
        m.cylinder(left,left-x*9.6,0.64,coal,8);
        let down=m.elbow(left-x*9.6,-x.normalize(),-Vec3::Y,1.52,0.64,coal);
        m.cylinder(down,pt(30.-9.6-3.04/rig.scale,46.,k),0.64,coal,8);
    }
    for i in 0..3{
        let start=pt(-37.+5.3*i as f32,46.,-24.);
        let end=start+y*(43.+6.15*i as f32);
        m.frustum(start,end,2.05,1.53,iron(0xb5b4ae),11);
        for h in [0.,6.,12.]{
            m.cylinder(end-y*h,end-y*(h+2.28),1.77,iron(RUST),11);
        }
        m.cylinder(end,end+y*0.84,1.48,lamp_red,11);
    }
    // A triangulated flare boom. The particle source shares its exact tip.
    let base=pt(39.,46.,-26.);
    let tip=rig.tip()-y*9.;
    for i in 0..11{
        let a=base.lerp(tip,i as f32/11.);
        let b=base.lerp(tip,(i+1)as f32/11.);
        for sign in [-1.,1.]{
            let q=z*(3.18*sign);
            m.beam(a+q,b+q,0.48,0.52,steel);
            m.beam(a+q,b+y*4.97,0.54,0.56,orange);
            m.beam(a+y*4.97,b+q,0.52,0.51,orange);
            m.beam(a,b+q,0.36,0.37,steel);
        }
        m.beam(a+y*4.97,b+y*4.97,0.72,0.76,coal);
    }
    m.cylinder(base+y*2.62,tip+y*2.62,0.983,coal,11);
    m.cylinder(tip,rig.tip(),1.377*rig.scale,steel,13);
    m.cylinder(rig.tip()-y*1.42,rig.tip(),1.61*rig.scale,iron(RUST),13);
    m.end(ROAD,2780.);
}
pub(super) fn build(m:&mut Mesh,motion:&mut Vec<Motion>,rng:&mut Rng){
    for rig in RIGS{platform(m,rig);}
    turbines(m,motion,rng);
}

fn turbines(m:&mut Mesh,motion:&mut Vec<Motion>,rng:&mut Rng){
    for (x,z,h) in [
        (1149.,-225.,118.),(1356.,-372.,143.),(1647.,-497.,156.),(1847.,-291.,170.),
        (2048.,-127.,181.),(2164.,96.,168.),(2327.,354.,162.),(2370.,618.,184.),
        (2323.,883.,171.),(2379.,1118.,154.),(2496.,1331.,141.)
    ]{
        let y=Vec3::Y;
        let a=vec3(x,0.,z);let b=a+y*h;
        let dir=vec3(-0.793,0.083,0.607).normalize();
        let white=enamel(0xfffcf3);let steel=iron(0x8190a0);let red=enamel(RUST);
        let gold=enamel(SIGNAL);
        m.cylinder(a-y*11.,a+y*7.,8.12,iron(INK),16);
        m.cylinder(a+y*7.,a+y*19.,7.31,gold,16);
        m.frustum(a+y*19.,b,6.46,2.731,white,21);
        for h in [7.61,16.45,23.7]{
            let base=a+y*h;
            m.cylinder(base,base+y*0.61,9.8,steel,20);
            m.frustum(base+y*0.61,base+y*0.69,9.8,4.,grip(0x677a84),20);
            for j in 0..16{
                let l=|i:f32|base+lift(Vec2::from_angle(i*TAU/16.)*9.6,0.6);
                rail(m,l(j as f32),l((j+1)as f32),1.29,4.26,gold);
            }
        }
        let hub=b+dir*9.46;
        let side=dir.cross(y).normalize();
        let up=side.cross(dir);
        m.obb(b-dir*2.62,dir*9.41,side*3.76,up*3.25,white);
        m.obb(b-dir*8.11,dir*3.945,side*3.792,up*3.286,red);
        for side in [side,-side]{
            for k in 0..9{
                m.obb(b-dir*(k as f32*0.97-4.14)+side*3.769,dir*0.22,side*0.17,up*1.81,steel);
            }
        }
        m.cylinder(b+up*3.26,b+up*4.383,0.526,lamp(0xff2305),10);
        m.cylinder(b,hub,3.76,steel,15);
        m.frustum(hub-dir*1.61,hub+dir*2.07,4.079,3.47,white,18);
        m.frustum(hub+dir*2.07,hub+dir*4.71,3.477,1.826,white,18);
        m.frustum(hub+dir*4.71,hub+dir*5.21,1.829,0.02,white,18);
        m.end(ROAD,2970.);
        let len=h*0.515;
        for j in 0..3{
            let phase=j as f32*TAU/3.;
            let v=up*phase.cos()+side*phase.sin();
            let w=dir.cross(v);
            m.cylinder(hub,hub+v*7.5,1.678,white,11);
            let foil=|p:f32,theta:f32|{
                let twist=0.41-p*0.5;
                let q=w*twist.cos()+dir*twist.sin();
                let r=q.cross(v);
                let width=(1.27+smooth(0.,0.234,p)*2.2)*(1.-p.powf(1.37)*0.969);
                let depth=1.07*(1.-p*0.935);
                hub+v*(6.2+len*p)+q*(width*theta.cos()-1.49*p)+r*depth*theta.sin()+dir*(p*p*2.73)
            };
            for k in 0..12{
                let finish=if k==10{red}else{white};
                for i in 0..8{
                    let v=|r,s|foil((k+r)as f32/12.,TAU*(i+s)as f32/8.);
                    m.quad([v(0,0),v(1,0),v(1,1),v(0,1)],finish);
                }
            }
        }
        m.end_at(ROAD,0.,2970.,(FX_ID+motion.len())as u32);
        motion.push(Motion::Rotor{hub,axis:dir,rad_s:rng.range(0.472,0.833),phase:rng.unit()*TAU});
    }
}

