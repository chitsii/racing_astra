//! Garden terraces grow on fractured, buoyant stone. Place the foliage on
//! the final triangles so the cliff profile and the vegetation meet cleanly.
use super::*;
use crate::track::lift;

pub(super) fn archipelago(t:&Track,m:&mut Mesh,rng:&mut Rng,motion:&mut Vec<Motion>){
    let mut placed:Vec<(Vec2,f32)>=Vec::new();
    let mut add=|p:Vec2,r:f32,y:f32,tower:bool,small:bool| {
        let near=t.nearest(p);
        let gap=p.distance(t.at(near).p.xz());
        let radius=r.min((gap-57.)*0.776);
        if radius<16.||tower&&radius<37.||placed.iter().any(|(q,k)|q.distance(p)<(*k+radius)*0.823){return}
        placed.push((p,radius));
        let c=lift(p,y);
        rock(m,c,radius,tower,small,rng);
        if tower{
            temples::shrine(m,c,radius,rng,motion);
        }else if radius>62.&&rng.chance(0.53){
            temples::observatory(m,c,radius,rng,motion);
        }
        if !small&&radius>37.&&y>357.&&rng.chance(0.69){
            let shore=(t.at(near).p.xz()-p).normalize();
            water(m,c,radius,shore,rng);
        }
    };
    for (x,z,h,r) in [
        (1151.,246.,401.,161.),(906.,-362.,481.,127.),(1059.,-27.,507.,67.),
        (673.,119.,309.,192.),(1838.,190.,561.,123.),(1531.,789.,498.,155.),
        (2027.,1173.,449.,198.),(1126.,1074.,452.,158.),(919.,1823.,454.,149.),
        (479.,1385.,383.,101.),(-454.,1134.,495.,144.),(-914.,716.,531.,132.),
        (-502.,127.,396.,83.),(384.,691.,491.,254.),
    ]{add(vec2(x,z),r,h,true,false);}
    // Distance bands preserve a few quiet patches for the far cloud horizon.
    let seed=Rng(12578095);
    let mut shape=seed;
    let mid=(t.hi+t.lo)*0.5;
    for (i,n) in [103,82,84,78].into_iter().enumerate(){
        for k in 0..n{
            let q=(k as f32+shape.unit())/n as f32;
            let f=t.at(q*t.len);
            let d=if k%2==0{1.}else{-1.};
            let r=shape.range(25.,if i==0{67.}else if i==1{113.}else{229.});
            let p=match i{
                0=>f.pos(d*(r*1.34+shape.range(57.,115.)),0.).xz(),
                1=>f.pos(d*shape.range(271.,581.),0.).xz(),
                2=>mid+Vec2::from_angle(TAU*q)*shape.range(1330.,1899.),
                _=>mid+Vec2::from_angle(TAU*q)*shape.range(1951.,2994.),
            };
            let y=match i{
                0=>f.p.y+shape.range(-129.,81.),
                1=>f.p.y+shape.range(-154.,111.),
                2=>shape.range(156.,584.),_=>shape.range(149.,731.)
            };
            add(p,r,y,i!=0&&i<3&&k%9==0,i>1);
        }
    }
}

