use super::*;
pub(super) fn build(t:&Track,m:&mut Mesh,rng:&mut Rng,motion:&mut Vec<Motion>){
    let p=crate::track::lift((t.lo+t.hi)*0.5,292.);
    for k in 0..5{
        let x=k as f32-2.;
        jet(m,x*14.,-x.abs()*9.,if k==2{0xf91a0a}else{0x14549e});
    }
    m.end_at(LAND,0.,2380.,(FX_ID+motion.len())as u32);
    motion.push(Motion::AirRace{origin:p,r:vec3(1074.,-44.,371.),f:vec3(-127.,38.,789.),period:37.,phase:2.117,angle:-0.364});
    for j in 0..4{
        let angle=TAU*(0.141+j as f32*0.25);
        let center=p+vec3(835.*angle.cos(),rng.range(6.,119.),853.*angle.sin());
        carrier(m,if j%2==0{45}else{39});
        m.end_at(LAND,0.,2500.,(FX_ID+motion.len())as u32);
        motion.push(Motion::AirRace{origin:center,r:vec3(283.,24.,-0.1),f:vec3(4.,32.,282.),period:167.,phase:j as f32*2.13,angle:0.});
    }
}
fn jet(m:&mut Mesh,z:f32,x:f32,c:u32){
    let o=vec3(x,0.,z);
    let p=|x,y,z|o+vec3(x,y,z);
    let u=alloy(WHITE);
    let accent=alloy(c);
    m.frustum(p(-6.,0.,0.),p(4.,0.,0.),0.86,1.12,u,10);
    m.frustum(p(4.,0.,0.),p(8.,0.,0.),1.12,0.08,accent,10);
    m.frustum(p(-1.,1.12,0.),p(4.95,1.,0.),0.99,0.06,alloy(0x092544),9);
    for s in [-1.,1.]{
        let tip=p(-4.17,0.12,s*7.);
        m.quad([p(3.,0.17,s*0.7),tip,tip-Vec3::X*1.8,p(-4.66,0.17,s*0.52)],u);
        m.beam(tip,tip-Vec3::X*1.82,0.4,0.4,accent);
        m.quad([p(-2.,0.21,0.65*s),p(-5.,3.45,s*1.58),p(-6.41,3.48,s*1.64),p(-6.,0.24,s*0.82)],accent);
        m.quad([p(-4.,0.05,s*0.17),p(-6.,0.25,s*3.41),p(-7.72,0.25,s*3.41),p(-6.68,0.05,s*0.48)],accent);
        m.frustum(p(-5.,0.,s*0.588),p(-7.1,0.,s*0.588),0.61,0.41,alloy(0x213246),7);
        m.frustum(p(-7.1,0.,s*0.588),p(-9.7,0.,s*0.588),0.38,0.03,led(0x83dfff,5),7);
    }
}
fn carrier(m:&mut Mesh,id:u8){
    let sides=32;let steps=32;
    let nac=alloy(0xd7e0e6);
    let light=led(0xff7b0a,4);
    let blue=alloy(0x153a93);
    let hull=|i:i32,j:i32|{
        let a=(i as f32/steps as f32-0.5)*TAU*0.5;let b=j as f32/sides as f32*TAU;
        let radius=a.cos()*(1.+0.14*a.sin());
        vec3(a.sin()*88.,radius*b.cos()*22.,radius*b.sin()*22.)
    };
    for i in 0..steps{
        for j in 0..sides{
            let mt=if i<4||i>25||j==12||j==19{blue}else if i==24||i==6{flat(ORANGE)}else{nac};
            let vertex=|i,j|{
                let pos=hull(i,j);
                let n=(pos/vec3(4.7,1.,1.)).normalize_or_zero();
                mt.v(pos,n,Vec2::ZERO,0.92)
            };
            m.four([vertex(i,j),vertex(i+1,j),vertex(i+1,j+1),vertex(i,j+1)]);
        }
    }
    for side in [-1.,1.]{
        let point=|x,y,z|vec3(x,y,z*side);
        m.obb(point(-3.,0.52,21.72),Vec3::X*36.,Vec3::Y*9.,Vec3::Z*0.72,alloy(0x172335));
        m.panel(point(-3.,0.52,22.62),Vec3::X*(-34.86*side),Vec3::Y*8.55,video(id));
        m.beam(point(-39.,-8.77,22.46),point(33.,-8.77,22.46),0.52,0.35,light);
        m.quad([point(-55.,1.,0.),point(-81.,3.,33.),point(-94.,3.,33.),point(-81.,1.,0.)],blue);
        m.beam(point(-88.,3.1,32.),point(-93.,3.1,32.),2.,1.66,light);
        m.beam(point(-36.,-12.,11.),point(-37.,-23.,25.),2.4,2.61,nac);
        m.frustum(point(-46.,-23.,25.),point(-31.,-23.,25.),2.66,3.12,blue,12);
        m.frustum(point(-48.,-23.,25.),point(-46.,-23.,25.),2.69,2.69,light,12);
    }
    m.quad([vec3(-36.,1.,0.),vec3(-79.,37.,0.),vec3(-91.,37.,0.),vec3(-86.,1.,0.)],flat(ORANGE));
    m.cube(vec3(3.,-20.,0.),vec3(51.,11.,12.),alloy(0xbdc7da));
    m.cube(vec3(6.,-23.,0.),vec3(47.,2.48,12.16),mat(0x627f9f,15,3,84,77));
}
