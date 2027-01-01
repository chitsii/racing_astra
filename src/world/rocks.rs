//! Scanned roadside rock formations with an independent coarse mesh at distance.
use super::*;
use super::land::Ground;
use crate::track::lift;
use glam::Mat3;
use std::io::Read;

struct Scan{vertices:Vec<[f32;7]>,indices:Vec<u32>}
fn load()->Result<Vec<Scan>>{
    let storage=std::fs::read(crate::resources::path("assets/rocks.bin"))?;
    let mut buf=&storage[..];let mut scans=Vec::new();
    for _ in 0..6{
        let mut size=[0u32;2];
        buf.read_exact(bytemuck::cast_slice_mut(&mut size))?;
        let [n,m]=size;
        if n>5000||m>24000||m%3!=0{return Err("Invalid landscape geometry".into())}
        let mut vertices=vec![[0f32;7];n as usize];
        let mut indices=vec![0u32;m as usize];
        buf.read_exact(bytemuck::cast_slice_mut(&mut vertices))?;
        buf.read_exact(bytemuck::cast_slice_mut(&mut indices))?;
        if indices.iter().any(|&i|i>=n){return Err("Invalid landscape geometry".into())}
        scans.push(Scan{vertices,indices});
    }
    Ok(scans)
}
#[derive(Clone,Copy)]
struct Boulder{at:Vec3,extent:Vec3,spin:f32,scan:usize,tilt:f32}
impl Boulder{
    fn draw(self,m:&mut Mesh,scans:&[Scan],coarse:bool,mt:Material){
        let base=m.verts.len()as u32;
        let scan=&scans[2*self.scan+coarse as usize];
        let frame=Mat3::from_rotation_y(self.spin)*Mat3::from_rotation_z(self.tilt);
        for &[x,y,z,a,b,c,ao] in &scan.vertices{
            let p=self.at+frame*(self.extent*vec3(x,y,z));
            let n=frame*(vec3(a,b,c)/self.extent).normalize_or_zero();
            m.verts.push(mt.v(p,n,Vec2::ZERO,ao*(0.86+0.24*y)));
        }
        m.inds.extend(scan.indices.iter().map(|&i|i+base));
    }
}

pub(super) fn build(t:&Track,g:&Ground,m:&mut Mesh,rng:&mut Rng)->Result<()>{
    let scans=load()?;
    let arctic=t.id==4;
    let mt=mat(0xffffff,12,if arctic{8}else if t.gravel(){11}else{7},0,205);
    let mut items=Vec::new();
    for i in 0..(t.len/41.).ceil()as i32{
        items.clear();
        for _ in 0..if arctic{4}else{9}{
            let s=i as f32*41.+rng.range(0.,41.);
            if t.delta(s,0.).abs()<120.||t.water(s)>0.11||t.tunnel(s)||t.bridge(s){continue;}
            let r=t.at(s);
            let side=rng.pick(&[-1.,1.]);
            let size=rng.range(0.95,3.13)*rng.range(0.65,2.89);
            let d=t.wall+size*0.71+rng.range(1.94,16.4);
            let p=r.pos(side*d,0.).xz();
            if g.distance(p)<t.wall+size*0.52+2.46||noise(p*0.035)<0.34{continue}
            let extent=vec3(size,size*rng.range(0.54,1.21),size*rng.range(0.51,1.19));
            let embed=if t.id==crate::track::CALDERA{-0.24}else{0.};
            let at=lift(p,g.height(p)+extent.y*(rng.range(-0.23,0.18)+embed));
            items.push(Boulder{at,extent,spin:rng.range(0.,TAU),scan:rng.pick(&[1,2]),tilt:rng.range(-0.44,0.44)});
        }
        for far in [false,true]{
            for b in &items{b.draw(m,&scans,far,mt);}
            // Both ranges use identical group space for switching.
            m.end_at(LAND,if far{144.}else{0.},if far{608.}else{144.},0);
        }
    }
    for _ in 0..if arctic{140}else{326}{
        let s=rng.range(0.,t.len);
        if t.delta(s,0.).abs()<130.||t.water(s)>0.06||t.bridge(s)||t.tunnel(s){continue}
        let f=t.fraction(s);let side=rng.pick(&[-1.,1.]);
        let height=rng.range(6.5,31.)*if arctic{0.78}else{1.};
        let size=vec3(rng.range(0.85,2.45),1.,rng.range(0.6,1.06))*height;
        let r=t.at(s);
        let d=t.wall+size.z*0.66+rng.range(3.,19.);
        let p=r.pos(side*d,0.).xz();
        if g.distance(p)<t.wall+size.z*0.49+3.4{continue;}
        if !arctic&&(f<0.13||(0.590..0.854).contains(&f))&&rng.chance(0.88){continue}
        if arctic&&(g.height(p)<r.p.y||noise(p*0.047)<0.4){continue;}
        let embed=if t.id==crate::track::CALDERA{-0.16}else{0.};
        let at=lift(p,g.height(p)+height*(rng.range(-0.42,0.02)+embed));
        // Reject the whole formation if the approach to a bend would cross it.
        let rock=Boulder{at,extent:size,spin:-r.heading()+if side>0.{0.}else{TAU*0.5}+rng.range(-0.18,0.18),scan:0,tilt:rng.range(-0.22,0.22)};
        let frame=Mat3::from_rotation_y(rock.spin)*Mat3::from_rotation_z(rock.tilt);
        let fits=scans[0].vertices.iter().step_by(4).all(|q|{
            let v=at+frame*(size*Vec3::from_slice(q));
            g.distance(v.xz())>t.wall+3.32
        });
        if fits{
            rock.draw(m,&scans,true,mt);m.end_at(LAND,228.,990.,0);
            rock.draw(m,&scans,false,mt);m.end_at(LAND,0.,228.,0);
        }
    }
    Ok(())
}

