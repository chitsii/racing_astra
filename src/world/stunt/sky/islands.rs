//! Coastal karst. Each island has a recessed skirt at sea level and eroded
//! radial buttresses. Use the very same triangles for placing the canopy.
use super::*;
use crate::track::lift;

pub(super) fn build(t:&Track,m:&mut Mesh,rng:&mut Rng){
    let focus=(t.lo+t.hi)*0.5;
    let mut islands=vec![];
    let cliff=mat(0xffffff,12,9,0,203);
    for layer in 0..4{
        for k in 0..[66,39,26,35][layer]{
            let s=(k as f32+rng.unit())*t.len/[66.,39.,26.,35.][layer];
            let a=t.frame(s);
            let flank=if k%2==0{1.}else{-1.};
            let (position,scale,h)=match layer{
                0=>{
                    let size=rng.range(37.,113.);
                    let y=rng.range(51.,165.)*if k%5==1{1.66}else{1.};
                    (a.pos((size*1.2+rng.range(31.,118.))*flank,0.).xz(),size,y)
                },
                1=>{
                    let size=rng.range(112.,219.);
                    let p=a.pos(rng.range(257.,499.)*flank,0.).xz();
                    (p,size,rng.range(45.,301.))
                },
                2=>{
                    let size=rng.range(21.,68.);
                    let p=a.pos(rng.range(4.,68.)*flank,0.).xz();
                    (p,size,rng.range(12.,33.))
                },
                _=>{
                    let size=rng.range(127.,356.);
                    let dir=Vec2::from_angle(TAU*(k as f32+rng.unit())/35.);
                    let p=focus+dir*rng.range(1168.,1992.);
                    (p,size,rng.range(126.,421.))
                },
            };
            let closest=t.frame(t.nearest(position));
            let room=position.distance(closest.p.xz());
            let span=if layer==2{scale}else{scale.min((room-34.)*0.828)};
            if span<24.||h/span>4.23&&layer!=3||islands.iter().any(|&(p,r):&(Vec2,f32)|position.distance(p)<(span+r)*0.464){continue}
            islands.push((position,span));
            let n=if layer==0{84}else if layer==2{38}else{57};
            island(m,position,span,h.min(span*3.04),n,cliff,rng,layer<2);
        }
    }
}
fn island(m:&mut Mesh,pos:Vec2,radius:f32,peak:f32,w:usize,mt:Material,rng:&mut Rng,plant:bool){
    let h=w/2;
    let shoulder=rng.range(0.38,0.83);
    let phase=rng.unit()*TAU;
    let base=m.verts.len()as u32;
    let rng2=vec2(rng.range(-64.,93.),rng.range(-49.,83.));
    let oval=rng.range(0.612,1.017);
    let dir=Vec2::from_angle(phase);
    for j in 0..=h{
        let t=j as f32/h as f32;
        let height=t*1.09-0.084;
        for i in 0..w{
            let a=i as f32/w as f32*TAU;
            let radial=vec2(a.cos(),a.sin());
            let mild=noise(radial*2.9+rng2);
            let ridge=(fbm(radial*3.6+dir*t*0.881+rng2)*2.-1.).abs();
            let wave=fbm(radial*(0.53+5.24*t)+rng2*0.21);
            let top=(1.-smooth(0.69,1.13,t)).powf(0.61);
            let shelf=1.-smooth(0.017,0.28,t);
            let crag=1.-smooth(0.97,1.,t);
            let profile=0.44+0.28*mild+0.21*ridge+0.23*shelf+0.111*(wave-0.5);
            let tail=(profile+0.076*(wave-0.4)+0.062*(t*15.+2.8*mild).sin())*(1.-shoulder*t*0.42)*top*crag;
            let off=dir.rotate(radial*vec2(1.,oval))*radius*tail;
            let grain=fbm(off/radius*13.7+phase+vec2(t*3.31,0.))-0.426;
            let p=off+pos+dir.perp()*(radius*(t-0.5)*0.15);
            let z=peak*(height+0.148*grain*smooth(0.05,0.21,t)+0.063*(wave-0.5)*crag);
            let y=if j==0{-21.}else{z};
            m.vertex(mt.v(lift(p,y),Vec3::Y,off,(0.76+0.28*t+0.25*grain).clamp(0.68,1.)));
        }
    }
    let id=|i:usize,j:usize|base+(j*w+i%w)as u32;
    for j in 0..=h{
        for i in 0..w{
            let v=|i,j|m.verts[id(i,j)as usize].pos;
            let az=v(i+1,j)-v(i+w-1,j);
            let vert=v(i,(j+1).min(h))-v(i,j.saturating_sub(1));
            let normal=if j==h{Vec3::Y}else{vert.cross(az).normalize_or_zero()};
            m.verts[id(i,j)as usize].norm=normal;
            if j==h{continue}
            let (a,b,c,d)=(id(i,j),id(i+1,j),id(i+1,j+1),id(i,j+1));
            m.inds.extend([a,d,b,d,c,b]);
        }
    }
    m.end(LAND,4260.);
    let foam=mat(0xf3faec,48,0,0,176);
    let edge=|i:usize|{
        let mut a=m.verts[id(i,0)as usize].pos;
        for j in 1..=h{
            let b=m.verts[id(i,j)as usize].pos;
            if b.y>0.48{return a.lerp(b,(0.48-a.y)/(b.y-a.y));}
            a=b;
        }
        a
    };
    let shore:Vec<_>=(0..w).map(edge).collect();
    for i in 0..w{
        let wave=|i:usize,q:f32|{
            let base=shore[i%w];
            let dir=(base-lift(pos,base.y)).normalize_or_zero();
            let offset=base+dir*(q*12.-4.1);
            foam.v(offset,Vec3::Y,vec2(q,0.),1.)
        };
        m.four([wave(i,0.),wave(i,1.),wave(i+1,1.),wave(i+1,0.)]);
    }
    m.end(DETAIL,1360.);
    if plant{
        for _ in 0..(radius*6.35)as usize{
            let i=rng.next()as usize%w;
            let j=if rng.chance(0.63){h*3/5+rng.next()as usize%(h*2/5)}else{rng.next()as usize%h};
            let v=m.verts[id(i,j)as usize];
            if v.norm.y<0.19||v.pos.y<5.2{continue}
            let foliage=if v.norm.y>0.42{rng.pick(&[0,1,0,1,2])}else{8};
            let y=if foliage==8{rng.range(2.6,5.2)}else{rng.range(5.8,16.3)};
            land::tree(m,v.pos-Vec3::Y*(y*0.107),y,rng.unit()*TAU,foliage,
                rng.pick(&[0x9cbd73,0xb1cc8a,0x96b985,0xc4d894,0xe2e6b1]),false);
        }
        m.end(FLORA,1260.);
    }
}
