use super::*;
use crate::track::lift;

pub(super) fn sculpt(m:&mut Mesh,terrain:&basin::Basin,f:Fall,index:usize,rng:&mut Rng){
    let n=f.heading();
    let dir=lift(n,0.);
    let x=lift(n.perp(),0.);
    let y=Vec3::Y;
    let narrow=f.span<21.;
    let half=f.span*0.5;
    let width=half*if narrow{2.16}else{1.36}+if narrow{0.53}else{23.};
    let behind=if narrow{89.}else{193.};
    let crest=lift(f.p,f.height);
    let cols=(width*0.56).ceil()as usize+13;
    let rows=(f.height*0.238).round()as usize+12;
    let front=|k:usize,j:usize|{
        let q=k as f32/cols as f32*2.-1.;
        let d=j as f32/rows as f32;
        let along=q*width;
        let edge=smooth(half*0.73,width,along.abs());
        let p=f.p+n.perp()*along;
        let yr=f.height*(d-0.006)-(1.-d)*4.;
        let rand=noise(p*0.271);
        let layers=fbm(p*0.049+vec2(d*3.6,d*1.2));
        let ridges=(noise(p*0.283+d*1.17)-0.5)*2.;
        let cave=1.-smooth(0.0,0.58,d);
        let strain=(yr*0.14+layers*2.).sin()+0.42*(yr*0.79+layers*6.).cos();
        let lip=(d*11.).sin()*1.3+strain*1.19;
        let cap=(1.-smooth(0.871,1.,d))*(1.-edge*0.39)+edge*0.62;
        let crag=(layers-0.5)*15.+(rand-0.59)*10.+ridges*1.31;
        let bulge=edge*edge*(if narrow{1.6}else{16.});
        let dz= -2.2+(crag+lip)*cap+bulge-12.*cave*(1.-edge);
        let side=along+(layers-0.43)*4.11*cap;
        let rise=(noise(p*0.037+4.4)-0.522)*13.4+6.15*layers;
        let h=yr+cap*(rise-1.8)+edge*(layers-0.62)*f.height*0.43;
        lift(f.p+n.perp()*side+n*dz,h)
    };
    let top=|k:usize,j:usize|{
        let t=j as f32/21.;
        let v=front(k,rows);
        let q=k as f32/cols as f32*2.-1.;
        let p=v.xz()-n*(behind*t)+n.perp()*(q*width*0.14*(t*3.).sin());
        let end=smooth(0.68,1.,t);
        let bank=fbm(p*0.032);
        let rise=(bank-0.44)*36.+16.*q.abs();
        let level=mix(v.y,v.y+rise,smooth(0.08,0.64,t));
        lift(p,mix(level,-14.,end))
    };
    let rock=mat(0xffffff,12,15,0,166);
    // A notched wall with closed flanks, traced independently of the lower
    // resolution terrain so that the first water samples meet the rock lip.
    let mut strip=|map:&dyn Fn(usize,usize)->Vec3,cols:usize,rows:usize,reverse:bool|{
        let base=m.verts.len()as u32;
        for j in 0..=rows{for i in 0..=cols{
            let v=map(i,j);
            m.vertex(rock.v(v,Vec3::ZERO,v.xz(),0.814));
        }}
        let ix=|i:usize,j:usize|(base+(j*(cols+1)+i) as u32)as usize;
        for j in 0..=rows{for i in 0..=cols{
            let get=|i,j|m.verts[ix(i,j)].pos;
            let side=get((i+1).min(cols),j)-get(i.saturating_sub(1),j);
            let high=get(i,(j+1).min(rows))-get(i,j.saturating_sub(1));
            let normal=high.cross(side).normalize_or_zero()*if reverse{-1.}else{1.};
            m.verts[ix(i,j)].norm=normal;
            if i==cols||j==rows{continue}
            let a=ix(i,j)as u32;let b=a+1;let d=a+cols as u32+1;let c=d+1;
            if reverse{m.inds.extend([a,b,c,c,d,a]);}else{m.inds.extend([a,d,c,c,b,a]);}
        }}
        m.end(LAND,3520.);
    };
    strip(&front,cols,rows,false);
    strip(&top,cols,21,false);
    for sign in [-1.,1.]{
        let col=if sign<0.{0}else{cols};
        let flank=|j:usize,k:usize|{
            let v=front(col,k);
            let w=k as f32/rows as f32;
            let p=top(col,j);
            let disturbed=fbm(p.xz()*0.061+w*1.22);
            let z=mix(-12.,p.y,w);
            let t=smooth(0.,0.31,j as f32/21.);
            let a=vec3(p.x,z,p.z)+x*sign*(disturbed-0.5)*12.*(1.-w);
            let d=v+(p-front(col,rows))*vec3(1.,w,1.);
            d.lerp(a,t)
        };
        strip(&flank,21,rows,sign<0.);
    }
    for _ in 0..(f.span*1.18)as i32{
        let i=rng.next()as usize%cols;
        let j=1+rng.next()as usize%12;
        let v=top(i,j);
        let size=rng.range(6.,19.);
        if v.y<terrain.level(v.xz())-4.||terrain.distance(v.xz())<22.{continue}
        if j<=4&&(v-crest).dot(x).abs()<half*0.94{continue}
        let kind=rng.pick(&[0,1,2,8,2]);
        land::tree(m,v-y*size*0.26,size,rng.unit()*TAU,kind,rng.pick(&[0xb7f8b8,0xacdf8a,0x85db9a,0xd4f8a4]),false);
    }
    m.end(FLORA,1410.);
    let stream=mat(0xcefff2,55,(index*7)as u8,0,109);
    let w=(f.span*0.46)as usize+17;
    let h=38;
    let base=m.verts.len()as u32;
    let age=((f.height+5.)/4.905).sqrt();
    for j in 0..=h{
        let t=j as f32/h as f32;
        let life=t*age;
        for i in 0..=w{
            let u=i as f32/w as f32;
            let across=(u*2.-1.)*half;
            let stream_pos=vec2(across*0.16,index as f32*0.381);
            let breaks=noise(stream_pos);
            let ribbons=fbm(stream_pos*1.71+t*0.37)-0.53;
            let g=4.905*life*life;
            let velocity=f.velocity*(0.69+0.516*breaks+0.153*ribbons);
            let out=life*velocity-2.+(breaks-0.5)*1.3+ribbons*(2.8+t*5.6);
            let p=crest+dir*out+x*(across*(1.+t*t*0.067)+ribbons*t*1.64)+y*(0.87+breaks-g);
            let norm=(dir*(9.81*life)+y*velocity+x*ribbons*3.).normalize();
            let mut a=stream.v(p,norm,vec2(across,life),1.);
            a.col=[(t*255.)as u8,(u*255.)as u8,(breaks*255.)as u8,255];
            m.vertex(a);
            if i>0&&j>0{
                let a=base+((j-1)*(w+1)+i-1)as u32;
                let c=a+w as u32+1;
                m.inds.extend([a,a+1,c,c,a+1,c+1]);
            }
        }
    }
    m.end(LAND,3410.);
    let foam=mat(0xffffff,56,0,0,107);
    let mut ring=|n:f32|{
        let span=half*0.67+19.;
        let radius=f.throw_()*0.37+13.;
        for i in 0..52{
            let vert=|i:usize,mul:f32|{
                let a=i as f32/52.*TAU;
                let q=vec2(a.cos(),a.sin());
                let off=dir*(q.y*radius)+x*(q.x*span);
                let p=lift(f.foot(),0.61)+off*mul;
                foam.v(p,y,q*mul,1.)
            };
            m.four([vert(i,n),vert(i,1.44),vert(i+1,1.44),vert(i+1,n)]);
        }
    };
    ring(0.);
    m.end(LAND,2420.);
}
