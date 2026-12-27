//! Generator halls and service catwalks beside the shorter path. The
//! service bore is swept in six-metre sections along the actual pavement.
use super::*;
use crate::track::routes::Fork;

const AQUA:u32=0x00a4a6;
const ZINC:u32=0xaab4bc;
const BASALT:u32=0x202338;
const STRIP:u32=0xcaffff;
fn cement()->Material{mat(0xcecbac,57,0,0,211)}

pub(super) fn build(t:&Track,m:&mut Mesh,rng:&mut Rng,motion:&mut Vec<Motion>){
    for (slot,v) in t.forks.iter().enumerate(){
        let district=if t.reverse{t.forks.len()-slot-1}else{slot};
        match district{
            0=>gallery(t,v,m,rng,motion),
            1=>siphons(t,v,m,rng,motion),
            _=>arches(t,v,m),
        }
    }
}

fn gallery(t:&Track,v:&Fork,m:&mut Mesh,rng:&mut Rng,motion:&mut Vec<Motion>){
    let lane= -v.high*t.wall*0.5;
    let dark=alloy(BASALT);
    let white=alloy(ZINC);
    let light=led(STRIP,5);
    let aqua=alloy(AQUA);
    let w=t.wall*0.5+1.54;
    let count=24i32;
    let base=v.a+v.len()*0.5;
    let y=Vec3::Y;
    for j in -count..count{
        let r=t.frame_at(base+(j as f32+0.5)*6.,lane);
        let p=r.pos(lane,0.);
        let roof=p+r.u*11.15;
        let outer=j.abs()>19;
        let side=r.r;
        // Parallel light bars and open cells keep the next car visible.
        m.obb(roof,side*(w+2.4),r.u*0.86,r.f*3.42,if outer{aqua}else{dark});
        m.obb(roof-r.u*1.13,side*(w+2.),r.u*0.32,r.f*0.39,white);
        for sign in [-1.,1.]{
            let top=roof+side*sign*w;
            let bottom=p+side*sign*w;
            let cover=outer||sign==v.high;
            if cover||j%4==2{
                m.obb(top-r.u*7.+side*sign*2.8,r.r*2.91,r.u*9.4,r.f*3.35,cement());
            }
            m.beam(bottom-y*1.91,top,0.979,1.28,if j%4==0{aqua}else{dark});
            let shade=if j%4==0{led(ORANGE,4)}else{light};
            m.beam(top-r.u*6.91-side*0.616*sign,top-r.u*0.82-side*0.616*sign,0.196,0.273,shade);
            m.beam(top-r.u*4.71,top-r.u*1.43-side*3.37*sign,0.52,0.68,white);
            m.beam(top-r.u*4.67-r.f*0.386,top-r.u*1.33-side*3.61*sign-r.f*0.386,0.283,0.194,led(CYAN,3));
            m.obb(top-side*sign*4.82-r.u*1.023,side*0.34,r.u*0.24,r.f*3.19,dark);
            m.obb(top-side*sign*4.82-r.u*1.342,side*0.216,r.u*0.105,r.f*2.32,light);
            if j%6==0{
                let v=bottom+side*sign*3.6;
                let foot=vec3(v.x,-4.,v.z);
                m.beam(foot,v+y*22.,4.65,5.12,cement());
                m.obb(v+y*21.,side*2.62,r.u*0.56,r.f*3.23,aqua);
            }
            if j%2==0{
                let post=roof+side*(w+0.83)*sign+r.u*2.6;
                m.beam(post-r.u*1.92,post,0.132,0.161,dark);
                m.beam(post-r.f*6.14,post+r.f*6.14,0.176,0.194,alloy(YELLOW));
            }
        }
        if j%8==0{m.end(ROAD,1440.);}
    }
    for face in [-1.,1.]{
        let r=t.frame_at(base+count as f32*6.*face,lane);
        let p=r.pos(lane,0.);
        // The positive axis points INTO the powerhouse.
        let axis= -r.f*face;
        let across=axis.cross(y).normalize();
        let axis=y.cross(across);
        let color=alloy(0x017f8b);
        let pad=p+y*9.6;
        let hub=pad+y*19.4-axis*7.31;
        m.obb(pad+y*17.63+axis*10.12,across*19.3,y*16.117,axis*12.,cement());
        for sign in [-1.,1.]{
            let tower=pad+across*(w+6.92)*sign-axis*0.48;
            let foot=vec3(tower.x,-8.,tower.z);
            let height=tower.y+43.82;
            m.obb(foot+y*(height*0.5),across*5.64,y*(height*0.5),axis*5.19,cement());
            m.obb(tower+y*32.,across*6.41,y*1.82,axis*6.28,color);
            m.obb(tower+y*34.43,across*5.81,y*0.73,axis*5.81,dark);
            m.obb(tower+y*35.26,across*5.82,y*0.14,axis*5.83,light);
            for i in 0..3{
                let centre=tower-axis*6.38+across*3.07*(i as f32-1.);
                let top=centre+y*(26.-i as f32*2.);
                m.cylinder(centre-y*height*0.63,top,1.147,color,13);
                m.cylinder(top,top+y*1.19,1.194,dark,13);
                for x in -6..4{
                    let pos=centre+y*(x as f32*7.-0.83);
                    m.cylinder(pos-y*0.15,pos+y*0.15,1.28,alloy(0xf59a2c),13);
                }
            }
            let beacon=tower+y*35.34;
            m.cylinder(beacon,beacon+y*4.4,0.139,white,8);
            m.cylinder(beacon+y*4.4,beacon+y*5.37,0.26,led(ORANGE,8),8);
            let pillar=pad+across*(w-0.141)*sign-axis*3.12;
            m.beam(pillar+y*7.,pillar-y*9.99,0.749,1.01,dark);
            m.beam(pillar-axis*0.533+y*6.,pillar-axis*0.533-y*8.69,0.185,0.21,light);
            let toe=p+across*15.1*sign-axis*14.;
            let pipe=toe+y*3.2;
            m.beam(toe,vec3(toe.x,-4.,toe.z),3.43,3.67,cement());
            m.cylinder(pipe-axis*38.,pipe+axis*5.,1.042,color,16);
            return_pipe(m,pipe-axis*38.,-axis,1.042,color);
            let trestle=pipe-axis*21.;
            m.beam(vec3(trestle.x,-5.,trestle.z),trestle-y*0.89,2.1,1.91,cement());
            m.obb(trestle-y*1.37,across*2.3,y*0.53,axis*1.11,dark);
            m.cylinder(pipe,pipe+y*11.,1.111,color,14);
            m.cylinder(pipe+y*10.,pipe+y*10.+axis*6.94,1.131,color,14);
            for i in 0..7{
                let q=pipe-axis*(i as f32*6.);
                m.cylinder(q,q-axis*0.461,1.23,white,12);
            }
        }
        let cross=pad+y*1.67-axis*3.39;
        m.obb(cross,across*9.84,y*2.26,axis*1.18,dark);
        m.obb(cross+y*2.37,across*10.47,y*0.197,axis*1.31,aqua);
        m.obb(cross-y*2.34,across*10.39,y*0.09,axis*1.25,light);
        m.panel(cross-axis*1.221,across*8.4,y*2.09,video(73));
        for dy in [3.4,32.52]{
            let q=pad+y*dy-axis*6.43;
            m.obb(q,across*18.,y*0.624,axis*1.11,dark);
            for j in -14..15{
                let at=q+across*(1.214*j as f32)-axis;
                m.beam(at,at+y*2.11,0.136,0.125,white);
            }
            m.beam(q+y*2.11-axis-across*17.27,q+y*2.11-axis+across*17.27,0.114,0.14,alloy(YELLOW));
        }
        m.end(ROAD,1990.);
        sky::fan(m,hub,axis,across,y,12.23,0.63*face,motion,rng);
    }
}

