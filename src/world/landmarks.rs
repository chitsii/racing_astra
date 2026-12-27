use super::*;
use super::land::Ground;

pub(super) fn reserved(p:Vec2)->bool{
    (p.y>808. && (114. ..750.).contains(&p.x))||
    (p.y<0. && p.y> -174. && p.x>322. && p.x<891.)
}
pub(super) fn build(t:&Track,g:&Ground,m:&mut Mesh,pivots:&mut Vec<Motion>){
    if t.id==1{mountain(t,g,m);}
    if t.id==2{
        wheel(m,pivots);
        docks(m);
    }
}
fn wheel(m:&mut Mesh,pivots:&mut Vec<Motion>){
    let hub=vec3(811.,65.,-76.);
    let (x,y,z)=(Vec3::X,Vec3::Y,Vec3::Z);
    let metal=alloy(0xc2cada);
    let lacquer=flat(0xf1f2f3);
    let pale=glow(0x5ad2ff,3);
    let orange=glow(0xff5734,5);
    let base=hub-y*53.;
    m.cube(base-y*13.,vec3(42.,27.,109.),surface(3,0xbfc1cb));
    m.cube(base+y*1.11,vec3(31.,2.,77.),flat(0x4c5066));
    for s in [-1.,1.]{
        for f in [-1.,1.]{
            let foot=base+z*22.*f+x*s*16.;
            let top=hub+x*6.*s;
            m.frustum(foot,top,1.43,0.97,lacquer,14);
            m.cylinder(foot+x*1.23*s,top+x*1.04*s,0.136,pale,6);
            m.cylinder(foot,foot+y*4.4,1.94,metal,10);
            m.beam(foot+z*9.*f,foot.lerp(top,0.32),1.2,1.2,metal);
        }
        m.cylinder(hub+x*s*7.,hub+x*s*7.54,3.84,orange,32);
        m.cylinder(hub+x*s*7.,hub+x*s*7.65,3.15,flat(0x152435),32);
        // Both signs face outward.
        m.panel(hub+x*s*7.72,-z*2.95*s,y*0.94,sign(0));
    }
    m.cylinder(hub-7.*x,hub+7.*x,4.1,lacquer,32);
    m.end(DETAIL,2150.);
    let point=|i:i32|{let a=i as f32*TAU/96.;y*a.cos()+z*a.sin()};
    let palette=[0xff451c,0xff9e26,0xffd93a,0x4af9db,0x40b5ff,0x5a67ff,0xc737ff,0xff396d];
    for i in 0..96{
        let (a,b)=(point(i),point(i+1));
        let lit=glow(palette[(i/12)as usize],4);
        for s in [-1.,1.]{
            let h=hub+x*2.87*s;
            m.cylinder(h+a*46.,h+b*46.,0.26,metal,6);
            m.cylinder(h+a*42.3,h+b*42.3,0.168,metal,6);
            m.beam(h+a*42.3,h+if i%2==0{b*46.}else{point(i-1)*46.},0.14,0.14,lacquer);
            let outer=h+x*0.31*s;
            m.cylinder(outer+a*46.,outer+b*46.,0.182,lit,5);
            m.cylinder(outer+a*42.3,outer+b*42.3,0.114,pale,5);
            if i%3==0{
                let start=hub+x*5.*s;
                for offset in [-6,6]{
                    m.cylinder(start, h+point(i+offset)*42.3,0.068,metal,4);
                }
                m.beam(start+a*3.,h+a*42.4,0.218,0.23,lacquer);
                m.cylinder(start+a*4.5+x*0.131*s,outer+a*42.3,0.107,lit,5);
            }
        }
        m.beam(hub+a*42.3-x*2.87,hub+b*42.3+x*2.87,0.144,0.144,metal);
        if i%3==0{
            let at=hub+a*46.;
            m.cylinder(at-x*3.05,at+x*3.05,0.195,metal,7);
        }
    }
    m.end_at(DETAIL,0.,2180.,FX_ID as u32);
    pivots.push(Motion::Wheel(hub));
    for i in 0..32{
        let pivot=hub+point(i*3)*46.;
        let car=pivot-y*2.19;
        let color=palette[(i/4)as usize];
        for s in [-1.,1.]{
            m.beam(pivot+x*s*1.46,car+x*s*1.46,0.165,0.21,metal);
        }
        m.cube(car,vec3(3.3,2.25,2.33),alloy(0x161f34));
        m.cube(car+y*0.962,vec3(3.45,0.28,2.47),flat(color));
        m.cube(car-y*0.681,vec3(3.45,0.797,2.47),flat(color));
        m.cube(car-y*1.07,vec3(3.47,0.137,2.49),glow(color,5));
        m.cube(car+y*0.34,vec3(3.33,1.03,2.34),glow(0xffd496,1));
        for s in [-1.,1.]{
            for f in [-1.,0.,1.]{
                m.cube(car+x*s*1.69+z*f*1.16,vec3(0.17,1.88,0.081),metal);
            }
        }
        m.end_at(DETAIL,0.,1500.,(FX_ID+pivots.len())as u32);
        pivots.push(Motion::Cabin(hub,pivot));
    }
}
fn docks(m:&mut Mesh){
    let mut rng=Rng(9123);
    m.cube(vec3(417.,-1.,878.),vec3(549.,24.,131.),surface(3,0x969590));
    for i in 0..40{
        let x=160.+13.1*i as f32;
        for k in 0..3{
            let z=821.5+k as f32*10.;
            if rng.chance(0.45){continue}
            for j in 0..rng.pick(&[1,1,2,2,3,4]){
                container(m,vec3(x,12.3+2.66*j as f32,z),&mut rng);
            }
        }
        m.end(DETAIL,1170.);
    }
    for x in [186.,326.,449.,594.,663.]{crane(m,vec3(x,11.,890.),&mut rng)}
    freighter(m,&mut rng);
}
fn container(m:&mut Mesh,p:Vec3,rng:&mut Rng){
    let paint=rng.pick(&[0x1c5e85,0xd05336,0x1e4546,0xa7b3b1,0x84a06e,0x951d13,0xe58d31,0x1c6880]);
    m.cube(p,vec3(12.16,2.58,2.45),mat(paint,29,0,37,156));
    let outer=flat(paint);
    for s in [-1.,1.]{
        m.cube(p+Vec3::Y*1.245*s,vec3(12.18,0.105,2.48),outer);
        m.cube(p+Vec3::X*6.047*s,vec3(0.145,2.61,2.49),outer);
    }
    if rng.chance(0.26){
        m.panel(p+vec3(-1.47,0.28,-1.247),Vec3::X*2.1,Vec3::Y*0.575,sign(rng.pick(&[0,3,5,8,18])));
    }
}

