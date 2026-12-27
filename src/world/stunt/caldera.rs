//! The summit, flank channels and vents are cut from the same rock surface.
//! Vertex heat tracks the molten core and cools across the edge of the flow.
use super::*;
mod geology;
mod plant;
pub(crate) use plant::chimneys;
use crate::track::lift;
use super::super::land::Ground;
pub(crate) fn lava(p:Vec2,d:f32,wall:f32)->f32{
    let span=d-wall;
    let flow=noise(p*0.0054+37.6);
    let bed=noise(p*0.0127+0.61*flow);
    let basin=noise(p*0.0031+52.6);
    let dry=smooth(2.,7.1,span);
    let lake=smooth(0.746,0.91,flow*0.76+basin*0.48)*smooth(13.,48.,span);
    let line=1.-smooth(0.009,0.066,(bed+0.35*flow-0.686).abs());
    let side=smooth(0.671,0.81,basin+0.39*flow)*(1.-smooth(1.,9.,(span-12.-4.*bed).abs()));
    dry*line.max(lake).max(side*0.98)
}
pub(super) fn build(t:&Track,g:&Ground,m:&mut Mesh,rng:&mut Rng,motion:&mut Vec<Motion>){
    geology::scarp(t,g,m,rng);
    plant::build(t,g,m,motion);
    // Broad fissured cones circle the central peak. Each crater has its own
    // lip, ring of vents, descending glow and a flat molten interior.
    for (id,(x,z,base,h,r)) in [
        (1691.,187.,-52.,821.,571.),(362.,236.,87.,322.,202.),
        (-1112.,615.,-85.,666.,434.),(-314.,202.,51.,251.,151.),
        (761.,1649.,-31.,632.,537.),(-104.,-746.,-51.,523.,493.)
    ].into_iter().enumerate(){
        cone(m,vec2(x,z),base,h,r,id)
    }
}

fn cone(m:&mut Mesh,center:Vec2,base:f32,height:f32,radius:f32,id:usize){
    let offset=id as f32*4.937;
    let top=base+height;
    let rock=mat(0x91908a,12,12,7,169);
    let n=if radius>260.{288}else{236};
    let rows=if radius>260.{86}else{73};
    let mut surface=vec![];
    for j in 0..=rows{
        let r=(j as f32/rows as f32).powf(1.29);
        for i in 0..n{
            let a=i as f32/n as f32*TAU;
            let d=vec2(a.cos(),a.sin());
            let q=d*(0.68+1.22*r)+offset;
            let face=fbm(q*4.43);
            let grain=noise(q*44.);
            let radius_noise=0.05*(face-0.38)+0.03*(grain-0.5)+0.32*(noise(q*1.21)-0.51);
            let p=center+d*radius*r*(1.+radius_noise);
            let ravine=(a*(3.+(id%3)as f32)+offset+r*1.576+2.*face+0.184*grain).sin().abs();
            let lava=(1.-smooth(0.024,0.265-r*0.14,ravine))*(1.-smooth(0.62,0.96,r));
            let ridge=(1.-(noise(q*9.37+r)-0.46).abs()*2.).clamp(0.,1.);
            let a=(1.-(r-0.17).max(0.)/0.83).max(0.);
            let cut=smooth(0.106,0.177,r);
            let inner=1.-smooth(0.129,0.177,r);
            let side=a.powf(1.66)-0.029*lava;
            let bumps=face*0.127+0.042*ridge+0.026*grain-0.107;
            let height_at=base+height*(side+bumps);
            let y=mix(top-height*0.088,height_at,cut);
            let flame=inner.max(lava).max((1.-smooth(0.151,0.271,r))*(0.45+face*0.6));
            surface.push((lift(p,y),flame));
        }
    }
    let index=m.verts.len()as u32;
    let at=|i:usize,j:usize|surface[i%n+j*n].0;
    for j in 0..=rows{
        for i in 0..n{
            let tangent=at(i+1,j)-at(i+n-1,j);
            let slope=at(i,(j+1).min(rows))-at(i,j.saturating_sub(1));
            let norm=if j==0{Vec3::Y}else{tangent.cross(slope).normalize_or_zero()};
            let (p,lava)=surface[i+j*n];
            let ao=0.84+0.16*norm.y;
            m.vertex(rock.v(p,norm,vec2(0.,lava),ao));
        }
    }
    for j in 0..rows{
        for i in 0..n{
            let a=index+(j*n+i)as u32;let b=index+(j*n+(i+1)%n)as u32;let u=n as u32;
            m.inds.extend([a,b,a+u,b,b+u,a+u]);
        }
    }
    m.end(SKYLINE,5500.);
}

/// Sample the actual heat field, accounting for the cool margin at water
/// crossings and the paddock. A stable world grid prevents moving highlights.
pub(crate) fn vent_radiance(t:&Track,s:f32,side:f32)->f32{
    let safe=smooth(117.,163.,t.delta(s,0.).abs())*(1.-t.water(s)*1.444).max(0.);
    if safe<=0.001{return 0.}
    let r=t.frame(s);
    let sample=|u:f32|{
        let p=r.pos((t.wall+u)*side,0.).xz();
        lava(p,t.wall+u,t.wall)
    };
    safe*(sample(7.)*0.41+sample(14.)*0.439+sample(22.)*0.286+sample(29.)*0.114).min(1.21)
}
pub(crate) fn heat_lights(t:&Track,s:f32,time:f32)->[glam::Vec4;12]{
    let spacing=t.len/(t.len/23.).round();
    let slice=s/spacing;
    let base=slice.floor()-2.;
    std::array::from_fn(|i|{
        let row=base+(i/2)as f32;
        let side=if i%2==0{-1.}else{1.};
        let ss=row*spacing;
        let r=t.frame(ss);
        let gain=vent_radiance(t,ss,side);
        let fade=1.-smooth(1.95,3.,(row-slice).abs());
        let pulse=(time*6.14+r.p.x*0.41+r.p.z*0.72).sin();
        r.pos((t.wall+11.)*side,6.89+2.64*pulse).extend(gain*fade*(0.91+0.126*pulse))
    })
}
