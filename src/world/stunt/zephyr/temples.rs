use super::*;

fn column(m:&mut Mesh,o:Vec3,h:f32,width:f32,detail:bool){
    let stone=flat(IVORY);let gold=alloy(BRASS);let pale=alloy(0xffdb8b);
    let axis=Vec3::Y;
    let p=|q:f32|o+axis*h*q;
    let radius=h*width;
    for (a,x,b,y,mat) in [
        (0.,1.47,0.061,1.47,stone),(0.061,1.47,0.12,1.,gold),
        (0.12,1.,0.85,0.864,stone),(0.85,0.93,0.876,0.93,gold),(0.876,0.918,0.93,1.39,stone),
        (0.93,1.39,0.975,1.39,pale),(0.975,1.42,1.,1.42,stone)
    ]{
        m.frustum(p(a),p(b),radius*x,radius*y,mat,if detail{14}else{8});
    }
    if detail{
        for i in 0..13{
            let v=Vec2::from_angle(i as f32*TAU/13.)*radius;
            let r=vec3(v.x,0.,v.y);
            m.frustum(p(0.126)+r*0.974,p(0.839)+r*0.841,radius*0.082,radius*0.066,flat(0xe0bc8f),4);
        }
    }
}

// A gilt orrery spins around each prominent landmark.
fn dial(m:&mut Mesh,p:Vec3,r:f32,axis:Vec3,motion:&mut Vec<Motion>,speed:f32){
    let up=Vec3::Y;
    let x=axis.cross(up).normalize();
    let y=x.cross(axis);
    let gold=alloy(0xe7ae52);let blue=alloy(MARINE);
    for (inner,outer,depth,material,back) in [(0.93,1.,0.047,gold,blue),(0.857,0.87,0.031,led(0xfacc74,3),blue),(0.621,0.643,0.054,alloy(0xffdf89),gold)]{
        make_arc(m,p,axis,x,y,r*inner,r*outer,r*depth,0.,TAU,64,material,back);
    }
    for i in 0..24{
        let a=i as f32*TAU/24.;
        let v=x*a.cos()+y*a.sin();
        let tangent=axis.cross(v);
        let lo=if i%6==0{0.584}else{0.886};
        m.beam(p+v*lo*r,p+v*1.038*r,0.024*r,0.028*r,gold);
        if i%3==0{
            let peak=p+v*r*1.173;
            for d in [1.,-1.]{
                m.beam(p+v*0.981*r+tangent*d*0.057*r,peak,0.029*r,0.027*r,alloy(IVORY));
            }
            let q=p+v*1.095*r;
            m.frustum(q-axis*0.021*r,q+axis*0.021*r,0.037*r,0.026*r,led(CYAN,3),7);
        }
    }
    m.end_at(SKYLINE,0.,2350.,(FX_ID+motion.len())as u32);
    motion.push(Motion::Rotor{hub:p,axis,rad_s:speed,phase:0.});
}

