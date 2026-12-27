use super::*;

/// Look for scenery inside the driving corridor. Tests vertices plus additional
/// samples in the interior of large triangles, in both travel directions.
#[test]
#[ignore="builds twelve complete worlds, including production assets"]
fn road_clearance(){
    let mut violations=0;
    for id in 0..crate::track::ROAD_COUNT{for rev in [false,true]{
        let t=Track::new(id,rev);
        let World{mesh,motion,..}=World::generate(&t).unwrap();
        const W:i32=512;
        let mut lut=vec![-1i32;(W*W)as usize];
        let key=|p:Vec3|{
            let v=(p.xz()/6.).floor().as_ivec2()+W/2;
            (v.x.clamp(0,W-1)+W*v.y.clamp(0,W-1))as usize
        };
        for (j,r) in t.points.iter().enumerate(){
            for z in -3..=3{for x in -3..=3{
                let i=key(r.p)+((x+z*W)+4*W)as usize-(4*W)as usize;
                let k=lut[i];
                let tile=vec2((i%W as usize)as f32,(i/W as usize)as f32)*6.+3.-3.*W as f32;
                if k<0||r.p.xz().distance_squared(tile)<t.points[k as usize].p.xz().distance_squared(tile){
                    lut[i]=j as i32;
                }
            }}
        }
        let mut errors=std::collections::BTreeMap::new();
        for b in &mesh.batches{
            if b.kind==SKYLINE{continue}
            let mut check=|p:Vec3,mat:[u8;4]|{
                assert!(p.is_finite());
                let k=lut[key(p)];
                if k<0{return}
                let r=t.points[k as usize];
                let h=(p-r.p).dot(r.u);
                if !(-1.4..5.8).contains(&h)||(p-r.p).dot(r.r).abs()>t.wall+2.{return}
                let (s,d)=t.project(p.xz(),k as f32*t.step);
                let r=t.at(s);let h=(p-r.p).dot(r.u);
                if d.abs()<t.half+0.2&&(0.144..4.37).contains(&h){
                    let tag=(b.kind,mat[0],mat[1],(s/50.)as i32);
                    errors.entry(tag).or_insert((s,d,h,p));
                }
            };
            for tri in mesh.inds[b.range.start as usize..b.range.end as usize].chunks_exact(3){
                let a=&mesh.verts[tri[0]as usize];
                let c=mesh.verts[tri[1]as usize].pos;let d=mesh.verts[tri[2]as usize].pos;
                let p=a.pos;
                check(p,a.mat);check(c,a.mat);check(d,a.mat);
                let edge=p.distance_squared(c).max(c.distance_squared(d)).max(d.distance_squared(p));
                if edge>20.&&b.kind!=FLORA{
                    let steps=(edge.sqrt()/3.8).ceil().clamp(2.,32.)as usize;
                    for i in 0..steps{for j in 0..steps-i{
                        check(p+((c-p)*(i as f32+0.31)+(d-p)*(j as f32+0.31))/steps as f32,a.mat);
                    }}
                }
            }
        }
        for p in &motion{
            for time in [-1.,0.,74.,2179.]{assert!(p.transform(time).is_finite());}
        }
        println!("clearance id={id} rev={rev} issues={}",errors.len());
        for (tag,(s,d,h,p)) in errors.iter().take(12){
            println!("  {tag:?} at {s:0.2}m across {d:0.2} height {h:0.2} {p:0.1}");
        }
        violations+=errors.len();
    }}
    assert_eq!(violations,0);
}