fn crane(m:&mut Mesh,p:Vec3,rng:&mut Rng){
    let (x,y,z)=(Vec3::X,Vec3::Y,Vec3::Z);
    let red=mat(0xdd4020,0,0,75,130);
    let light=flat(0xecf2ee);
    let steel=alloy(0x646a75);
    let lamp=glow(0xff4923,9);
    let deck=p+y*47.;
    let top=deck+y*38.+z*18.;
    let car=deck+z*rng.range(-25.,81.);
    for side in [-1.,1.]{
        let u=x*side;
        let peak=top+u*3.;
        let girder=deck+u*4.;
        for f in [-1.,1.]{
            let leg=p+u*10.+z*18.*f;
            let high=girder+z*18.*f;
            m.cube(leg+y*1.7,vec3(4.,3.4,10.),steel);
            m.beam(leg,high,2.76,2.76,red);
            m.beam(leg+y*3.,leg-u*3.+y*19.-z*f*36.,1.13,1.13,red);
            m.beam(leg.lerp(high,0.39),leg.lerp(high,0.39)-z*f*36.,1.75,1.98,red);
            m.beam(high,peak,1.29,1.36,light);
            m.beam(high,high-u*8.,1.64,1.71,red);
            m.cylinder(peak,girder+z*(if f>0.{91.}else{-46.})+y*3.,0.105,steel,6);
            m.cylinder(peak,girder+z*(if f>0.{54.}else{-34.})+y*3.,0.125,steel,6);
        }
        m.beam(girder-z*46.,girder+z*92.,2.2,1.47,red);
        m.beam(girder-z*46.+y*3.,girder+z*92.+y*3.,1.11,0.78,light);
        for k in 0..30{
            let a=girder+z*(k as f32*4.6-46.);
            m.beam(a,a+y*3.+z*4.6,0.38,0.46,red);
        }
        m.cube(peak,Vec3::splat(0.78),lamp);
        for f in [-1.,1.]{
            let winch=car+u*4.+z*f*1.11;
            m.cylinder(winch,winch-y*19.,0.081,steel,5);
        }
    }
    m.beam(top-x*4.,top+x*4.,1.87,2.8,red);
    m.cube(deck-z*24.+y*4.,vec3(11.,7.,13.),light);
    m.cube(deck-z*29.+y*5.,vec3(11.4,3.,3.87),steel);
    m.cube(car,vec3(10.,3.65,4.),red);
    m.cube(car-y*18.91,vec3(11.,0.71,2.71),steel);
    container(m,car-y*20.59,rng);
    for s in [-1.,1.]{
        m.cube(deck+z*(if s<0.{-46.}else{92.}),vec3(10.,1.6,2.),light);
        m.cube(deck+z*(if s<0.{-46.}else{92.})+y*2.73,Vec3::splat(0.96),lamp);
        m.cube(deck+z*s*21.-y*1.96,vec3(3.91,0.44,1.47),glow(0xffedcd,6));
    }
    m.end(DETAIL,2150.);
}

