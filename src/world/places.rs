use super::*;
use crate::track::lift;
use super::land::Ground;
pub(super) fn build(t:&Track,g:&Ground,m:&mut Mesh,rng:&mut Rng)->Vec<Motion>{
    let mut wind=Vec::new();
    paddock(t,m,rng);
    if t.id==0 {viaduct(t,m)}
    let direction=if t.reverse{-1.}else{1.};
    for i in 0..(t.len/32.)as i32{
        let s=i as f32*32.+11.;
        if t.tunnel(s){continue;}
        if t.lamps(s){
            for k in [-1.,1.]{
                let r=t.at(s);let p=r.pos(k*(t.wall+0.87),0.);let y=Vec3::Y;
                let right=r.r*k;let steel=alloy(0x89939d);
                m.frustum(p-y,p+y*8.72,0.097,0.056,steel,8);
                m.beam(p+y*8.34,p+y*9.19-right*1.17,0.091,0.085,steel);
                m.obb(p+y*9.19-right*1.85,r.f*0.184,y*0.116,right*0.85,flat(0x28313c));
                m.obb(p+y*9.054-right*1.85,r.f*0.16,y*0.023,right*0.746,glow(0xffe4b8,12));
            }
            m.end(DETAIL,666.);
        }
    }
    if t.id<2{
        for i in 0..12{
            let s=t.len*(0.21+i as f32*0.049)*direction;
            let r=t.at(s);
            let p=r.pos(direction*rng.range(50.,147.),0.);
            let y=g.height(p.xz());
            if g.distance(p.xz())<36.||y<5.{continue}
            let base=lift(p.xz(),y-3.);
            if t.id==0 && (i==0||i==11){
                lighthouse(m,base);
            }else if i%3!=0{
                let h=rng.range(46.,74.);
                let top=base+Vec3::Y*h;
                m.frustum(base,top,2.24,1.062,flat(0xdfded7),16);
                m.cube(top,vec3(7.,3.,3.),flat(0xd2d0c9));
                m.cube(top+Vec3::Y*1.63,vec3(0.5,0.36,0.5),glow(0xff2f12,8));
                m.end(DETAIL,2700.);
                let axis=top-Vec3::X*4.;
                for k in 0..3{
                    let a=k as f32*TAU/3.;
                    let p=vec3(0.,a.sin(),a.cos());
                    let b=Vec3::X.cross(p);
                    let blade=flat(0xfbfaf6);
                    let origin=axis+p*0.6;
                    m.beam(origin,axis+p*3.9,1.,0.7,blade);
                    m.quad([axis+p*2.-b*0.26,axis+p*7.5-b*1.5,axis+p*(h*0.46)-b*0.15,axis+p*2.+b*0.71],blade);
                    m.quad([axis+p*2.+b*0.71,axis+p*(h*0.46)-b*0.15,axis+p*(h*0.46)+b*0.26,axis+p*5.+b*1.05],blade);
                }
                m.end_at(DETAIL,0.,2650.,(FX_ID+wind.len())as u32);
                wind.push(Motion::Turbine(axis,wind.len()as f32));
            }
        }
    }
    if t.id==0{
        let a=t.at(direction*259.);
        for i in 0..18{
            let p=a.pos(-direction*rng.range(48.,380.),0.).xz()+a.f.xz()*rng.range(-182.,278.);
            if g.height(p)<0.{sailboat(m,lift(p,0.31),rng,i%3==0);}
        }
        let r=t.at(t.len*0.92*direction);let p=r.pos(-direction*42.,0.);
        let anchor=lift(p.xz(),g.height(p.xz()).max(3.));
        m.frustum(anchor-Vec3::Y*18.,anchor,23.,11.,surface(3,0xe5dbd7),19);
        lighthouse(m,anchor);
    }
    if t.id!=3{town(t,g,m,rng);}
    super::landmarks::build(t,g,m,&mut wind);
    wind
}
fn viaduct(t:&Track,m:&mut Mesh){
    let dir=if t.reverse{-1.}else{1.}; let foot=|d:f32,z:f32,h:f32|t.at(dir*d).pos(z*dir,h);
    let white=mat(0xf1f1ef,28,0,0,178);let teal=alloy(0x237983);
    let cable=alloy(0xc8d1d6);
    for center in [204.,445.]{
        for side in [-1.,1.]{
            let low=foot(center,side*(t.wall+4.),-20.);
            let mid=foot(center,side*(t.wall+2.24),13.);
            let hi=foot(center,side*3.66,71.);
            let x=t.at(dir*center).f;let y=Vec3::Y;
            m.beam(low,mid,3.94,5.,white);
            let across=t.at(dir*center).r;
            let deck=foot(center,side*(t.wall+2.86),4.82);
            let safety=alloy(0x474f59);
            for s in [-1.,1.]{
                let face=deck+x*s*2.532;
                m.obb(face,x*0.05,y*0.717,across*1.675,teal);
                m.panel(face+x*s*0.06,across*1.6,y*0.506,sign(20));
                let anchor=mid+x*s*2.81;
                m.obb(anchor-y*0.25,x*0.582,y*0.178,across*2.45,safety);
                for end in [-1.,1.]{
                    let post=anchor+x*s*0.54+across*end*2.42;
                    m.cylinder(post-y*0.25,post+y*0.907,0.06,safety,6);
                    m.cylinder(post+y*0.908,post+y*0.908-x*s*1.36,0.042,safety,5);
                }
                m.obb(anchor+x*s*0.54+y*0.91,x*0.063,y*0.055,across*2.45,safety);
                m.obb(anchor+x*s*0.55-y*0.238,x*0.061,y*0.086,across*2.47,glow(0xa8faff,3));
                for j in 0..5{
                    let mount=mid.lerp(hi,0.49+j as f32*0.105)+x*s*2.113;
                    m.obb(mount,x*0.173,y*1.19,across*0.54,safety);
                }
            }
            for j in 0..6{
                let h=2.1+j as f32*1.71;
                let u=low.lerp(mid,(20.+h)/33.);
                m.obb(u,x*2.516,y*0.027,across*1.993,flat(0x999fa1));
            }
            m.beam(mid-y*0.62,hi,2.72,4.14,white);
            m.beam(mid-y*0.71+x*2.1,hi+x*2.1,0.688,0.082,teal);
            m.beam(mid-y*0.71-x*2.1,hi-x*2.1,0.688,0.082,teal);
            let rail=across*(-side*dir*1.38);
            m.cylinder(mid+rail,hi+rail,0.096,glow(0x75d8ff,3),6);
            m.obb(hi+y*0.14,Vec3::X*1.91,y*0.153,Vec3::Z*1.21,glow(0xff391a,9));
            let plate=foot(center,side*12.,-0.46);
            m.cube(plate,vec3(9.,4.,6.),flat(0x777b7d));
            for k in 0..13{
                for sign in [-1.,1.]{
                    let p=foot(center+sign*(23.+k as f32*7.4),side*(t.wall+0.89),0.12);
                    let q=mid.lerp(hi,0.46+k as f32*0.042);
                    m.cylinder(p,q,0.077+if k%3==0{0.025}else{0.},cable,6);
                    m.cylinder(p,p.lerp(q,0.099),0.151,teal,8);
                    m.cylinder(p.lerp(q,0.071),p.lerp(q,0.091),0.159,glow(0x68e5fc,3),8);
                    m.cylinder(p,p.lerp(q,0.021),0.236,safety,8);
                }
            }
        }
        m.beam(foot(center,-4.,68.),foot(center,4.,68.),2.3,2.9,white);
        m.end(DETAIL,2570.);
    }
}
fn lighthouse(m:&mut Mesh,p:Vec3){
    let y=Vec3::Y;
    for i in 0..5{
        let mat=flat(if i%2==0{0xf4f2e9}else{0xd63620});
        m.frustum(p+y*(i as f32*4.-0.06),p+y*(i as f32*4.+4.),3.51-0.33*i as f32,3.18-0.33*i as f32,mat,19);
    }
    m.cylinder(p+y*19.8,p+y*20.58,3.05,flat(0x31323a),25);
    m.cylinder(p+y*20.5,p+y*23.,1.81,glow(0xffc173,3),16);
    m.frustum(p+y*23.,p+y*24.76,2.88,0.18,flat(0xaa3221),19);
    for i in 0..10{
        let a=i as f32*TAU*0.1;let q=p+vec3(a.cos(),0.,a.sin())*1.87;
        m.cylinder(q+y*20.,q+y*23.,0.083,flat(0x272529),5);
    }
    m.end(DETAIL,2100.);
}
fn sailboat(m:&mut Mesh,p:Vec3,rng:&mut Rng,large:bool){
    let a=rng.range(0.,TAU);
    let s=if large{1.7}else{1.};
    let x=vec3(a.cos(),0.,a.sin())*s;let y=Vec3::Y*s;let z=x.cross(Vec3::Y);
    let white=flat(0xf6f3ec);
    m.obb(p,x*4.,y*0.73,z*1.32,white);
    m.obb(p+y*0.62,x*4.04,y*0.09,z*1.36,flat(0x134473));
    m.cylinder(p,p+y*14.,0.06*s,alloy(0xababab),7);
    m.quad([p-x*4.2+y*1.91,p+y*13.71,p+y*13.61,p+y*2.19],white);
    m.quad([p+x*0.18+y*2.4,p+x*0.18+y*12.7,p+x*0.22+y*12.62,p+x*4.8+y*1.68],white);
    m.end(DETAIL,1500.);
}
fn paddock(t:&Track,m:&mut Mesh,rng:&mut Rng){
    let y=Vec3::Y;let wall=t.wall;
    let silver=alloy(0xb7bcc2);let black=flat(0x131925);let white=flat(0xe8eae9);let concrete=surface(2,0xcad0d5);
    for i in -8..7{
        let r=t.at(i as f32*10.);let x=r.f;let z=r.r;
        let p=r.pos(wall+9.41,0.);
        let box_at=|m:&mut Mesh,d:f32,h:f32,w:f32,hei:f32,mt|m.obb(p+z*d+y*h,x*5.04,y*hei,z*w,mt);
        box_at(m,0.,0.7,6.5,3.36,concrete);
        box_at(m,-6.59,1.94,0.32,1.95,black);
        for k in [-1.,1.]{
            m.obb(p-z*6.94+x*k*2.29+y*1.92,x*2.14,y*1.72,z*0.086,flat(0x4b525e));
            for j in 0..9{
                m.obb(p-z*7.043+x*k*2.29+y*(0.41+0.39*j as f32),x*2.14,y*0.013,z*0.018,alloy(0x868e92));
            }
        }
        box_at(m,0.,4.07,7.94,0.247,white);
        box_at(m,0.,5.807,6.92,1.501,mat(0x344a59,15,0,94,65));
        box_at(m,0.,7.48,7.69,0.265,black);
        box_at(m,-7.74,7.48,0.067,0.154,flat(0xf24921));
        m.panel(p-z*7.992+y*4.19,-x*4.91,y*0.593,sign(1+((i+8)%9)as u8));
        for k in 0..5{
            m.obb(p+x*(k as f32*2.-5.)-z*6.96+y*5.816,x*0.055,y*1.61,z*0.066,silver);
        }
        if i%5==0{
            m.cylinder(p+y*7.36,p+y*12.9,0.049,silver,7);
            m.panel(p+x*1.57+y*12.05,x*1.56,y*0.812,mat(0xffffff,17,1,0,110));
        }
        m.end(DETAIL,1130.);
        let p=r.pos(-wall-4.83,0.);
        for j in 0..9{
            let g=p-z*j as f32*1.12+y*(1.66+j as f32*0.608);
            m.obb(g-y*0.58,x*5.04,y*0.58,z*0.58,concrete);
            for k in 0..14{
                let seat=g+x*((k as f32-6.44)*0.70);
                let color=if (i+9)%3==1{0xe3421a}else{0x192d48};
                m.obb(seat+y*0.24,x*0.254,y*0.128,z*0.23,flat(color));
                if rng.chance(0.75){
                    // Keep the row on its own random stream. Each occupied
                    // seat consumes the same five samples as the original grid.
                    let mut pose=Rng(rng.next()^rng.next().rotate_left(9));
                    let x_jitter=rng.range(-0.025,0.025);
                    let y_jitter=rng.range(-0.031,0.024);
                    let depth=rng.range(-0.041,0.024);
                    audience::spectator(m,&mut pose,seat+x*x_jitter+y*(0.221+y_jitter)+z*depth,z,None);
                }
            }
        }
        m.end(DETAIL,240.);
        m.obb(p-z*5.2-y*1.19,x*5.07,y*2.922,z*6.21,concrete);
        m.obb(p-z*10.54+y*3.,x*5.07,y*4.85,z*0.54,concrete);
        m.obb(p-z*4.49+y*10.26,x*5.08,y*0.126,z*6.716-y*0.71,white);
        m.obb(p+z*2.21+y*9.555,x*5.1,y*0.331,z*0.164,black);
        for k in [-1.,1.]{
            let lower=p-z*10.+x*k*4.81;
            m.cylinder(lower,lower+y*10.97,0.116,silver,8);
            m.beam(lower+y*8.47,lower+y*9.84+z*10.93,0.138,0.162,silver);
        }
        m.end(DETAIL,910.);
    }
}
fn town(t:&Track,g:&Ground,m:&mut Mesh,rng:&mut Rng){
    let metropolitan=t.urban();
    let center=(t.hi+t.lo)*0.5;
    let count=if t.id==5{5250}else if metropolitan{2600}else{970};
    let mut occupied=std::collections::HashSet::new();
    for _ in 0..count{
        let p=vec2(rng.range(t.lo.x-160.,t.hi.x+160.),rng.range(t.lo.y-185.,t.hi.y+210.));
        let size=if metropolitan{32.}else{17.};
        let p=(p/size).floor()*size;
        let distance=g.distance(p);
        if !occupied.insert((p.x as i32,p.y as i32)){continue}
        let h=g.height(p);
        if !metropolitan && (h-g.height(p+Vec2::splat(6.))).abs()>3.5{continue}
        if h<3.||distance<t.wall+size*0.712+6.||distance>233.{continue;}
        if !metropolitan && (noise(p*0.006)<0.57||t.id!=0&&rng.chance(0.72)){continue}
        if p.y.abs()<85. && p.x.abs()<122.{continue}
        if t.id==2&&super::landmarks::reserved(p)||t.id==5&&super::mirai::reserved(p){continue}
        let w=rng.range(0.54,0.92)*size;
        let d=rng.range(0.51,0.87)*size;
        let y=Vec3::Y;let x=Vec3::X;let z=Vec3::Z;
        let floors=if metropolitan{rng.range(2.,9.)+rng.unit().powi(2)*31.*smooth(58.,270.,p.distance(center))}else{rng.range(1.,4.)};
        let high=(floors*if t.id==5{1.62}else{1.}).round()*3.12;
        let roof=lift(p,h+high);
        let color=if metropolitan{rng.pick(&[0x61727e,0xa6b7cd,0x9d9a97,0x45596b,0xc7c6c1,0x8c786b])}else{rng.pick(&[0xeae0c6,0xe8c68b,0xb66a48,0xe6e5e1,0xe1bea6])};
        let mut detail=Rng(p.x.to_bits().wrapping_mul(1411)^p.y.to_bits().rotate_left(13)^63541);
        if !metropolitan{
            super::villas::House{at:lift(p,h),w,d,floors:floors.round() as usize,wall:if t.id==4{detail.pick(&[0x503b35,0x54332d,0x84573b,0x985838,0xaa2e21])}else{color},
                tiles:if t.id==4{0xdceeff}else{rng.pick(&[0xaa4122,0xad5437,0x3f4850,0xa23818])},ridge:t.id==1,distance}
                .build(m,&mut detail);
            continue
        }
        let style=detail.pick(&[1,1,3,3,4,5,5]);
        let mt=mat(color,15,style,10,167);
        m.obb(roof-y*(high*0.5+4.),x*w*0.5,y*(high*0.5+4.),z*d*0.5,mt);
        if metropolitan{
            m.cube(roof,vec3(w+0.24,0.62,d+0.24),flat(0x616871));
            m.cube(roof+y*1.42,vec3(w*0.54,2.75,d*0.66),flat(0x7a7b7e));
            let edging=alloy(detail.pick(&[0x606771,0xcec1ac,0x9fa8ae,0x263336]));
            let trim=detail.pick(&[0x212937,0x516279,0x3a3a45,0x454a4b,0x152233]);
            let trim2=flat(trim);
            if high>29.&&detail.chance(0.36){
                m.cube(roof+y*4.11,vec3(w*0.46,6.7,d*0.47),mt);
                m.cube(roof+y*7.41,vec3(w*0.51,0.75,d*0.52),edging);
            }
            let step=if style==3{3.12}else if style==5{15.6}else{9.36};
            for level in 1..(high/step)as i32{
                let center=roof-y*(step*level as f32+(roof.y%3.12));
                m.cube(center,vec3(w+0.92,if style==3{0.61}else{0.34},d+0.92),trim2);
            }
            let skirt=lift(p,h+2.57);
            m.cube(skirt,vec3(w+1.4,0.91,d+1.4),trim2);
            m.cube(skirt+y*0.55,vec3(w+1.43,0.179,d+1.43),edging);
            let verticals=if style==5{7}else if style==4{3}else{1};
            for axis in [x,z]{
                let front=if axis==x{z}else{x};let half=if axis==x{w*0.5}else{d*0.5};let depth=if axis==x{d*0.5}else{w*0.5};
                for side in [-1.,1.]{
                    for j in 0..=verticals{
                        let shift=half*(j as f32*2./verticals as f32-1.);
                        let loc=roof-y*high*0.5+axis*shift+front*side*depth;
                        m.obb(loc,axis*0.166,y*high*0.5,front*0.379,edging);
                    }
                    if high>22.&&detail.chance(if t.id==5{0.57}else{0.21})&&distance<126.{
                        let center=roof-y*(high-detail.range(8.,high-6.))+front*side*(depth+0.6);
                        m.obb(center,axis*half*0.93,y*half*0.247,front*0.142,trim2);
                        let ad=if t.id==5{detail.pick(&[3,4,6,9,18,29,34,35,34,35])}else{detail.pick(&[0,3,4,5,6,7,8,9,17,18,22])};
                        m.panel(center+front*side*0.158,axis*half*0.91,y*half*0.231,mat(0xffffff,21,ad,31,133));
                    }
                }
            }
            if rng.chance(0.35){
                let top=roof+y*14.;
                m.cylinder(roof,top,0.116,alloy(0x7a8283),6);
                m.cube(top,Vec3::splat(0.51),glow(0xff1500,6));
            }
            if rng.chance(if t.id==5{0.52}else{0.29}){
                let led=glow(rng.pick(&[0x1366ff,0xd12aff,0x02eeff,0xe53664,0xff8816]),5);
                for side in [-1.,1.]{
                    m.obb(roof+x*side*w*0.5-y*high*0.5+z*d*0.5,x*0.208,y*high*0.5,z*0.406,led);
                }
            }
        }
        m.end(DETAIL,1650.);
    }
}