#[test]
#[ignore="builds six stunt worlds and samples helical road volume"]
fn stunt_road_clearance(){
    use std::collections::{HashMap,BTreeMap};
    use glam::IVec3;
    let mut violations=0;
    for id in crate::track::ROAD_COUNT..crate::track::TRACK_COUNT{
        if let Ok(wanted)=std::env::var("ASTRA_CHECK_TRACK")&&wanted!=id.to_string(){continue}
        for reverse in [false,true]{
            let t=Track::new(id,reverse);
            let World{mesh,motion,..}=World::generate(&t).unwrap();
            let mut cells=HashMap::new();
            let cell=|v:Vec3|(v/15.).floor().as_ivec3();
            for i in (0..t.points.len()).step_by(3){
                let s=t.step*i as f32;
                let sides=if t.fork_at(s).is_some(){&[-1.,1.][..]}else{&[0.][..]};
                for &side in sides{
                let r=t.frame_at(s,side);
                let p=r.pos(t.wall*0.48*side,0.);
                for z in -2..=2{for x in -2..=2{for y in -2..=2{
                    let key=cell(p)+IVec3::new(x,y,z);
                    let c=(key.as_vec3()+0.5)*15.;
                    let d=c.distance_squared(p);
                    let old=cells.entry(key).or_insert((d,s,side));
                    if d<old.0{*old=(d,s,side);}
                }}}}
            }
            let mut errors=BTreeMap::new();
            let mut check=|p:Vec3,kind:u8,mat:[u8;4]|{
                assert!(p.is_finite());
                let Some((_,s,side))=cells.get(&cell(p))else{return};
                let mut s=*s;
                let side=*side;
                for i in 0..3{
                    let r=t.frame_at(s,side);
                    let dv=p-r.p;
                    let d=dv.dot(r.r);let h=dv.dot(r.u);
                    if i==0&&(d.abs()>t.wall+5.||h.abs()>if t.aerial(){64.}else if t.gravel(){17.}else{10.}){break}
                    let over_gap=t.aerial()&&t.jump(s).is_some();
                    if i==2&&over_gap&&mat[0]==49{return}
                    let over_dirt=t.gravel()&&t.features.jumps.iter().any(|j|{
                        let d=t.delta(s,j.at);
                        d>=0.&&d<j.span+44.
                    });
                    let roof=if over_gap{56.}else if over_dirt{14.72}else{4.43};
                    let inside=t.fork_at(s).is_none()||side*d>0.57;
                    if i==2&&inside&&d.abs()<t.half+0.24&&(0.19..roof).contains(&h)&&dv.dot(r.f).abs()<1.1{
                        let tag=(kind,mat[0],mat[1],(s/54.)as i32);
                        errors.entry(tag).or_insert((s,d,h,p));
                    }
                    s+=dv.dot(r.f);
                }
            };
            for b in &mesh.batches{
                if b.kind==SKYLINE&&(t.id!=crate::track::CALDERA||mesh.verts[mesh.inds[b.range.start as usize]as usize].mat[1]!=12){continue}
                let anim=(b.object as usize).checked_sub(FX_ID).map(|k|&motion[k]);
                for time in if anim.is_some(){&[0.1,12.45,136.,519.][..]}else{&[0.][..]}{
                    let rot=anim.map(|a|a.transform(*time)).unwrap_or(glam::Mat4::IDENTITY);
                    for tri in mesh.inds[b.range.start as usize..b.range.end as usize].chunks_exact(3){
                        let v=&mesh.verts[tri[0]as usize];
                        let [a,c,d]=[0,1,2].map(|i|rot.transform_point3(mesh.verts[tri[i]as usize].pos));
                        for pos in [a,c,d]{check(pos,b.kind,v.mat);}
                        let width=a.distance(c).max(a.distance(d)).max(d.distance(c));
                        if width<4.6||b.kind==FLORA{continue}
                        let steps=(width/3.7).ceil().clamp(2.,48.)as usize;
                        for i in 0..steps{for j in 0..steps-i{
                            check(a+((c-a)*(i as f32+0.31)+(d-a)*(j as f32+0.31))/steps as f32,b.kind,v.mat);
                        }}
                    }
                }
            }
            println!("stunt clearance {id} rev={reverse} issues={}",errors.len());
            for (tag,(s,d,h,p)) in errors.iter().take(9){
                println!("  {tag:?} at {s:0.2}m across {d:0.2} height {h:0.2} {p:0.1}");
            }
            violations+=errors.len();
        }
    }
    assert_eq!(violations,0);
}