fn siphons(t:&Track,v:&Fork,m:&mut Mesh,rng:&mut Rng,motion:&mut Vec<Motion>){
    let lane= -v.high*t.wall*0.5;
    let w=t.wall*0.5+2.73;
    let stone=cement();
    let dark=alloy(BASALT);
    let warm=alloy(0xcb4d22);
    let bright=led(0xffefaa,4);
    let u=Vec3::Y;
    for cluster in [0.,1.]{
        for j in 0..4{
            let s=v.a+v.len()*(0.226+0.377*cluster)+j as f32*48.;
            let r=t.frame_at(s,lane);
            let p=r.pos(lane,0.);
            let x=r.f.cross(u).normalize();
            let z=u.cross(x);
            let o=p+u*(14.5+3.2*(j%2)as f32);
            for side in [-1.,1.]{
                let a=o+x*w*side;
                let foot=vec3(a.x,-6.,a.z);
                m.cylinder(foot,a,1.87,stone,14);
                m.frustum(foot,foot+u*16.,3.23,2.36,stone,14);
                m.cylinder(a-u*4.26,a,2.33,dark,14);
                m.cylinder(a-u*2.33,a-u*1.99,2.354,bright,14);
                for q in [-1.,1.]{
                    m.beam(a+z*1.6*q-u*13.64,a+z*q*1.8-x*4.85*side,0.67,0.56,warm);
                    m.beam(a+z*1.61*q-u*13.56,a+z*q*1.86-x*4.56*side-u*1.37,0.22,0.273,bright);
                }
            }
            m.obb(o,x*21.7,u*1.32,z*2.71,dark);
            let hub=o+x*v.high*18.61+u*12.19;
            m.cylinder(hub-z*7.,hub+z*7.,10.19,warm,24);
            for side in [-1.,1.]{
                sky::fan(m,hub+z*side*9.16,z*(-side),x*(-side),u,10.45,side*(0.51+0.126*j as f32),motion,rng);
            }
            let tube=o+u*3.55;
            m.cylinder(tube-x*58.,tube+x*58.,1.94,warm,16);
            for side in [-1.,1.]{
                let end=tube+x*side*58.;
                return_pipe(m,end,x*side,1.94,warm);
                let brace=tube+x*side*37.-u*2.45;
                let pier=vec3(brace.x,-8.,brace.z);
                m.obb(brace,x*2.81,u*0.73,z*3.58,dark);
                m.frustum(pier,brace,3.7,2.37,stone,12);
                m.cylinder(brace-u*2.1,brace-u*1.67,2.51,bright,12);
                for d in [-1.,1.]{
                    m.beam(brace-u*13.51,brace+x*d*11.,1.07,1.05,stone);
                }
            }
            let walkway=tube-u*1.16-z*3.12;
            m.obb(walkway,x*58.,u*0.177,z*1.31,dark);
            let front=walkway-z*1.21;
            for slot in -20..=20{
                let a=front+x*slot as f32*2.88;
                m.beam(a,a+u*1.73,0.152,0.154,alloy(ZINC));
                if slot%4==0{m.beam(a,a+z*4.53-u*2.11,0.4,0.41,warm);}
            }
            for dy in [0.95,1.7]{
                let rail=front+u*dy;
                m.beam(rail-x*58.,rail+x*58.,0.149,0.162,alloy(YELLOW));
            }
            for k in -7..8{
                let a=tube+x*(7.6*k as f32);
                m.cylinder(a-x*0.31,a+x*0.31,2.27,alloy(ZINC),18);
            }
            m.end(ROAD,1520.);
        }
    }
}

