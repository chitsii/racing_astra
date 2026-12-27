use super::*;
pub const ROUTES:[(f32,f32);5]=[(-206.,81.),(257.,115.),(520.,116.),(1238.,104.),(1785.,88.)];
pub(super) fn build(_t:&Track,m:&mut Mesh,rng:&mut Rng,motion:&mut Vec<Motion>){
    let x=Vec3::X;
    let y=Vec3::Y;
    let z=Vec3::Z;
    for (a,h) in ROUTES{
        for dir in [-1.,1.]{
            let base=vec3(a+dir*9.,h,463.);
            let len=1580.;
            let v=z*dir;
            let side=v.cross(y);
            let glow=if dir<0.{ION}else{BERRY};
            m.cube(base-y*1.48,vec3(16.16,1.42,len*2.),alloy(GRAPHITE));
            for dx in [-6.1,-3.4,3.4,6.1]{
                m.cube(base+x*dx-y*0.636,vec3(0.46,0.364,len*2.),led(glow,4));
            }
            for j in -15..16{
                let p=base+v*(j as f32*98.);
                m.frustum(p-y*(h+1.),p-y*1.82,2.71,1.42,alloy(0x0e1537),8);
            }
            m.end(LAND,3160.);
            for j in 0..5{
                let phase=(j as f32+rng.range(0.04,0.68))*0.2;
                let nose=base+v*((phase*2.-1.)*len);
                let outside=alloy(0x8eacc5);
                let black=alloy(INDIGO);
                let other=if j%2==0{ION}else{ORANGE};
                for k in 0..4{
                    let p=nose-v*(k as f32*22.);
                    m.obb(p+y*1.61,side*2.361,y*1.88,v*10.8,black);
                    m.obb(p+y*3.48,side*2.178,y*0.248,v*10.72,outside);
                    m.obb(p+y*3.83,side*0.8,y*0.173,v*10.74,led(other,3));
                    for side in [-side,side]{
                        let u=p+side*2.39;
                        m.obb(u+y*0.44,side*0.1,y*0.421,v*10.78,outside);
                        m.obb(u+y*1.13,side*0.13,y*0.14,v*10.81,led(other,4));
                        for j in -4..=4{
                            m.obb(u+y*2.31+v*(j as f32*2.3),side*0.112,y*0.578,v*0.911,led(0xabcdee,1));
                        }
                    }
                }
                m.frustum(nose+v*10.7+y*1.61,nose+v*17.+y*0.6,2.42,0.805,outside,12);
                for sign in [-1.,1.]{
                    let f=nose+side*sign*1.79+y*0.69;
                    m.beam(f+v*10.5,f+v*15.6,0.46,0.49,led(WHITE,7));
                    m.beam(f-v*76.8,f-v*87.,0.51,0.484,led(glow,7));
                }
                m.end_at(LAND,0.,1980.,(FX_ID+motion.len())as u32);
                motion.push(Motion::Express{a:base-v*len,b:base+v*len,phase,speed:rng.range(106.,184.)});
            }
        }
    }
}
