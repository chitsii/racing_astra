//! A slow convoy crosses the start straight. Its escort arcs past on a
//! shorter period, giving a different encounter on each lap.
use super::*;

pub(super) fn build(m:&mut Mesh,motion:&mut Vec<Motion>){
    // The traffic lives in a few fixed-altitude flight levels. The rail at
    // the end of the second straight climbs up to the lower habitat ring.
    for (id,(origin,r,f,period,phase,angle)) in [
        (vec3(81.,482.,0.),vec3(428.,-64.,0.),vec3(-35.,0.,447.),79.,-0.874,-0.053),
        (vec3(1664.,748.,632.),vec3(607.,0.,-148.),vec3(153.,76.,902.),152.,1.4,-0.11),
        (vec3(-433.,-72.,729.),vec3(817.,-44.,277.),vec3(91.,16.,-976.),178.,-0.4,0.081),
        (vec3(-1260.,834.,-402.),vec3(-681.,-84.,34.),vec3(93.,113.,946.),106.,0.46,0.041)
    ].into_iter().enumerate(){
        freighter(m,id%2==1);
        if id!=0{
            for side in [-1.,1.]{
                shuttle(m,vec3(87.,37.,84.*side));
                shuttle(m,vec3(41.,46.,99.*side));
            }
        }
        m.end_at(LAND,0.,4650.,(FX_ID+motion.len())as u32);
        motion.push(Motion::AirRace{origin,r,f,period,phase,angle});
    }
    for (i,(origin,r,f,period,phase,angle)) in [
        (vec3(148.,400.,154.),vec3(0.,-7.,-154.),vec3(344.,4.,0.),17.1,1.219,-0.31),
        (vec3(1820.,614.,530.),vec3(-227.,59.,0.),vec3(62.,-13.,753.),27.5,2.08,-0.43),
        (vec3(982.,105.,841.),vec3(0.,41.,375.),vec3(-731.,-23.,0.),32.5,1.7,-0.16),
        (vec3(-583.,98.,618.),vec3(436.,-21.,-48.),vec3(-84.,7.,317.),21.34,1.59,-0.62),
        (vec3(378.,786.,1154.),vec3(64.,121.,521.),vec3(-743.,-71.,-34.),31.25,2.48,0.34)
    ].into_iter().enumerate(){
        for id in -2i32..=2{
            let z=id as f32;
            if i==0&&id.abs()>1{continue}
            shuttle(m,vec3(-z.abs()*16.,z*2.2,z*19.));
        }
        m.end_at(LAND,0.,2950.,(FX_ID+motion.len())as u32);
        motion.push(Motion::AirRace{origin,r,f,period,phase,angle});
    }
}

fn shuttle(m:&mut Mesh,o:Vec3){
    let p=|x,y,z|o+vec3(x,y,z);
    let light=led(0x8cfaff,7);
    let dark=alloy(NAVY);
    let skin=alloy(FOIL);
    m.frustum(p(-6.,0.,0.),p(2.,0.37,0.),1.43,0.91,skin,8);
    m.frustum(p(2.,0.37,0.),p(9.,-0.5,0.),0.91,0.141,skin,8);
    m.frustum(p(-4.,1.23,0.),p(3.,0.79,0.),0.93,0.67,dark,10);
    for side in [-1.,1.]{
        let a=p(6.,-0.31,0.);
        let b=p(-5.,0.41,7.4*side);
        let c=p(-7.,0.41,6.97*side);
        m.quad([a,b,c,p(-4.,-0.21,0.)],skin);
        m.beam(a,b,0.18,0.47,alloy(LAUNCH));
        m.beam(b,c,0.26,0.36,light);
        m.beam(p(-3.,0.,2.41*side),p(-7.,4.29,4.57*side),0.32,1.91,alloy(LAUNCH));
        m.frustum(p(-6.,0.42,2.81*side),p(2.,0.,2.81*side),1.03,0.31,dark,10);
        m.cylinder(p(-6.29,0.42,2.81*side),p(-5.71,0.42,2.81*side),0.85,light,10);
        m.frustum(p(-16.,0.42,2.81*side),p(-6.,0.42,2.81*side),0.02,0.561,led(0x398dff,5),10);
    }
}

