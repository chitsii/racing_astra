//! An eroded gorge generated with the actual path of both decks as a
//! clearance constraint. A signed topography mask makes a reflecting pool
//! in front of each waterfall, a high rim above it and a forest behind it.
use super::*;
use crate::track::lift;
const STEP:f32=6.5;
const W:usize=640;
const H:usize=528;
const NW:Vec2=Vec2::new(-1750.,-731.);
const COUNT:usize=(W+1)*(H+1);
fn idx(i:usize,j:usize)->usize{i+j*(W+1)}
fn planar(i:usize,j:usize)->Vec2{NW+vec2(i as f32,j as f32)*STEP}

pub(super) struct Basin{
    height:Vec<f32>,
    road:Vec<f32>,
}
impl Basin{
    pub(super) fn new(t:&Track)->Self{
        let mut road=vec![310f32*310.;COUNT];
        let mut height=vec![-34.;COUNT];
        let mut path_y=vec![64f32;COUNT];
        for i in (0..t.points.len()).step_by(5){
            let s=i as f32*t.step;
            let lanes=if t.fork_at(s).is_some(){&[-1.,1.][..]}else{&[0.][..]};
            for &side in lanes{
                let r=t.frame_at(s,side);
                let p=r.pos(t.wall*0.5*side,0.);
                let mid=((p.xz()-NW)/STEP).round().as_ivec2();
                for z in -48..=48{
                    let j=(mid.y+z) as usize;
                    for x in -48..=48{
                        let i=(mid.x+x) as usize;
                        let h=idx(i,j);
                        let d=planar(i,j).distance_squared(p.xz());
                        if d<road[h]{road[h]=d;path_y[h]=p.y;}
                    }
                }
            }
        }
        for j in 0..=H{for i in 0..=W{
            let p=planar(i,j);
            let k=idx(i,j);
            let d=road[k].sqrt();
            road[k]=d;
            let broad=fbm(p*0.00286+17.);
            let outcrop=fbm(p*0.00754);
            let crag=fbm(p*0.0229+vec2(13.,-7.));
            let strata=noise(p*0.013+6.);
            let core=62.+294.*smooth(0.31,0.76,broad)+108.*(outcrop-0.48);
            let basin=74.+121.*smooth(0.32,0.64,noise(p*0.00308+12.));
            let shelf=smooth(basin-39.,basin+22.,d+62.*(crag-0.51)+63.*(outcrop-0.41));
            let wall=smooth(basin*0.61,basin*1.28,d+(strata-0.5)*45.);
            let cliffs=(core+119.*(crag-0.52))*shelf*0.76+wall*(core*0.197+44.*strata);
            let channel= -32.+38.*smooth(31.,89.,d)+51.*(outcrop-0.5);
            let shoulder=smooth(21.,78.,d+52.*(crag-0.5)+33.*(strata-0.47))*smooth(0.43,0.64,broad);
            let ledge=shoulder*(path_y[k]*0.72+33.*outcrop+68.*(crag-0.51));
            let mut y=channel+cliffs.max(ledge);
            for &f in &FALLS{
                let pos=p-f.p;
                if pos.length_squared()>(f.span+422.).powi(2){continue}
                let x=f.heading().perp().dot(pos).abs();
                let z=f.heading().dot(pos);
                let side=1.-smooth(f.span*0.45+17.,f.span*0.72+67.,x+55.*(strata-0.57));
                let top=smooth(-217.,-66.,z)*(1.-smooth(-36.,-7.,z+15.*(outcrop-0.49)));
                let cradle=1.-smooth(f.span*0.5+6.,f.span*0.83+39.,x);
                let bowl=cradle*smooth(-12.,3.,z)*(1.-smooth(f.throw_()+34.,f.throw_()+102.,z));
                let h=f.height-9.+57.*(crag-0.49)+33.*(strata-0.5)+98.*smooth(42.,154.,-z);
                y=y.max(mix(-17.,h,top*side));
                let keep=cradle*smooth(-91.,-37.,z);
                y=mix(y,y.min(f.height-17.-14.*outcrop),keep);
                y=mix(y,-33.,bowl);
            }
            let flood=y+3.7*(strata-0.48);
            let horizontal=flood-3.5*(0.5+0.5*(flood*0.465).sin());
            let inset=d+31.*(outcrop-0.59)+42.*(crag-0.5);
            let safe=mix(path_y[k]-15.,572.,smooth(36.,164.,inset));
            let channel_rim=smooth(14.,124.,d+(strata-0.58)*52.);
            let base=mix(path_y[k]*0.58,452.,channel_rim);
            let horizontal=base*(horizontal/base).tanh()+8.*smooth(17.,39.,d)*(crag-0.55);
            height[k]=mix(-28.,horizontal.min(safe),smooth(0.,5.,i.min(W-i).min(j.min(H-j))as f32));
        }}
        Self{height,road}
    }
    fn sample(&self,p:Vec2,values:&[f32])->f32{
        let q=((p-NW)/STEP).clamp(Vec2::ZERO,vec2(W as f32-0.001,H as f32-0.001));
        let (i,j)=(q.x as usize,q.y as usize);
        let blend=|j|mix(values[idx(i,j)],values[idx(i+1,j)],q.x.fract());
        mix(blend(j),blend(j+1),q.y.fract())
    }
    pub(super) fn level(&self,p:Vec2)->f32{self.sample(p,&self.height)}
    pub(super) fn distance(&self,p:Vec2)->f32{self.sample(p,&self.road)}
    pub(super) fn build(&self,m:&mut Mesh,rng:&mut Rng){
        let surface=mat(0xffffff,12,15,0,213);
        let y=|i:usize,j:usize|self.height[idx(i,j)];
        const BLOCK:usize=16;
        for j0 in (0..H).step_by(BLOCK){
            for i0 in (0..W).step_by(BLOCK){
                let mut max=-99f32;let mut near=310f32;
                for z in 0..=BLOCK{for x in 0..=BLOCK{
                    let i=i0+x;
                    let j=j0+z;
                    max=max.max(y(i,j));
                    near=near.min(self.road[idx(i,j)]);
                }}
                if max< -3.5{continue}
                let base=m.verts.len() as u32;
                let step=1;
                let width=(BLOCK/step+1)as u32;
                for z in (0..=BLOCK).step_by(step){
                    for x in (0..=BLOCK).step_by(step){
                        let i=i0+x;let j=j0+z;let p=planar(i,j);let h=y(i,j);
                        let v=lift(p,h);
                        let a=y((i+1).min(W),j);
                        let b=y(i.saturating_sub(1),j);
                        let c=y(i,(j+1).min(H));
                        let d=y(i,j.saturating_sub(1));
                        let n=vec3(b-a,STEP*2.,d-c).normalize();
                        let ao=(0.84+0.029*(h-(a+b+c+d)*0.25)+0.142*n.y).clamp(0.41,1.);
                        let k=m.verts.len()as u32;
                        m.vertex(surface.v(v,n,p*0.1,ao));
                        if x!=0&&z!=0{m.inds.extend([k-width-1,k-1,k,k,k-width,k-width-1]);}
                    }
                }
                debug_assert_eq!(m.verts.len()as u32,base+width*width);
                m.end(LAND,3950.);
                let n=if near>252.{34}else{103};
                for l in 0..n{
                    let p=planar(i0,j0)+vec2(rng.unit(),rng.unit())*(BLOCK as f32*STEP);
                    let h=self.level(p);let range=self.distance(p);
                    if h<1.33||range<25.{continue}
                    let steep=(self.level(p+Vec2::Y*2.)-h).abs().max((self.level(p+Vec2::X*2.)-h).abs());
                    let thick=noise(p*0.032+6.)*0.6+noise(p*0.012)*0.4;
                    if thick<0.374||steep>13.6{continue}
                    let shrub=steep>4.7||l%5==1;
                    let kind=if shrub{rng.pick(&[8,2])}else{rng.pick(&[0,1,2,2,0])};
                    let size=if shrub{rng.range(4.7,10.7)}else{rng.range(9.7,23.7)};
                    let col=rng.pick(&[0xd6fa89,0xb6f99d,0xabe6bc,0x96cec0,0x84d293,0xc4ed80,0xe5ff9a]);
                    let root=lift(p,h-size*if shrub{0.34}else{0.21});
                    land::tree(m,root,size,rng.unit()*TAU,kind,col,range<77.);
                }
                m.end(FLORA,if near>250.{1470.}else{1100.});
            }
        }
    }
}
