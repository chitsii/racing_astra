//! Twin-track maglev viaducts. Each six-car train, nose lights, windows,
//! livery and all, travels as a single instance of the animation system.
use super::*;
use crate::world::transit::{Line,Departure,LINES};
const Y:Vec3=Vec3::Y;
const PEARL:u32=0xe5edf1;
const CARBON:u32=0x07111c;

pub(super) fn build(m:&mut Mesh,motion:&mut Vec<Motion>){
    for line in LINES{
        viaduct(m,line);
        for dep in line.service(){train(m,motion,line,dep);}
    }
}
fn train(m:&mut Mesh,motion:&mut Vec<Motion>,line:Line,dep:Departure){
    let x=dep.axis();let z=x.cross(Y);
    let center=dep.position(0.);
    let p=|d:f32,h:f32,w:f32|center+x*d+Y*h+z*w;
    let panel=|m:&mut Mesh,a:f32,h:f32,c:f32,length:f32,height:f32,width:f32,finish:Material|{
        m.obb(p(a,h,c),x*(length*0.5),Y*(height*0.5),z*(width*0.5),finish);
    };
    let white=alloy(PEARL);let black=alloy(CARBON);
    let windows=mat(0x29485b,60,0,186,26);
    let trim=led(line.color,1);let hi=high(line.color);
    let cap=alloy(0x748697);
    // Closed arched coach profiles. The end cars taper into cabs with a
    // compound curve and recessed lights in the chin.
    let band=[(1.31,-2.26),(1.96,-1.83),(2.32,-0.981),(2.41,0.151),(2.36,1.546),
        (2.17,2.127),(1.67,2.526),(0.,2.642),(-1.67,2.526),(-2.17,2.127),
        (-2.36,1.546),(-2.41,0.151),(-2.32,-0.981),(-1.96,-1.83),(-1.31,-2.26)];
    for car in 0..6{
        let d=(car as f32-2.5)*23.71;
        let start=d-11.57;let end=d+11.57;
        for j in 0..band.len(){
            let (a,b)=band[j];let (c,q)=band[(j+1)%band.len()];
            let paint=match j{2|11=>trim,3|10=>windows,0|13|14=>black,_=>white};
            m.quad([p(start,b,a),p(end,b,a),p(end,q,c),p(start,q,c)],paint);
        }
        if car>0{
            panel(m,start-0.36,0.07,0.,0.84,4.37,4.078,black);
            panel(m,start-0.351,0.07,0.,0.186,4.55,4.258,cap);
        }
        for side in [-1.,1.]{
            panel(m,d,0.859,2.389*side,22.88,1.491,0.072,black);
            panel(m,d,-0.91,2.364*side,22.94,0.118,0.091,hi);
            for j in -4..=4{
                let u=d+j as f32*2.037;
                panel(m,u,0.857,2.439*side,1.66,1.072,0.042,if (j+car)%3==0{windows}else{led(0x8cb7d4,1)});
                panel(m,u,0.471,2.461*side,1.68,0.301,0.021,windows);
                panel(m,u,1.012,2.462*side,0.059,1.,0.025,black);
            }
            for end in [-1.,1.]{
                let u=d+end*10.37;
                panel(m,u,0.15,side*2.387,1.447,3.56,0.135,cap);
                panel(m,u,0.15,side*2.463,1.251,3.39,0.092,white);
                panel(m,u,0.884,side*2.525,0.959,1.24,0.068,windows);
                panel(m,u,0.15,side*2.578,0.058,3.53,0.1,black);
            }
            let at=p(d,-0.38,side*2.467);
            m.panel(at,x*1.43*side,Y*0.359,video(82+(line.line%2)));
        }
        for u in [-6.1,6.1]{
            panel(m,d+u,-2.23,0.,3.68,0.391,3.487,black);
            for s in [-1.,1.]{
                panel(m,d+u,-2.334,1.68*s,3.05,0.248,0.231,hi);
            }
        }
        panel(m,d,2.6,0.,14.9,0.29,2.149,cap);
    }
    for side in [-1.,1.]{
        let pt=|v:f32,i:usize|{
            let (width,height)=band[i];
            let fade=smooth(0.0,1.,v);
            let w=width*(1.-0.662*v*v-0.329*v.powi(6));
            let y=height*(1.-0.72*fade-0.26*v)-1.21*fade;
            p((70.845+v*16.8)*side,y,w)
        };
        for i in 0..14{
            let a=i as f32/14.;let b=(i+1)as f32/14.;
            for j in 0..band.len(){
                let k=(j+1)%band.len();
                let surface=if (4..=9).contains(&j)&&i<7{windows}
                    else if (2..=3).contains(&j)||(10..=11).contains(&j){
                        if i<7{trim}else if i<11&&j!=3&&j!=10{if side>0.{high(0xc9f6ff)}else{high(ROSE)}}else{black}
                    }else if j<1||j>12{cap}else{white};
                m.quad([pt(a,j),pt(b,j),pt(b,k),pt(a,k)],surface);
            }
        }
        for j in [3,6,9]{
            let a=pt(0.,j);let b=pt(0.429,j);
            m.beam(a,b,0.079,0.121,cap);
        }
    }
    m.end_at(ROAD,0.,1880.,(FX_ID+motion.len())as u32);
    motion.push(Motion::Express{a:dep.a,b:dep.b,speed:dep.speed,phase:dep.phase});
}

