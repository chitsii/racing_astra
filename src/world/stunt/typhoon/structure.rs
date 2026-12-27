use super::*;

pub(super) fn bridgework(t:&Track,m:&mut Mesh){
    let n=(t.len/62.).round()as usize;
    for i in 0..n{
        let f=(i as f32+0.25)/n as f32;
        let s=t.len*if t.reverse{1.-f}else{f};
        if t.jump(s).is_some(){continue}
        if let Some(f)=t.fork_at(s){
            let ramp=((s-f.a).min(f.b-s))>174.;
            let offs=t.wall*0.5;
            for side in f.lanes(){
                if ramp&&side==f.high{continue}
                let r=t.frame_at(s,side);
                pier(m,r,side*offs,offs,false);
            }
        }else{
            pier(m,t.frame(s),0.,t.wall,i%3==0);
        }
    }
    for (j,v) in t.forks.iter().enumerate(){
        let color=if t.reverse==(j==0){0x28abca}else{0xff6322};
        let lane=v.high*t.wall*0.5;
        let edge=t.wall*0.5+2.6;
        // Two mirrored fans of cable stays on each climbing section.
        for u in [0.329,0.671]{
            let s=v.a+v.len()*u;
            let r=t.frame_at(s,lane);
            let y=Vec3::Y;
            let d=r.f.cross(y).normalize();
            let axis=y.cross(d);
            let mid=r.pos(lane,0.);
            let base=mid-y*8.26;
            let foot=vec3(mid.x,-9.,mid.z);
            m.obb((base+foot)*0.5,d*4.72,y*((base.y-foot.y)*0.5),axis*4.21,riprap(0xc7c4b9));
            m.obb(base,d*(edge+5.44),y*1.39,axis*5.27,iron(INK));
            m.obb(base-y*1.27,d*(edge+4.62),y*0.22,axis*5.18,enamel(color));
            for sign in [-1.,1.]{
                let ankle=base+d*(edge+2.7)*sign;
                let knee=ankle+d*sign*6.97+y*23.;
                let neck=mid+d*sign*2.24+y*56.;
                let crown=neck+y*33.;
                m.beam(base-y*23.,ankle,3.81,3.54,riprap(0xbeb9aa));
                m.beam(ankle,knee,3.67,4.72,enamel(color));
                m.beam(knee,neck,3.43,4.44,enamel(CREAM));
                m.beam(neck,crown,3.17,3.77,enamel(color));
                m.beam(neck-y*2.26,crown+y*0.32,1.76,2.076,iron(INK));
                for face in [-1.,1.]{
                    let cap=axis*2.32*face;
                    m.beam(knee+cap,neck+cap,0.419,0.36,lamp(0xffead1));
                    m.beam(ankle+cap,knee+cap,0.461,0.42,lamp(PORT));
                    m.beam(neck+cap,crown+cap,0.26,0.46,lamp(CREAM));
                }
                let tip=crown+y*3.73;
                m.cylinder(crown,tip,0.183,iron(INK),9);
                m.cylinder(tip,tip+y*1.03,0.38,lamp(0xff3f20),9);
                for dir in [-1.,1.]{
                    for j in 0..9{
                        let at=t.frame_at(s+dir*(32.+16.*j as f32),lane);
                        let from=at.pos(lane+(edge-0.74)*sign,-0.68);
                        let to=neck+y*(3.+3.46*j as f32)+axis*dir*1.75;
                        let head=from.lerp(to,0.054);
                        m.cylinder(head,to,0.186,enamel(CREAM),6);
                        m.cylinder(from,head,0.362,iron(color),8);
                        m.cylinder(head,head.lerp(to,0.012),0.335,lamp(0xffe4a1),7);
                        m.obb(from,at.f*1.32,at.r*1.56,at.u*0.61,iron(INK));
                    }
                }
                m.end(ROAD,2460.);
            }
            m.obb(mid+y*55.26,d*5.16,y*4.85,axis*3.14,iron(INK));
            for side in [-1.,1.]{
                let p=mid+y*55.26+axis*side*3.156;
                m.panel(p,-d*side*4.9,y*1.26,video(74));
            }
            m.end(ROAD,2140.);
        }
    }
    // Launch combs on both lips. Arrow direction always follows the race.
    for &jump in &t.features.jumps{
        for dir in [-1.,1.]{
            let at=if dir<0.{jump.at}else{jump.exit()};
            let color=if dir<0.{SIGNAL}else{0x0affad};
            for j in 0..=10{
                let r=t.frame(at+dir*(3.+j as f32*6.42));
                for sign in [-1.,1.]{
                    let pos=r.pos(sign*(t.wall+1.),0.);
                    let h=(11.-j as f32)*0.58+1.516;
                    let top=pos+Vec3::Y*h+r.r*sign*h*0.32;
                    m.beam(pos-Vec3::Y*2.21,top,0.37,0.58,iron(INK));
                    m.beam(pos.lerp(top,0.31),top,0.393,0.596,lamp(color));
                    let ledge=r.pos(sign*(t.wall+0.884),0.92);
                    m.obb(ledge,r.r*0.279,r.f*2.92,r.u*0.104,lamp(color));
                }
            }
            let r=t.frame(at+dir*3.);
            pier(m,r,0.,t.wall,true);
            block(m,r,0.,-1.81,-dir*2.13,t.wall*2.,2.17,3.76,iron(INK));
            for j in -5..=5{
                block(m,r,j as f32*2.56,-1.72,-dir*4.03,2.11,0.407,0.211,lamp(color));
            }
            m.end(ROAD,1390.);
        }
    }
}
fn pier(m:&mut Mesh,r:Road,offset:f32,half:f32,buoy:bool){
    let y=Vec3::Y;
    let p=r.pos(offset,-2.79);
    let mid=vec3(p.x,0.73,p.z);
    let paint=enamel(0xd5cdba);
    let inox=iron(INK);
    m.obb(p,r.r*half,r.u*1.37,r.f*2.43,paint);
    m.obb(p-r.u*1.05,r.r*(half+0.14),r.u*0.38,r.f*2.49,inox);
    for s in [-1.,1.]{
        let head=p+r.r*(half*0.77*s);
        let vx=(r.f.cross(y)).normalize();
        let at=mid+vx*(half*0.42*s);
        let width=if half<10.{1.438}else{2.11};
        m.frustum(at-y*7.8,at+y*3.74,width*1.56,width*1.22,inox,10);
        m.cylinder(at+y*3.73,at+y*4.37,width*1.21,enamel(SIGNAL),10);
        let cap=at.lerp(head,0.81);
        m.beam(at,cap,width*1.76,width*1.855,riprap(0xbdbcb6));
        m.beam(cap,head,width*1.95,width*1.85,paint);
        m.beam(cap.lerp(at,0.35),p,width*0.9,width*0.91,iron(0x86473d));
        if buoy{
            let q=mid+vx*(half+8.36)*s;
            m.frustum(q-y*3.,q+y*0.662,1.618,1.237,iron(RUST),10);
            m.frustum(q+y*0.633,q+y*1.2,1.186,0.41,paint,10);
            m.cylinder(q+y*1.2,q+y*3.,0.23,inox,8);
            m.cylinder(q+y*2.79,q+y*3.23,0.382,lamp(if s>0.{0xff2814}else{0x11ffa7}),9);
        }
    }
    m.end(ROAD,1720.);
}
