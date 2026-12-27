use super::*;
use crate::world::shipping::LIGHTS;

pub(super) fn build(m:&mut Mesh,rng:&mut Rng){
    let up=Vec3::Y;
    let scarlet=enamel(0xc6271e);let white=enamel(0xffefd7);let metal=iron(0x262829);
    let black=iron(INK);let stone=riprap(0xc4bba8);
    for (idx,(x,h,z,heading)) in LIGHTS.into_iter().enumerate(){
        let p=vec3(x,0.,z);let direction=lift(Vec2::from_angle(heading.to_radians()),0.);
        let side=up.cross(direction);let k=h/65.;
        let lens=p+up*h;
        let paint=if idx==2{enamel(0x16a08d)}else{scarlet};
        let footing=p+up*8.;
        // A stone breakwater, with randomly tumbled four-legged armor units.
        m.cylinder(p-up*14.,footing,21.1,stone,25);
        m.frustum(footing,footing+up*0.17,21.1,0.01,grip(0xb1b3ad),25);
        for j in 0..8{
            let q=p+direction*(14.6+j as f32*14.);
            m.obb(q,direction*7.12,up*5.91,side*10.,stone);
            m.obb(q+up*6.07,direction*7.1,up*0.26,side*10.59,grip(0xaca49f));
            if j%2==0{
                m.obb(q+up*6.,direction*7.22,up*0.62,side*1.7,enamel(SIGNAL));
            }
        }
        for j in 0..114{
            let mut off=direction*rng.range(12.,121.)+side*(rng.range(9.,17.)*if j%2==0{-1.}else{1.});
            if j<53{
                let angle=(j as f32/52.-0.5)*4.797;
                off=(side*angle.sin()-direction*angle.cos())*rng.range(20.,26.);
            }
            let center=p+off+up*rng.range(-1.,4.1);
            let s=lift(Vec2::from_angle(rng.unit()*TAU),0.);
            let u=up.cross(s);
            let scale=rng.range(2.74,4.47);
            let coat=if j%3==0{riprap(0x817d76)}else{stone};
            for axis in [s+up*1.1,-s+up*1.1,u-up*0.53,-u-up*0.53]{
                m.frustum(center-axis*0.23,center+axis*scale,scale*0.59,scale*0.334,coat,5);
                m.frustum(center+axis*scale,center+axis*(scale+0.06),scale*0.334,0.001,coat,5);
            }
        }
        let pos=|v:f32|lens+up*(v*k);
        for (a,b,r,s,mat) in [
            (-59.,-53.5,10.56,10.,metal),(-53.5,-43.,9.9,8.48,white),
            (-43.,-33.,8.48,7.55,paint),(-33.,-23.,7.55,6.74,white),
            (-23.,-13.,6.74,5.97,paint),(-13.,-7.,5.97,5.64,white),
            (-7.,-4.4,5.64,8.7,black),(-4.4,-3.61,8.7,8.7,white),
            (-3.61,-2.7,8.7,4.71,black),(-2.7,2.66,4.68,4.58,lamp(0xffedb3)),
            (2.64,3.38,6.21,6.,black),(3.38,7.18,6.,1.23,paint),(7.18,13.,0.421,0.16,metal),
            (12.82,13.51,0.376,0.17,lamp(0xff1f07)),
        ]{m.frustum(pos(a),pos(b),r*k,s*k,mat,20);}
        for j in 0..18{
            let radial=|j:usize|lift(Vec2::from_angle(j as f32*TAU/18.)*k,0.);
            let d=radial(j);let u=d.cross(up);
            let e=radial(j+1);
            m.beam(pos(-2.8)+d*4.71,pos(2.73)+d*4.71,0.36,0.366,metal);
            rail(m,pos(-3.67)+d*8.59,pos(-3.67)+e*8.59,1.74,2.4,black);
            if j%3==1{
                for (y,r) in [(-45.,9.),(-36.,7.97),(-27.,7.27),(-17.,6.5)]{
                    m.obb(pos(y)+d*r,d*0.49,u*1.1,up*1.91,metal);
                    m.obb(pos(y)+d*(r+0.51),d*0.062,u*0.834,up*1.679,led(0xffc77b,1));
                    m.obb(pos(y)+d*(r+0.58),d*0.069,u*0.143,up*1.7,black);
                }
            }
        }
        let cottage=p+direction*41.+up*11.21;
        m.obb(cottage,direction*14.,up*5.2,side*7.,white);
        for s in [-1.,1.]{
            let wall=side*s*7.;
            let beam=side*s*4.-up*2.;
            m.obb(cottage+side*s*4.+up*7.,direction*15.1,beam,beam.cross(direction).normalize()*0.51,scarlet);
            for j in -2..=2{
                m.obb(cottage+wall+direction*(j as f32*5.4),direction*1.54,up*1.87,side*0.18,glass(0x787f7a));
            }
        }
        m.end(ROAD,2610.);
    }
}