fn freighter(m:&mut Mesh,rng:&mut Rng){
    let c=vec3(469.,0.,975.);
    let (x,y,z)=(Vec3::X,Vec3::Y,Vec3::Z);
    let white=flat(0xe2ddd4);
    let shell=flat(0x2a384b);
    let segments=[(-141.,0.1),(-121.,15.),(-102.,21.),(109.,21.),(130.,14.)];
    for section in segments.windows(2){
        let [(a,w),(b,v)]=[section[0],section[1]];
        for s in [-1.,1.]{
            let p=c+x*a+z*w*s;
            let q=c+x*b+z*v*s;
            m.quad([p-y*5.,q-y*5.,q+y*15.,p+y*15.],shell);
            m.panel((p+q)*0.5+y*2.,(p-q)*0.5+z*s*0.07,y*3.,flat(0x932b28));
        }
        m.quad([c+x*a-z*w+y*15.,c+x*a+z*w+y*15.,c+x*b+z*v+y*15.,c+x*b-z*v+y*15.],flat(0x545255));
    }
    m.cube(c+x*129.94+y*5.,vec3(0.31,20.,28.),shell);
    let bridge=c+x*89.+y*15.;
    m.cube(bridge+y*10.,vec3(19.,21.,27.),white);
    m.cube(bridge+y*19.,vec3(21.,2.,38.),shell);
    m.cube(bridge+y*20.44,vec3(22.,1.,38.),white);
    m.cylinder(bridge,bridge+y*32.,0.45,white,8);
    m.cube(bridge+y*32.,vec3(0.7,0.9,7.),white);
    m.cube(bridge+y*32.55,Vec3::splat(0.8),glow(0xea2717,7));
    m.cube(bridge+x*17.+y*13.,vec3(9.,26.,8.),flat(0xad3214));
    m.cube(bridge+x*17.+y*26.,vec3(9.,6.,8.),shell);
    m.end(DETAIL,1950.);
    for j in 0..14{
        for k in 0..rng.pick(&[3,5,5,6,7]){
            for row in 0..2{
                container(m,c+vec3(-93.+j as f32*12.36,16.3+k as f32*2.66,-17.+row as f32*26.),rng);
            }
        }
        m.end(DETAIL,1420.);
    }
}

fn mountain(t:&Track,g:&Ground,m:&mut Mesh){
    let dir=if t.reverse{-1.}else{1.};
    let y=Vec3::Y;
    for (station,h) in [(344.,1.08),(1322.,0.97),(2251.,0.98),(3615.,1.08)]{
        let r=t.at(station*dir);
        let across=y.cross(r.f).normalize();
        let forward=across.cross(y);
        torii(m,r.p,across,forward,t.wall+1.86,h);
        for i in -5..=5{
            if i==0{continue}
            let road=t.at((station+i as f32*10.23)*dir);
            for side in [-1.,1.]{
                let p=road.pos((t.wall+1.86)*side,0.);
                let foot=g.height(p.xz()).max(p.y-0.65).min(p.y+1.);
                let q=vec3(p.x,foot,p.z);
                if t.bridge(station*dir){m.obb(q-y*0.79,road.f*0.81,y*0.548,road.r*1.69,flat(0x5e5e64));}
                lantern(m,q,road.f,road.r);
            }
            m.end(DETAIL,388.);
        }
    }
    wires(t,m,dir);
}

