//! Eight radial boarding piers on a common launch deck. Twin ducted-fan
//! transports move through a pair of banked orbits above the departure hall.
use super::*;
const HUB:Vec3=vec3(2037.,0.,1317.);
const Y:Vec3=Vec3::Y;
const X:Vec3=Vec3::X;
const Z:Vec3=Vec3::Z;
fn at(h:f32)->Vec3{HUB+Y*h}
fn dir(a:f32)->Vec3{vec3(a.cos(),0.,a.sin())}

pub(super) fn build(m:&mut Mesh,motion:&mut Vec<Motion>){
    let pearl=plate(SHELL);
    let copper=plate(0xdf5c24);
    let slate=dark();let glass_a=glass(0x337996,88);
    let glass_b=glass(0x124568,201);
    for &(a,b,r,s,coat) in &[
        (0.,65.,137.,111.,slate),(65.,121.,111.,78.,glass_a),(121.,148.,78.,115.,pearl),
        (148.,153.,115.,136.,copper),(153.,171.,136.,139.,glass_b),
        (171.,175.,144.,138.,pearl),(175.,193.,138.,47.,pearl),(193.,227.,47.,29.,glass_a),
        (227.,278.,29.,17.,slate),(278.,296.,17.,58.,pearl),(296.,312.,58.,64.,glass_b),
        (312.,318.,66.,51.,copper),(318.,327.,51.,13.,pearl),(327.,387.,13.,12.,glass_a),
        (387.,400.,12.,34.,slate),(400.,411.,34.,38.,glass_b),(411.,415.,38.,17.,pearl),
        (415.,474.,17.,6.,pearl),(474.,546.,6.,1.,slate),
    ]{crown::skin(m,at(a),r,s,b-a,72,coat);}
    for &(h,r,w,c) in &[(61.,121.,9.,SKY),(144.,116.,6.,GOLD),(150.,139.,27.,SEA),
        (172.,146.,11.,SEA),(190.,67.,9.,GOLD),(296.,62.,5.,SEA),(313.,67.,9.,SEA),
        (327.,22.,9.,GOLD),(401.,38.,5.,SEA),(411.,39.,5.,GOLD),(472.,9.,6.,SEA)]{
        halo(m,at(h),r,w,1.55,high(c),60);
    }
    halo(m,at(138.),205.,9.,6.,slate,96);
    halo(m,at(142.),206.,2.1,1.04,pulse(SEA,1),96);
    m.cylinder(at(544.),at(549.),1.72,led(ROSE,9),10);
    m.end(ROAD,4300.);
    for j in 0..32{
        let a=TAU*(j as f32+0.5)/32.;
        let radial=dir(a);
        let tangent=radial.cross(Y);
        let point=|r:f32,h:f32|at(h)+radial*r;
        for (b,c,h) in [(point(113.,52.),point(82.,121.),3.75),
            (point(82.,121.),point(139.,151.),3.75),(point(139.,151.),point(144.,174.),2.8),
            (point(144.,174.),point(49.,196.),2.4),(point(49.,196.),point(17.,278.),2.4),
            (point(17.,276.),point(61.,296.),2.3)]{
            m.obb((b+c)*0.5,(c-b)*0.5,tangent*h*0.4,(b-c).cross(tangent).normalize()*h,pearl);
        }
        if j%2==0{
            m.beam(point(106.,78.),point(201.,138.),8.,5.,slate);
            m.beam(point(105.,74.),point(200.,134.),2.,1.6,high(GOLD));
            m.beam(point(154.,110.),point(121.,144.),3.,3.,plate(0x85a2be));
        }
        if j%4==0{
            let u=point(180.,154.);
            m.obb(point(148.,149.),radial*34.,Y*2.,tangent*14.,slate);
            m.obb(point(150.,152.),radial*32.,Y*1.,tangent*1.,led(SHELL,2));
            m.cylinder(u-Y*9.,u,30.,slate,36);
            halo(m,u,30.,30.,1.,plate(0x4d5a6b),36);
            halo(m,u+Y*0.59,27.,0.85,0.14,led(SEA,2),36);
            for i in 0..16{
                let a=TAU*i as f32/16.;
                let p=u+dir(a)*29.55;
                m.cylinder(p,p+Y*2.52,0.4,plate(SUNSET),6);
                m.cylinder(p+Y*2.52,p+Y*3.23,0.5,led(ROSE,7),6);
            }
            if j%8==0{transport(m,u+Y*3.7,radial,0xd8edf3);}
            m.end(ROAD,2270.);
        }
    }
    m.end(ROAD,2520.);
    for k in 0..9{
        let idx=(FX_ID+motion.len())as u32;
        let (alt,r,side,n,period)=if k<5{(241.,113.,1.,5.,15.86)}else{(393.,122.,-1.,4.,13.81)};
        let phase=(k as f32+0.385)*TAU/n;
        let livery=[SHELL,SUNSET,SEA,GOLD,ROSE][k%5];
        transport(m,Vec3::ZERO,X,livery);
        m.end_at(ROAD,0.,2490.,idx);
        motion.push(Motion::AirRace{origin:at(alt),r:X*r+Y*23.,f:Z*(r*side)-Y*14.,
            period,phase,angle:side*0.159});
    }
    // Bank past the outside of the terminal before dropping alongside the
    // vertical raceway. Putting the flight lane in front of the turn lets the
    // driver see incoming traffic before the horizon starts to rotate.
    for i in 0..6{
        let idx=(FX_ID+motion.len())as u32;
        transport(m,Vec3::ZERO,X,[GOLD,SHELL,SKY][i%3]);
        m.end_at(ROAD,0.,2070.,idx);
        motion.push(Motion::AirRace{
            origin:vec3(2281.,314.,1317.),r:vec3(101.,-15.,0.),f:vec3(18.,39.,-199.),
            period:19.3,phase:TAU*i as f32/6.,angle:-0.389,
        });
    }
}