pub(super) fn shrine(m:&mut Mesh,c:Vec3,r:f32,rng:&mut Rng,motion:&mut Vec<Motion>){
    let ang=rng.unit()*TAU;
    let f=vec3(ang.sin(),0.,ang.cos());
    let y=Vec3::Y;
    let d=f.cross(y);
    let stone=flat(IVORY);let gold=alloy(BRASS);
    let roof=alloy(BLUE);let dark=flat(MARINE);
    let p=|x:f32,h:f32,z:f32|c+(d*x+y*h+f*z)*r;
    let obb=|m:&mut Mesh,x,h,z,w,b,l,mat|{
        m.obb(p(x,h,z),d*(w*r*0.5),y*(b*r*0.5),f*(l*r*0.5),mat)
    };
    obb(m,0.,-0.04,0.,0.77,0.127,0.595,stone);
    for j in 0..6{
        let a=j as f32;
        obb(m,0.,0.029+a*0.0087,0.,0.8-0.023*a,0.0088,0.632-0.023*a,if j==5{gold}else{stone});
    }
    obb(m,0.,0.212,0.,0.476,0.272,0.271,dark);
    let high=r*0.285;
    for j in 0..7{
        for k in 0..5{
            if (1..6).contains(&j)&&(1..4).contains(&k){continue}
            let x=(j as f32-3.)*0.1;
            let z=(k as f32-2.)*0.102;
            column(m,p(x,0.078,z),high,0.067,r>120.);
        }
    }
    for side in [-1.,1.]{
        let z=side*0.135;
        for i in 0..5{
            let x=(i as f32-2.)*0.094;
            obb(m,x,0.219,z,0.047,0.17,0.011,alloy(BLUE));
            for u in [-1.,1.]{
                obb(m,x+0.028*u,0.216,z,0.006,0.192,0.019,led(0xffc751,2));
            }
        }
    }
    obb(m,0.,0.383,0.,0.731,0.047,0.517,stone);
    obb(m,0.,0.41,0.,0.742,0.009,0.528,gold);
    obb(m,0.,0.418,0.,0.739,0.011,0.527,dark);
    for side in [-1.,1.]{
        let gable=[p(-0.375,0.422,side*0.248),p(0.,0.534,side*0.248),p(0.375,0.422,side*0.248)];
        m.quad([gable[0],gable[1],gable[2],gable[2]],flat(0xf7d7a2));
        for x in [-1.,1.]{
            m.beam(p(x*0.395,0.417,0.276*side),p(0.,0.542,0.276*side),r*0.022,r*0.027,gold);
        }
        for k in 0..9{
            let x=(k as f32-4.)*0.0588;
            obb(m,x,0.384,0.259*side,0.026,0.031,0.004,gold);
        }
    }
    for s in [-1.,1.]{
        let corner=p(0.192*s,0.481,0.);
        let slope=d*0.19*s*r-y*0.061*r;
        m.obb(corner,f*0.28*r,slope.normalize().cross(f)*0.009*r,slope,roof);
        for i in 0..17{
            let z=(i as f32-8.)*0.034;
            m.beam(p(0.,0.551,z),p(s*0.388,0.428,z),0.007*r,0.011*r,alloy(0x36728d));
        }
    }
    m.beam(p(0.,0.549,-0.313),p(0.,0.549,0.313),0.023*r,0.027*r,gold);
    m.end(DETAIL,2830.);
    if r>82.{
        dial(m,c+y*0.4*r,r*0.486,f,motion,rng.range(0.06,0.145));
    }
}

pub(super) fn observatory(m:&mut Mesh,c:Vec3,r:f32,rng:&mut Rng,motion:&mut Vec<Motion>){
    let y=Vec3::Y;
    let p=|f:f32|c+y*r*f;
    let gold=alloy(BRASS);
    let rim=alloy(0xc8b9a6);
    let a=rng.unit()*TAU;
    for (h0,r0,h1,r1,mat) in [
        (-0.25,0.254,0.092,0.282,flat(IVORY)),(0.092,0.278,0.127,0.291,gold),(0.127,0.291,0.14,0.203,rim),
        (0.14,0.173,0.441,0.143,alloy(MARINE)),(0.44,0.152,0.482,0.198,gold),
        (0.482,0.209,0.515,0.206,rim),(0.515,0.204,0.597,0.166,alloy(BLUE)),(0.597,0.166,0.69,0.066,alloy(0x1d6591)),
        (0.69,0.067,0.742,0.017,gold),(0.742,0.015,1.,0.002,led(0xfda323,2))
    ]{
        m.frustum(p(h0),p(h1),r*r0,r*r1,mat,29);
    }
    for i in 0..14{
        let a=a+i as f32*TAU/14.;
        let side=vec3(a.cos(),0.,a.sin())*0.206*r;
        column(m,p(0.139)+side,0.35*r,0.075,false);
        m.beam(p(0.184)+side*0.821,p(0.431)+side*0.731,0.009*r,0.008*r,led(0xffa635,2));
    }
    m.end(DETAIL,2240.);
    if r>94.&&motion.len()<47{
        let axis=vec3(a.cos(),1.4,a.sin()).normalize();
        dial(m,p(0.46),r*0.445,axis,motion,-0.21);
    }
}

