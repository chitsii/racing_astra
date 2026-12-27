//! The start line sits between the transit gallery and an open-air stadium.
//! The two cantilevered roofs sweep up to expose the skyline to the grid.
use super::*;
const Y:Vec3=Vec3::Y;
const X:Vec3=Vec3::X;
const Z:Vec3=Vec3::Z;
const Y0:f32=126.;

pub(super) fn build(m:&mut Mesh,rng:&mut Rng){
    let ice=plate(0xd9e2df);
    let grip=plate(0x333941);
    let carbon=plate(0x0e1a2a);
    let chrome=alloy(0xc7cddd);
    let lo=mat(0x42789b,60,0,157,45);
    // Promenades and machine rooms beneath the road at the start.
    cut(m,vec3(0.,2.,6.),199.,35.,Y0-11.,12.,glass(0x285479,94),grip);
    cut(m,vec3(0.,Y0-13.,5.),202.,37.,10.,11.,carbon,ice);
    for side in [-1.,1.]{
        let width=if side>0.{24.}else{13.};
        let color=if side>0.{SEA}else{SUNSET};
        let strip=high(color);
        let inward=-Z*side;
        let x=X*side;
        let v=|d:f32,h:f32|vec3(0.,Y0+h,side*(17.13+d));
        m.cube(v(width*0.5,-2.31),vec3(368.,3.8,width),grip);
        for j in -7..=7{
            let center=j as f32*24.;
            let p=|dx:f32,h:f32,z:f32|v(z,h)+X*(center+dx);
            let b=|m:&mut Mesh,z:f32,h:f32,deep:f32,thick:f32,mat|{
                m.cube(p(0.,h,z),vec3(24.05,thick,deep),mat);
            };
            let wave=|offset:f32|(0.44+(center+offset)*0.042).sin();
            let roof=|offset:f32,z:f32|{
                let k=(z+3.)/(width+2.);
                p(offset,13.26+wave(offset)*2.17-3.67*k+5.62*k*k,z)
            };
            let sponsors=[76,91,87,90,88,82,66,86,66,83,89,87,91,89,77];
            let name=sponsors[(j+7)as usize];
            if side>0.{
                b(m,width-4.59,3.37,9.16,7.42,lo);
                for h in [1.15,7.15]{
                    b(m,width-4.6,h,9.39,0.39,ice);
                    b(m,width-9.3,h,0.25,0.11,strip);
                }
                for dz in [-9.,-3.,3.,9.]{
                    m.beam(p(dz,0.,14.65),p(dz,7.2,14.65),0.283,0.263,chrome);
                }
                b(m,7.41,0.1,14.67,0.932,carbon);
                for tier in 0..7{
                    let z=4.21+tier as f32*1.226;
                    let h=1.191+tier as f32*0.624;
                    b(m,z,h-0.57,1.296,1.14,ice);
                    b(m,z,h+0.137,0.726,0.274,if (j+7)%3==1{plate(SUNSET)}else{dark()});
                    b(m,z+0.383,h+0.438,0.132,0.572,grip);
                    for k in -14..=14{
                        if k==0||!rng.chance(0.791){continue}
                        let seat=p(k as f32*0.789+rng.range(-0.031,0.031),h+0.356,z);
                        audience::spectator(m,rng,seat,inward,Some(color));
                    }
                }
                m.end(DETAIL,341.);
                b(m,7.831,0.273,9.846,1.524,carbon);
                // Use a sloping soffit so the first rows and the long-range
                // silhouette stay solid when the crowd LOD falls away.
                let soffit=|dx:f32|[p(dx,1.134,3.57),p(dx,5.174,12.41)];
                let [a,b]=soffit(-12.);let [c,d]=soffit(12.);
                m.quad([a,b,d,c],grip);
            }else{
                b(m,7.27,3.867,9.07,8.4,lo);
                for k in [-10.,-5.,0.,5.,10.]{
                    m.cube(p(k,3.69,2.622),vec3(0.226,7.87,0.33),chrome);
                }
                for h in [1.66,3.58,7.725]{
                    b(m,2.604,h,0.358,0.396,dark());
                    b(m,2.396,h,0.17,0.178,strip);
                }
                for k in [-6.,6.]{
                    let panel=p(k,5.704,2.204);
                    m.cube(panel,vec3(11.63,3.23,0.413),carbon);
                    m.panel(panel+inward*0.219,-x*5.378,Y*1.346,video(if k>0.{name}else{82}));
                }
            }
            // The roof on each bay is a small ruled surface.
            for j in 0..4{
                let a=-12.+j as f32*6.;
                let b=a+6.;
                for k in 0..5{
                    let u=k as f32*0.2*(width+3.)-3.;
                    let v=u+0.2*(width+3.);
                    let a0=roof(a,u);let a1=roof(b,u);
                    let b0=roof(a,v);let b1=roof(b,v);
                    let h=Y*0.588;
                    m.quad([a0+h,a1+h,b1+h,b0+h],ice);
                    m.quad([a0,b0,b1,a1],if k%2==0{ice}else{grip});
                    if k==4{m.quad([b0,b0+h,b1+h,b1],ice);}
                    if k==0{
                        m.quad([a0,a0+h,a1+h,a1],dark());
                        m.beam(a0+inward*0.18,a1+inward*0.18,0.441,0.263,pulse(color,0));
                        m.beam(a0+h+inward*0.18,a1+h+inward*0.18,0.441,0.191,led(0xcaedff,3));
                    }
                    if j==0{
                        m.beam(a0,a1,0.41,0.934,grip);
                        m.beam(a0,b0,1.04,1.08,chrome);
                    }
                    if k==1||k==3{m.beam(b0-Y*0.142,b1-Y*0.142,0.331,0.22,led(0xc6efff,3));}
                }
            }
            for sign in [-1.,1.]{
                let tip=p(sign*11.7,6.,width-2.);
                let joint=roof(sign*11.7,width-7.41)-Y*0.31;
                m.beam(tip-Y*7.2,joint,1.48,1.21,dark());
                m.beam(joint,roof(sign*11.7,-3.),0.667,0.841,chrome);
                m.beam(tip,joint,0.977,0.686,strip);
            }
            b(m,0.641,0.603,1.75,2.903,dark());
            b(m,-0.238,1.837,0.179,0.201,strip);
            b(m,1.691,2.647,0.108,0.141,chrome);
            for sign in [-1.,1.]{
                let screen=p(sign*5.63,1.087,-0.337);
                m.panel(screen,-x*3.156,Y*0.786,video(if sign>0.{name}else{88}));
            }
            m.end(ROAD,1250.);
        }
    }
}
