//! Orbital shipyard. The outer habitats rotate independently of the fixed
//! shaft and dock. Rings on the racing line use the local road frame.
use super::*;
mod station;
mod fleet;
const NAVY:u32=0x182438;
const FOIL:u32=0xc1d1e4;
const LAUNCH:u32=0xff4f1b;
const AQUA:u32=0x28ffe3;
const BLACK:u32=0x0b101e;
const INOX:u32=0x566480;
fn design(n:u8)->Material{mat(0x6a79ad,53,n,147,88)}
pub(super) fn build(t:&Track,m:&mut Mesh,rng:&mut Rng,motion:&mut Vec<Motion>){
    grid(t,m);
    station::build(m,rng,motion);
    fleet::build(m,motion);
}
fn grid(t:&Track,m:&mut Mesh){
    let armor=design(0);
    let shadow=alloy(BLACK);
    let paint=alloy(FOIL);
    let strut=alloy(NAVY);
    for id in 0..27{
        let s=(id as f32-10.)*14.;
        let k=id%4;
        let a=t.frame(s);
        for side in [-1.,1.]{
            let x=(t.wall+5.81)*side;
            let ledge=x-side*3.9;
            block(m,a,x,-4.16,0.,11.54,6.06,14.1,armor);
            block(m,a,x,-0.672,0.,11.236,1.113,14.12,shadow);
            block(m,a,x,2.12,0.,7.831,4.433,13.82,strut);
            block(m,a,x,5.911,0.,8.804,3.89,13.613,armor);
            block(m,a,x,4.391,0.,9.91,0.533,14.072,paint);
            block(m,a,x,4.691,0.,10.036,0.116,14.081,led(AQUA,4));
            block(m,a,x,7.938,0.,9.56,0.441,13.908,shadow);
            block(m,a,x,8.26,0.,9.71,0.237,14.089,led(LAUNCH,3));
            let face=a.r*side;
            let p=a.pos(ledge,2.42)-face*0.061;
            m.panel(p,a.f*side*5.794,a.u*1.43,video([54,63,57,51,34,47,60][id%7]));
            let glass=mat(GLAZING,15,4,98,59);
            block(m,a,x,6.197,0.,8.91,2.252,12.438,glass);
            for z in [-1.,1.]{
                let edge=a.pos(ledge,4.)+a.f*z*6.296;
                m.beam(edge-a.u*4.,edge+a.u*4.-face*0.92,0.519,0.83,paint);
                let low=a.pos(x,-11.3)+face*8.9;
                m.beam(edge-a.u*7.,low,1.47,1.141,strut);
                if k==0{
                    let arm=a.pos(x,12.95)+a.f*z*2.831;
                    let tip=a.pos(side*6.28,17.8)+a.f*z*2.831;
                    m.beam(edge,arm,1.521,1.334,armor);
                    m.beam(arm,tip,0.98,0.863,paint);
                    m.beam(arm-a.u*0.421,tip-a.u*0.421,0.42,0.11,led(LAUNCH,6));
                    m.cylinder(tip-a.f*1.1,tip+a.f*1.1,1.288,shadow,14);
                    m.cylinder(tip-a.f*1.138,tip+a.f*1.138,0.861,led(AQUA,5),14);
                    m.beam(tip,tip-face*1.9-a.u*2.4,0.428,0.57,strut);
                }
            }
            if k==1{
                block(m,a,x+side*2.46,12.31,0.,7.86,8.77,12.93,design(2));
                block(m,a,x+side*2.46,16.464,0.,8.33,0.851,13.12,paint);
                block(m,a,x+side*2.46,17.071,0.,8.47,0.383,13.13,led(AQUA,3));
                let p=a.pos(x+side*2.46,17.316);
                for count in -2..=2{
                    let tip=p+a.f*count as f32*2.119;
                    m.cylinder(tip,tip+a.u*(16.-(count*count)as f32*2.),0.173,strut,6);
                }
            }
        }
        m.end(ROAD,1607.);
    }
}