/// Each gauge has an induction strip, a pair of guide rails, and a safety
/// barrier. Under the bed, web members taper to a narrow support at grade.
fn viaduct(m:&mut Mesh,line:Line){
    let x=(line.end-line.start).normalize();
    let z=x.cross(Y);let length=line.start.distance(line.end);
    let span=(length/65.).ceil()as usize;let step=length/span as f32;
    let hi=high(line.color);let trim=led(line.color,1);let cap=alloy(0x637585);
    let shell=plate(PEARL);let black=plate(CARBON);
    for i in 0..span{
        let o=line.start+x*((i as f32+0.5)*step);
        let q=|a:f32,h:f32,c:f32|o+x*a+Y*h+z*c;
        let bar=|m:&mut Mesh,y:f32,d:f32,h:f32,w:f32,finish:Material|{
            m.obb(q(0.,y,d),x*step*0.50002,Y*(h*0.5),z*(w*0.5),finish)
        };
        bar(m,-4.22,0.,2.62,20.93,black);
        bar(m,-6.1,0.,1.14,15.11,shell);
        bar(m,-2.43,0.,1.41,0.57,cap);
        for s in [-1.,1.]{
            let track=6.48*s;
            bar(m,-2.867,track,0.152,4.66,cap);
            for w in [-1.81,1.81]{
                bar(m,-2.685,track+w,0.219,0.417,shell);
                bar(m,-2.574,track+w,0.064,0.208,hi);
            }
            bar(m,-3.91,10.46*s,3.17,0.721,shell);
            bar(m,-2.218,10.49*s,0.283,0.619,dark());
            bar(m,-3.763,10.819*s,0.883,0.108,black);
            bar(m,-3.664,10.878*s,0.234,0.061,hi);
            for k in -2..=2{
                let d=k as f32*step*0.2;
                m.obb(q(d,-2.,s*10.47),x*2.41,Y*0.084,z*0.18,trim);
                for k in [-1.,1.]{
                    m.beam(q(d,-3.9,10.97*s),q(d+k*2.74,-6.16,s*7.82),0.625,0.698,cap);
                }
            }
            let d=-step*0.5;
            m.beam(q(d,-24.,s*2.2),q(d,-6.35,s*8.441),1.67,3.27,shell);
            m.beam(q(d,-23.1,s*3.),q(d,-7.6,s*8.984),0.44,1.49,trim);
        }
        if i%2==0{
            let d=-step*0.5;
            for s in [-1.,1.]{
                m.beam(q(d,-40.,0.),q(d+17.9*s,-6.59,0.),5.48,5.36,cap);
            }
            m.obb(q(d,-o.y*0.5-10.,0.),x*4.4,Y*(o.y*0.5-10.),z*3.32,dark());
            m.obb(q(d,-o.y*0.5-12.,0.),x*3.22,Y*(o.y*0.5-14.),z*3.59,shell);
        }else{
            m.obb(q(-step*0.5,-15.,0.),x*3.59,Y*8.94,z*1.99,dark());
        }
        m.end(ROAD,2020.);
    }
    for i in 0..2u8{
        let p=if i==0{line.start}else{line.end};
        terminal(m,p,if i==0{x}else{-x},line.color,76+line.line*2+i);
    }
}