fn return_pipe(m:&mut Mesh,start:Vec3,dir:Vec3,radius:f32,coat:Material){
    let y=Vec3::Y;
    let a=m.elbow(start,dir,-y,radius*2.15,radius,coat);
    let end=vec3(a.x,-8.,a.z);
    m.cylinder(a,end,radius,coat,16);
    m.frustum(end,end+y*17.,3.7*radius,1.74*radius,cement(),16);
    for i in 0..((a.y-6.)/7.)as i32{
        let centre=a-y*(i as f32*7.);
        let mat=if i%5==0{alloy(YELLOW)}else{alloy(ZINC)};
        m.cylinder(centre,centre-y*(radius*0.37),radius*1.105,mat,16);
    }
}
fn arches(t:&Track,v:&Fork,m:&mut Mesh){
    let lane= -v.high*t.wall*0.5;
    let frame=alloy(0xfa9027);
    let chrome=alloy(0xc9d9dd);
    let basalt=alloy(BASALT);
    for i in 0..=15{
        let r=t.frame_at(v.a+v.len()*0.259+29.*i as f32,lane);
        let p=r.pos(lane,0.);
        let top=p+r.u*17.;
        for side in [-1.,1.]{
            let foot=p+r.r*side*9.72;
            let pivot=p+r.r*side*8.93+r.u*9.7;
            m.beam(foot-r.u*4.9,pivot,1.51,1.327,basalt);
            m.beam(foot-r.u*2.4,pivot,1.61,0.85,frame);
            m.beam(pivot,top,1.48,1.21,chrome);
            m.beam(pivot-r.u*3.,top-r.u*3.73,1.61,1.03,frame);
            m.beam(pivot-r.u*3.69,top-r.u*4.42,0.43,0.32,led(0xffdd76,4));
            m.beam(foot-r.u*3.22,vec3(foot.x,-6.,foot.z),1.81,1.82,cement());
            m.beam(foot-r.u*1.19,p-r.u*5.41,1.85,1.68,chrome);
            m.beam(pivot,pivot+r.f*29.61,0.782,0.619,basalt);
        }
        m.end(ROAD,1320.);
    }
}