pub(super) fn terminal(t:&Track,m:&mut Mesh,rng:&mut Rng,motion:&mut Vec<Motion>){
    let gold=alloy(BRASS);let pale=alloy(IVORY);let blue=alloy(BLUE);let dark=alloy(MARINE);
    // A bright flight deck, arcades, flags and the start straight.
    for k in -8..12{
        let s=k as f32*13.;
        let r=t.frame(s);
        for side in [-1.,1.]{
            block(m,r,side*20.7,-1.89,0.,18.5,3.3,14.3,pale);
            block(m,r,side*20.7,-3.98,0.,18.7,1.,14.5,gold);
            block(m,r,side*19.,-5.98,0.,16.76,3.14,14.2,dark);
            block(m,r,side*21.66,4.13,0.,0.61,8.9,13.6,dark);
            block(m,r,side*19.91,10.63,0.,13.9,1.13,13.65,pale);
            block(m,r,side*19.91,10.14,0.,14.24,0.21,13.65,gold);
            block(m,r,side*19.91,11.37,0.,13.92,0.39,13.65,blue);
            for j in 0..2{
                let col=t.frame(s-3.25+j as f32*6.5);
                column(m,col.pos(side*15.,-0.19),10.36,0.076,true);
                block(m,col,side*16.,0.55,0.,0.62,1.5,6.68,gold);
                block(m,col,side*16.,1.54,0.,0.31,0.29,6.68,dark);
                block(m,col,side*16.,1.72,0.,0.35,0.087,6.68,led(0x31ecfa,3));
                let axis=col.f*side;
                let x=col.pos(side*16.5,12.5);
                m.cylinder(x-col.u,x+col.u*6.,0.07,gold,8);
                m.panel(x+col.u*4.7+axis*2.23,axis*2.22,col.u*1.23,mat(0xffffff,17,if k%4==0{59}else{55},3,181));
            }
            m.panel(r.pos(21.25*side,5.84),r.f*side*5.86,r.u*1.43,video([59,2,45,60,55][(k+8)as usize%5]));
            m.panel(r.pos(13.45*side,0.89),r.f*side*6.44,r.u*1.083,video(if k%2==0{55}else{59}));
            m.end(DETAIL,1420.);
            for j in 0..4{
                let o=r.pos(23.*side,11.55)+r.f*((j as f32-1.5)*3.13);
                land::tree(m,o,rng.range(3.6,7.61),rng.unit()*TAU,rng.pick(&[0,1,5]),0xe2dac4,true);
                m.end(FLORA,650.);
            }
        }
        m.end(DETAIL,1420.);
    }
    for i in 0..55{
        let s=(i as f32+0.64)*t.len/55.;
        if on_ramp(t,s)||t.delta(s,0.).abs()<159.{continue}
        let r=t.frame(s);
        let foot=r.p-r.u*23.;
        for a in [-1.,1.]{
            m.beam(r.pos(8.*a,-1.75),foot,2.47,3.12,pale);
            m.beam(r.pos(11.*a,-1.74)-r.f*6.,foot+r.u*9.,1.4,2.3,blue);
        }
        m.frustum(foot-r.u*22.,foot+r.u*2.,0.08,4.1,gold,12);
        make_arc(m,foot,r.u,r.r,r.f,8.,9.31,1.002,0.,TAU,36,pale,gold);
        make_arc(m,foot-r.u*0.9,r.u,r.r,r.f,7.88,8.316,0.9,0.,TAU,36,led(CYAN,3),blue);
        m.end(DETAIL,1780.);
    }
    for (i,j) in t.features.jumps.iter().enumerate(){
        for hit in [false,true]{
            let r=t.frame(if hit{j.exit()+5.}else{j.at-4.});
            let paint=if hit{0x008e70}else{BLUE};
            let light=if hit{0x54ff70}else{0xffb017};
            for side in [-1.,1.]{
                let q=r.pos((t.wall+4.17)*side,-12.);
                let top=q+Vec3::Y*if hit{32.}else{27.};
                m.frustum(q,top,3.9,1.91,pale,12);
                m.cylinder(top-Vec3::Y*3.,top,2.08,gold,12);
                m.frustum(top,top+Vec3::Y*7.7,1.94,0.231,alloy(paint),12);
                m.frustum(top+Vec3::Y*7.7,top+Vec3::Y*11.3,0.212,0.08,led(light,4),9);
                for y in [8.,18.,21.]{
                    m.cylinder(q+Vec3::Y*y,q+Vec3::Y*(y+0.88),if y<12.{3.76}else{2.983},alloy(paint),16);
                }
                let s=r.pos((t.wall+3.4)*side,3.)-r.f*4.;
                m.obb(s,r.f*0.25,r.u*1.09,r.r*3.11,dark);
                m.panel(s-r.f*0.27,r.r*3.,r.u*0.97,video(if hit{60}else{59}));
                let x=q+Vec3::Y*4.2;
                m.end(ROAD,1910.);
                dial(m,x,5.4,r.f,motion,side*(0.71+0.046*i as f32));
            }
        }
    }
}