fn torii(m:&mut Mesh,p:Vec3,x:Vec3,z:Vec3,w:f32,scale:f32){
    let y=Vec3::Y*scale;
    let red=mat(0xb02712,0,0,24,142);
    let edge=flat(0xda401e);
    let dark=alloy(0x2c2527);
    let brass=mat(0xe4ae52,0,0,125,99);
    let base=mat(0xbebeb3,28,0,0,179);
    for s in [-1.,1.]{
        let foot=p+x*s*w;
        let top=p+x*s*(w-0.78)+y*12.43;
        m.obb(foot-y*1.12,x*1.3,y*1.64,z*1.31,base);
        m.obb(foot+y*0.55,x*1.44,y*0.158,z*1.44,base);
        m.frustum(foot,top,0.821,0.647,red,18);
        m.frustum(foot,foot.lerp(top,0.224),0.87,0.823,dark,18);
        m.cylinder(foot.lerp(top,0.214),foot.lerp(top,0.226),0.84,brass,18);
        m.cylinder(top-y*0.58,top,0.91,dark,18);
        m.obb(top-y*0.174,x*1.063,y*0.241,z*1.11,red);
        m.obb(foot+y*9.081-x*s*1.64,x*0.212,y*0.762,z*0.417,dark);
        m.obb(foot+y*9.081+x*s*0.521,x*0.15,y*0.622,z*0.417,edge);
        let mut prev=p+y*12.42;
        for i in 1..=9{
            let f=i as f32/9.;
            let cur=p+x*s*((w+3.74)*f)+y*(12.42+f.powi(4)*1.098);
            let width=(cur-prev)*0.514;
            let center=(prev+cur)*0.5;
            m.obb(center,width,y*0.435,z*0.626,red);
            m.obb(center+y*0.343,width,y*0.166,z*0.71,edge);
            m.obb(center+y*0.768,width,y*0.349,z*0.873,dark);
            m.obb(center+y*1.116,width,y*0.052,z*0.882,brass);
            prev=cur;
        }
    }
    m.obb(p+y*9.081,x*(w+1.944),y*0.433,z*0.342,red);
    m.obb(p+y*10.53,x*0.976,y*1.52,z*0.375,red);
    for s in [-1.,1.]{
        let c=p+y*10.66+z*s*0.456;
        m.obb(c,x*0.911,y*1.27,z*0.109,brass);
        m.obb(c+z*s*0.101,x*0.811,y*1.182,z*0.098,dark);
        for k in 0..3{
            let angle=k as f32*TAU/3.;
            let at=c+(x*angle.cos()+y*angle.sin())*0.382;
            m.cylinder(at,at+z*s*0.225,0.289,brass,8);
        }
    }
    m.end(DETAIL,848.);
}

fn lantern(m:&mut Mesh,p:Vec3,x:Vec3,z:Vec3){
    let stone=mat(0xb9b8ad,28,0,0,205);
    let dark=alloy(0x433c39);
    let y=Vec3::Y;
    m.obb(p-y*0.42,x*0.505,y*0.752,z*0.505,stone);
    m.obb(p+y*0.41,x*0.371,y*0.097,z*0.371,stone);
    m.frustum(p,p+y*1.64,0.268,0.161,stone,8);
    m.frustum(p+y*1.52,p+y*1.813,0.2,0.507,stone,8);
    m.obb(p+y*1.84,x*0.487,y*0.085,z*0.487,stone);
    m.obb(p+y*2.206,x*0.31,y*0.302,z*0.31,glow(0xffab51,4));
    for a in [-1.,1.]{for b in [-1.,1.]{
        m.obb(p+y*2.206+x*a*0.31+z*b*0.31,x*0.046,y*0.34,z*0.046,dark);
    }}
    m.frustum(p+y*2.46,p+y*2.761,0.697,0.18,dark,8);
    m.frustum(p+y*2.76,p+y*3.065,0.139,0.02,stone,7);
}

fn wires(t:&Track,m:&mut Mesh,dir:f32){
    let (pole,steel,line)=(flat(0x89868a),alloy(0x535354),flat(0x252634));
    let y=Vec3::Y;
    for (start,end,side) in [(466.,1084.,1.),(1476.,1830.,-1.),(3030.,3484.,-1.),(3810.,4742.,1.)]{
        let mut prev:Option<[Vec3;4]>=None;
        for j in 0..=((end-start)/30.0f32)as i32{
            let s=start+j as f32*30.;
            let r=t.at(s*dir);
            let x=r.r*dir*side;
            let p=r.p+x*(t.wall+2.05);
            let top=p+y*10.37;
            m.frustum(p-y*3.2,top,0.218,0.103,pole,9);
            m.beam(top-x*1.43,top+x*1.43,0.144,0.135,steel);
            m.beam(top-y*1.31,top-y*1.31-x*1.149,0.126,0.13,steel);
            if j%5==3{
                let base=top-y*2.631+x*0.496;
                m.cylinder(base,base+y*1.14,0.431,steel,9);
                m.cylinder(base+y*0.93,base+y*1.14,0.48,pole,10);
                m.beam(base,base-x*0.52,0.142,0.23,steel);
            }
            let anchors=[top+x*1.32,top+x*0.5,top-x*1.29,top-y*1.31-x*1.01];
            for k in 0..4{
                let point=anchors[k]+y*0.271;
                m.cylinder(anchors[k],point,0.098,flat(0xbfcdda),5);
                if let Some(other)=prev{
                    let cross=|i:i32|{
                        let f=i as f32/10.;
                        point.lerp(other[k]+y*0.271,f)-y*(f*(1.-f)*(4.6+k as f32*0.25))
                    };
                    for i in 0..10{m.beam(cross(i),cross(i+1),0.036,0.037,line);}
                }
            }
            m.end(DETAIL,296.);
            prev=Some(anchors);
        }
    }
}