fn rock(m:&mut Mesh,c:Vec3,r:f32,tower:bool,far:bool,rng:&mut Rng){
    let h=r*rng.range(1.1,2.23);
    let n=if far{26}else if r>90.{76}else{46};
    let jn=if far{16}else if r>90.{44}else{29};
    let shift=vec2(rng.unit(),rng.unit())*50.;
    let dir=Vec2::from_angle(TAU*rng.unit());
    let start=m.verts.len()as u32;
    let mt=mat(0xc2b9a7,12,9,0,195);
    let phase=TAU*rng.unit();
    for row in 0..=jn{
        let v=row as f32/jn as f32;
        let w=(v/0.802).min(1.);
        let roof=((v-0.802)/0.198).clamp(0.,1.);
        let bore=(1.-roof).powf(0.58);
        for k in 0..n{
            let a=TAU*k as f32/n as f32;
            let radial=Vec2::from_angle(a);
            let bends=radial*2.53+shift;
            let grain=fbm(bends*2.191+v*2.314);
            let wall=fbm(bends*1.17+v*0.63);
            let coarse=noise(bends*0.578);
            let width=0.66+0.182*coarse+0.252*wall+0.116*(grain-0.5);
            let flute=0.044*(17.*a+phase).sin()+0.015*(23.*a+phase*0.717).sin();
            let ledge=0.041*(v*41.+coarse*6.).cos().max(0.)+0.04*((v*6.+0.18*grain).fract()-0.45);
            let q=if row==0{0.001}else{((0.183+0.825*w.powf(0.81))*(width+ledge+flute)+0.094*(grain-0.5))*bore};
            let xz=radial*q*r+dir*r*0.182*(1.-v);
            let cap=smooth(0.79,0.89,v);
            let crown=if tower{smooth(0.46,0.93,bore)}else{1.};
            let y= -h*(1.-w)*(1.+0.31*(wall-0.52)+0.157*(grain-0.43))-0.133*r*(1.-cap)
                +cap*r*crown*((coarse-0.45)*0.137+0.076*(grain-0.47)-0.087*bore*bore);
            let p=c+lift(xz,y);
            m.vertex(mt.v(p,Vec3::Y,xz,(0.54+0.39*w+0.16*(grain-0.51)).min(1.)));
        }
    }
    let index=|i:usize,j:usize|start+(i%n+j*n)as u32;
    for j in 0..=jn{
        for i in 0..n{
            let at=|u,v|m.verts[index(u,v)as usize].pos;
            let az=at(i+1,j)-at(i+n-1,j);
            let up=at(i,(j+1).min(jn))-at(i,j.saturating_sub(1));
            let norm=if j==jn{Vec3::Y}else{up.cross(az).normalize_or_zero()};
            m.verts[index(i,j)as usize].norm=norm;
            if j<jn{
                let [a,b,c,d]=[index(i,j),index(i+1,j),index(i+1,j+1),index(i,j+1)];
                m.inds.extend([a,d,b,d,c,b]);
            }
        }
    }
    if !far&&r>36.{
        let axis=Vec3::Y;
        for _ in 0..(r*0.385)as usize{
            let a=rng.unit()*TAU;
            let v=Vec2::from_angle(a);
            let foot=c+lift(v*r*rng.range(0.41,0.71),-h*rng.range(0.12,0.34));
            let end=foot+lift(dir*rng.range(-6.,7.),-rng.range(0.19,0.71)*h);
            m.frustum(end,foot,r*0.014,rng.range(0.045,0.114)*r,mt,6);
            if rng.chance(0.235){
                m.frustum(end-axis*3.7,end,0.,r*0.014,led(0x55b5ee,2),6);
            }
        }
    }
    m.end(LAND,if far{4210.}else{3116.});
    if far{return}
    for _ in 0..(r*3.16)as usize{
        let i=rng.next()as usize%n;
        let j=jn-1-rng.next()as usize%(jn/4);
        let v=m.verts[index(i,j)as usize];
        if v.norm.y<0.25||tower&&v.pos.xz().distance(c.xz())<r*0.52{continue;}
        let tall=rng.chance(0.61);
        let size=if tall{rng.range(7.2,16.5)}else{rng.range(2.6,5.1)};
        let kind=if tall{rng.pick(&[0,1,2,2,5])}else{8};
        let col=if kind==5{rng.pick(&[0xffe6ff,0xf7cdf8,0xefbfff])}else{rng.pick(&[0xdeb874,0xc4da8e,0xe7e49e,0xced682])};
        land::tree(m,v.pos-Vec3::Y*(size*0.138),size,rng.unit()*TAU,kind,col,false);
    }
    m.end(FLORA,1290.);
}

fn water(m:&mut Mesh,c:Vec3,r:f32,dir:Vec2,rng:&mut Rng){
    let mut width=r*0.063;
    for strand in 0..3{
        let offset=width*strand as f32*if strand==2{-3.71}else{2.73};
        let origin=c+lift(dir*r*0.7+dir.perp()*offset,-r*0.031);
        let fall=(c.y-123.).max(146.);
        let sample=|t:f32,k:f32|{
            let speed=t*t;
            let outward=r*(0.42*(1.-(-7.*t).exp())+0.051*t);
            let wander=2.26*t*(t*10.).sin();
            let spread=1.+0.44*(t*TAU).sin()+2.21*t*t;
            origin+lift(dir*outward+dir.perp()*(width*k*spread+wander),-fall*speed)
        };
        let mt=mat(0xffffff,52,strand,0,64);
        for i in 0..39{
            let v=|j:usize,side:f32|{
                let t=j as f32/39.;
                mt.v(sample(t,side),lift(dir,0.),vec2(side,t),1.)
            };
            m.four([v(i,-1.),v(i,1.),v(i+1,1.),v(i+1,-1.)]);
        }
        width*=rng.range(0.4,0.61);
    }
    m.end(DETAIL,1710.);
}