fn freighter(m:&mut Mesh,red:bool){
    let plate=design(0);
    let machinery=design(1);
    let accent=if red{design(2)}else{alloy(0x165645)};
    let skin=alloy(FOIL);
    let shadow=alloy(BLACK);
    let steel=alloy(INOX);
    let lit=led(AQUA,4);let deck=led(0xffe4c4,3);
    // Paired pressure vessels over a truss, bridge above the illuminated
    // service decks, separated thruster pods for a readable silhouette.
    m.cube(vec3(0.,0.,0.),vec3(175.,15.,23.),machinery);
    m.frustum(vec3(78.,0.,0.),vec3(128.,-4.,0.),12.,2.,plate,10);
    for side in [-1.,1.]{
        let p=|x,y,z:f32|vec3(x,y,z*side);
        for (a,b,r,h,cover) in [
            (-94.,-82.,17.,14.,machinery),(-82.,-54.,14.,19.,plate),
            (-54.,-41.,19.,18.,accent),(-41.,-7.,18.,14.,plate),(-7.,14.,14.,14.,machinery),
            (14.,57.,14.,13.,plate),(57.,68.,13.,12.,accent),(68.,77.,12.,12.,plate),
            (77.,101.,12.,7.,machinery),(101.,113.,7.,2.,skin)
        ]{
            m.frustum(p(a,0.,13.),p(b,0.,13.),r,h,cover,12);
        }
        for x in [-86.,-72.,-56.,-41.,-4.,10.,29.,38.,47.,59.,72.]{
            for (d,r,c) in [(0.,14.71,steel),(1.,14.87,lit)]{
                let r=if x< -10.{r*1.31}else{r};
                m.cylinder(p(x+d,0.,13.),p(x+d+0.83,0.,13.),r,c,12);
            }
        }
        for j in 0..12{
            let x=-82.+j as f32*13.;
            let y=if j<6{32.}else{28.};
            m.cube(p(x,0.,y),vec3(12.,8.11,5.),shadow);
            m.cube(p(x,-0.12,y+2.6),vec3(11.,0.775,0.41),deck);
            m.cube(p(x,3.81,y+0.41),vec3(12.,1.98,4.74),if j%4==0{accent}else{plate});
            for k in 0..5{m.cube(p(x-4.+2.*k as f32,-2.,y+2.53),vec3(0.76,0.61,0.2),lit);}
        }
        m.beam(p(73.,-8.,21.),p(126.,-13.,14.),6.4,4.1,machinery);
        m.beam(p(85.,-6.,20.),p(133.,-11.,14.),1.3,0.57,lit);
        m.beam(p(-5.,3.,22.),p(-67.,-4.,55.),16.,9.,plate);
        m.beam(p(-22.,-5.,22.),p(-82.,-3.,55.),17.,5.,accent);
        m.beam(p(-41.,2.,19.),p(-76.,36.,39.),5.71,13.,accent);
        m.beam(p(-46.,2.,19.),p(-80.,36.,39.),2.,4.,skin);
        m.cube(p(-78.,36.,39.),vec3(6.,1.41,3.),lit);
        for (x,y,z,r) in [(-89.,-0.3,13.,13.),(-89.,-3.,52.,8.),(-77.,-3.,67.,5.)]{
            m.frustum(p(x,y,z),p(x+40.,y,z),r*1.1,r*0.49,plate,18);
            for j in 0..5{
                let k=j as f32;
                m.cylinder(p(x+3.*k,y,z),p(x+2.+3.*k,y,z),r*(1.175-0.037*k),steel,18);
            }
            m.frustum(p(x-13.,y,z),p(x,y,z),r*1.13,r*0.819,shadow,18);
            m.cylinder(p(x-14.,y,z),p(x-12.,y,z),r*1.01,lit,18);
            m.frustum(p(x-19.,y,z),p(x-14.,y,z),r*0.28,r*0.84,led(0x7baeff,7),18);
        }
    }
    m.cube(vec3(39.,14.,0.),vec3(22.,10.,29.),machinery);
    m.frustum(vec3(47.,15.,0.),vec3(35.,24.,0.),8.,12.,plate,10);
    for (y,w,h,c) in [(22.,39.,3.,accent),(25.,36.,2.,shadow),(26.4,37.,1.,deck),(28.,41.,2.,plate)]{
        m.cube(vec3(35.,y,0.),vec3(20.,h,w),c);
    }
    for j in -3..=3{
        let z=j as f32*2.7;
        let a=vec3(34.,27.,z);let b=vec3(31.,47.-z.abs()*1.6,z);
        m.cylinder(a,b,0.32,steel,6);
        m.cylinder(b,b+Vec3::Y*1.25,0.34,lit,6);
    }
}