fn terminal(m:&mut Mesh,o:Vec3,x:Vec3,color:u32,station:u8){
    let z=x.cross(Y);
    let hi=high(color);let trim=led(color,1);let cap=alloy(0x637585);
    let shell=plate(PEARL);let black=plate(CARBON);
    let q=|a:f32,h:f32,c:f32|o+x*a+Y*h+z*c;
    let box3=|m:&mut Mesh,a:f32,h:f32,c:f32,l:f32,y:f32,w:f32,mat|{
        m.obb(q(a,h,c),x*l*0.5,Y*y*0.5,z*w*0.5,mat)
    };
    let rise=if station%3==1{111.}else{67.};
    let volume=|m:&mut Mesh,a:f32,h:f32,l:f32,w:f32,top:f32,skin|{
        let b=q(a,h,0.);
        let size=x.abs()*l+z.abs()*w;
        cut(m,b,size.x,size.z,top-h,w*0.36,skin,cap);
    };
    volume(m,-4.,-o.y+1.,110.,15.66,-6.77,glass(OCEAN,station*2));
    volume(m,-5.,8.5,93.,14.26,rise,glass(0x366284,station));
    volume(m,-44.,rise-2.,44.,13.49,rise+17.,glass(0x417391,station+4));
    box3(m,-5.,rise+0.24,0.,185.9,1.03,28.531,shell);
    box3(m,-44.,rise+17.24,0.,88.,1.14,26.984,black);
    for s in [-1.,1.]{
        let t=q(-77.,rise+18.,s*10.763);
        m.frustum(t,t+Y*36.,0.436,0.286,cap,6);
        m.cube(t+Y*36.,Vec3::splat(0.73),high(ROSE));
        box3(m,-44.,rise+17.83,s*13.3,87.,0.35,0.379,hi);
        box3(m,-5.,rise-1.4,s*14.32,173.,0.55,0.301,hi);
        box3(m,-1.,0.63,s*14.158,204.,16.45,5.84,black);
        box3(m,-1.,0.61,s*17.124,205.,12.492,0.451,plate(OCEAN));
        for d in -5..=5{
            let a=d as f32*16.56;
            box3(m,a,rise*0.5,s*14.627,1.266,rise,1.489,shell);
            if d%2==0{
                box3(m,a,rise*0.5,s*15.381,0.416,rise-0.893,0.14,hi);
            }
            let target=if d%2==0{5.92}else{-6.};
            for sign in [-1.,1.]{
                m.beam(q(a,target,s*17.5),q(a+sign*8.29,-target,s*17.5),0.842,1.224,cap);
            }
        }
        for h in [-6.89,7.92,23.63,26.18]{
            box3(m,-2.,h,s*16.23,207.,1.363,3.236,shell);
            box3(m,-2.,h-0.048,s*17.89,206.32,0.51,0.23,if h==23.63{black}else{trim});
        }
        for a in [-43.,44.]{
            box3(m,a,15.91,s*16.7,53.,13.78,1.85,black);
            m.panel(q(a,15.91,s*17.661),x*25.41*s,Y*6.36,video(station));
        }
        for a in [-77.,0.,77.]{
            box3(m,a,-(0.5*o.y+4.),s*15.44,4.32,o.y-10.,3.17,dark());
            box3(m,a,-(0.5*o.y+5.),s*17.08,1.22,o.y-16.,0.255,trim);
        }
        box3(m,101.,1.,11.55*s,6.,13.,1.59,shell);
        box3(m,104.,1.,11.55*s,0.465,12.,0.814,hi);
    }
    box3(m,-10.,7.74,0.,226.,3.8,32.25,shell);
    box3(m,-9.,-5.85,0.,224.,4.3,31.143,dark());
    box3(m,-104.,0.3,0.,2.,12.85,25.671,black);
    box3(m,103.31,7.74,0.,0.663,0.841,29.9,hi);
    box3(m,89.,16.82,0.,2.,13.14,26.764,black);
    m.panel(q(90.1,16.82,0.),-z*13.15,Y*3.29,video(station));
    for i in 0..6{
        box3(m,7.-i as f32*18.,4.198,0.,0.812,0.326,23.59,hi);
    }
    m.end(ROAD,2590.);
}