fn transport(m:&mut Mesh,u:Vec3,x:Vec3,color:u32){
    let z=x.cross(Y);
    let paint=alloy(color);let shell=plate(SHELL);
    let dark=mat(0x091427,60,0,148,36);
    let p=|a:f32,b:f32,c:f32|u+x*a+Y*b+z*c;
    let shape=[(-14.,0.29,1.1),(-10.,1.71,0.7),(-6.,2.45,0.12),(5.,2.51,0.1),(8.,2.06,0.),(10.,1.5,-0.52),(11.,0.65,-0.75),(11.48,0.09,-0.81)];
    for s in shape.windows(2){
        let [(a,w,h),(b,r,t)]=[s[0],s[1]];
        m.frustum(p(a,h,0.),p(b,t,0.),w,r,if a>=5.&&a<10.{dark}else{paint},16);
    }
    for d in [-1.,1.]{
        let v=z*d;
        m.obb(p(-1.,0.61,2.4*d),x*5.13,Y*0.76,v*0.1,dark);
        m.obb(p(-1.,-0.45,2.47*d),x*5.47,Y*0.07,v*0.08,led(SEA,5));
        let tail=p(-11.,1.1,d*1.23);
        m.obb(tail,x*1.28,v*3.64,Y*0.25,shell);
        let fin=tail+v*3.19;
        let blade=Y*4.8-x*3.11+v*1.76;
        m.obb(fin+blade*0.5,blade*0.5,v*0.25,x*1.38,paint);
        m.obb(fin+blade,blade*0.06,v*0.27,x*1.39,high(ROSE));
        for (i,a) in [5.68,-6.46].iter().enumerate(){
            let b=p(*a,if i==0{0.}else{1.},d*7.5);
            let root=p(a+1.34,0.,d*0.9);
            m.obb((root+b)*0.5,(b-root)*0.5,x*1.92,Y*0.38,shell);
            halo(m,b,4.24,1.,1.38,paint,24);
            halo(m,b-Y*0.73,4.03,0.61,0.13,led(SKY,7),24);
            halo(m,b+Y*0.72,4.07,0.39,0.16,dark,24);
            m.cylinder(b-Y*0.54,b+Y*0.65,0.83,alloy(STEEL),8);
            for j in 0..9{
                let ang=TAU*j as f32/9.;
                let r=dir(ang);
                m.obb(b+r*2.1,r*1.64,r.cross(Y)*0.287+Y*0.12,Y*0.051,dark);
            }
            let tip=b+v*4.27;
            m.obb(tip,v*0.16,x*0.48,Y*0.23,led(if d>0.{SKY}else{ROSE},8));
        }
        m.beam(p(2.,-2.,d),p(1.,-3.12,2.*d),0.477,0.449,dark);
        m.obb(p(0.,-3.1,2.*d),x*3.88,Y*0.22,v*0.46,dark);
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn transport_approach_clearance(){
        let t=Track::new(crate::track::MERIDIAN,false);
        let mut office=vec![];
        build(&mut Mesh::default(),&mut office);
        let edges:Vec<_>=(0..t.points.len()).filter_map(|i|{
            let s=t.step*i as f32;
            let a=t.frame(s);
            (a.p.distance(at(250.))<540.).then_some(a)
        }).collect();
        let mut margin=f32::MAX;
        for plane in office{
            let Motion::AirRace{period,..}=plane else{continue};
            for i in 0..480{
                let p=plane.transform(i as f32*period/480.).transform_point3(Vec3::ZERO);
                for edge in &edges{
                    let delta=p-edge.p;
                    if delta.length_squared()>66.*66.{continue}
                    let shoulder=edge.pos(delta.dot(edge.r).clamp(-t.wall,t.wall),0.);
                    margin=margin.min(shoulder.distance(p));
                }
            }
        }
        println!("Flight center to nearest road {margin:0.2} m");
        // 15 m bounding sphere plus clearance for a moving vehicle and camera.
        assert!(margin>22.);
    }
}