/// Debris belts in orbital free fall. Bounds include all rotations and the
/// entire road profile. A clump can pass across the view, never the track.
pub(super) fn belt(t:&Track,m:&mut Mesh,rng:&mut Rng,motion:&mut Vec<Motion>)->Result<()>{
    let scans=load()?;
    let road=(0..t.points.len()).step_by(5).map(|i|t.frame(i as f32*t.step).p).collect::<Vec<_>>();
    let mt=mat(0xffffff,12,14,0,158);
    let mut occupied:Vec<(Vec3,f32)>=vec![];
    for region in 0..3{
        for batch in 0..14{
            let range=match region{0=>(1631.,3568.),1=>(5830.,8019.),_=>(672.,1144.)};
            let center=mix(range.0,range.1,(batch as f32+0.5)/14.);
            let side=if rng.chance(0.5){-1.}else{1.};
            let dir=if t.reverse{-1.}else{1.};
            let angle=rng.range(0.,TAU);
            let sector=|s:f32|t.frame(s*dir);
            let mut stones=vec![];
            for k in 0..if region<2{45}else{21}{
                let chance=rng.unit();
                let size=if k==0{rng.range(34.,93.)}else{1.08+chance.powi(5)*rng.range(11.,37.)};
                let span=if k==0{rng.range(164.,316.)}else{rng.range(48.,193.)};
                let angle=angle+rng.range(-1.12,1.12);
                let (x,y)=angle.sin_cos();
                let q=sector(center+rng.range(-133.,131.));
                let at=q.pos(x*span*side*dir,y*span);
                if road.iter().any(|p|p.distance_squared(at)<(size*0.89+34.).powi(2)){continue}
                if occupied.iter().any(|(p,r)|p.distance_squared(at)<(0.48*(r+size)).powi(2)){continue}
                let extent=vec3(size,size*rng.range(0.46,1.32),size*rng.range(0.47,1.34));
                let rock=Boulder{at,extent,spin:rng.range(0.,TAU),scan:rng.pick(&[1,2]),tilt:rng.range(-3.13,3.14)};
                occupied.push((at,size));
                if k==0&&batch%2==0{
                    rock.draw(m,&scans,false,mt);
                    m.end_at(LAND,0.,2607.,(FX_ID+motion.len())as u32);
                    let axis=vec3(rng.unit()-0.5,rng.unit()-0.45,rng.unit()-0.59);
                    motion.push(Motion::Rotor{hub:at,axis,rad_s:rng.range(0.013,0.054),phase:rng.unit()*TAU});
                }else{stones.push(rock);}
            }
            for b in &stones{b.draw(m,&scans,true,mt);}
            m.end(LAND,1696.);
        }
    }
    Ok(())
}
