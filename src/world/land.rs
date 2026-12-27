use super::*;
use crate::track::lift;
const SIZE:f32=3.6;
const W:usize=672;
const H:usize=448;
const L:usize=W*H;
pub(super) struct Ground{
    y:Vec<f32>, origin:Vec2,sd:Vec<f32>,station:Vec<f32>,
}
impl Ground{
    fn pos(&self,i:usize)->Vec2{self.origin+vec2((i%W)as f32,(i/W)as f32)*SIZE}
    fn at(&self,p:Vec2)->usize{
        let v=((p-self.origin)/SIZE).round().as_ivec2();
        v.x.clamp(0,W as i32-1)as usize+W*v.y.clamp(0,H as i32-1)as usize
    }
    pub(super) fn height(&self,p:Vec2)->f32{
        let v=((p-self.origin)/SIZE).clamp(Vec2::ZERO,vec2((W-2)as f32,(H-2)as f32));
        let i=(v.x as usize)+W*v.y as usize;
        let f=v.fract();
        let h=|j:usize|mix(self.y[j],self.y[j+1],f.x);
        mix(h(i),h(i+W),f.y)
    }
    pub(super) fn distance(&self,p:Vec2)->f32{self.sd[self.at(p)].abs()}
    pub(super) fn make(t:&Track,m:&mut Mesh,rng:&mut Rng)->Self{
        let center=(t.lo+t.hi)*0.5;
        let origin=center-vec2(W as f32,H as f32)*SIZE*0.5;
        let mut out=Self{y:vec![0.;L],origin,sd:vec![f32::INFINITY;L],station:vec![0.;L]};
        let mut seed=vec![usize::MAX;L];
        for (k,r) in t.points.iter().enumerate(){seed[out.at(r.p.xz())]=k}
        // Two raster sweeps populate the nearest road data, then refine the index.
        for reverse in [false,true,false,true]{
            for j in 0..L{
                let i=if reverse{L-1-j}else{j};let p=out.pos(i);
                let mut best=f32::MAX;let mut pick=usize::MAX;
                for k in [0,1,W-1,W,W+1]{
                    let a=if reverse{i.wrapping_add(k)}else{i.wrapping_sub(k)};
                    if a>=L||seed[a]==usize::MAX{continue}
                    let d=t.points[seed[a]].p.xz().distance_squared(p);
                    if d<best{best=d;pick=seed[a];}
                }
                seed[i]=pick;
            }
        }
        let direction=if t.reverse{-1.}else{1.};
        for (i,&seed) in seed.iter().enumerate() {
            let p=out.pos(i);
            let (s,d)=t.project(p,seed as f32*t.step);
            let mid=t.frame(s);
            let dist=(mid.p.xz()-p).length();
            let inside=d*direction>0.;
            out.sd[i]=if inside{dist}else{-dist};
            out.station[i]=s;
            let edge=mid.pos(d.clamp(-t.wall,t.wall),0.).y;
            let ground=edge-0.41;
            let v=(dist-t.wall).max(0.);
            let a=noise(p*0.009);
            let b=fbm(p*0.016+41.);
            let w=noise(p*0.003+127.);
            let f=t.fraction(s);
            let coast=smooth(0.33,0.79,a*0.42+w*0.73);
            let hill=match t.id{
                0=>if inside{
                    mix(ground,9.+101.*(b*0.75+w*0.62-0.22).max(0.02)*(0.53+coast),smooth(1.,117.,v))
                        +smooth(2.,28.,v)*(b-0.32)*29.*coast
                }else{
                    mix(ground,-9.+(b-0.5)*10.,smooth(1.,26.+coast*113.,v))+smooth(3.,42.,v)*(b-0.4)*22.*coast
                },
                1=>{
                    let target=if inside{58.+(w+0.12)*135.*b}else{57.+(w+0.45)*154.*b};
                    mix(ground,target,smooth(0.,103.,v))+
                        (b-0.38)*34.*smooth(2.,30.,v)+coast*22.*smooth(4.,20.,v)
                },
                3=>{
                    let spires=smooth(0.658,0.79,0.74*a+0.34*w+0.16*(b-0.49));
                    let stratum=(b*89.+w*48.).max(0.);
                    let ledge=stratum-(stratum*0.45).sin()*1.95;
                    let basin=32.+(b-0.44)*34.+spires*(ledge*0.37+19.);
                    let high_wall=smooth(0.092,0.181,f)*(1.-smooth(0.229,0.361,f))+smooth(0.41,0.56,f)*(1.-smooth(0.58,0.634,f));
                    let high_wall=high_wall*if inside{1.}else{0.38};
                    let cliff=(high_wall*0.77+0.29*spires)*(56.+104.*(b-0.44));
                    mix(ground,basin,smooth(10.,157.,v))+cliff*smooth(3.,59.,v)*(1.-smooth(75.,173.,v))+(b-0.47)*12.*smooth(1.,12.,v)
                }
                4=>{
                    let ridge=83.+b*88.+(1.-(a*2.-1.).abs())*117.*(w+0.24);
                    let drift=coast*21.+(b-0.51)*32.;
                    mix(ground,ridge,smooth(4.,159.,v))+drift*smooth(1.,30.,v)
                }
                5=>mix(ground,4.72,smooth(1.,34.,v)),
                crate::track::CALDERA=>{
                    // A chain of ridges with a straight channel at the bottom of
                    // each ravine. Keep the lip on a dry shelf above the lava.
                    let water=t.water(s);
                    let flat=smooth(0.1,0.47,water);
                    let ridge=(1.-(b*2.-1.).abs()).powf(1.8);
                    let fold=noise(p*0.005+51.);
                    let far=21.+b*(61.+82.*w)+110.*fold*ridge;
                    let slab=smooth(0.25,0.65,a*0.61+fold*0.46);
                    let peak=6.+slab*(41.+34.*ridge);
                    let shelf=if inside{smooth(0.36,0.79,w)}else{smooth(0.43,0.76,a)};
                    let raise=smooth(1.3,49.,v)*(shelf*peak-(1.-shelf)*35.)*(1.-smooth(52.,160.,v));
                    let grit=smooth(0.8,21.,v)*(b-0.44)*31.;
                    let cut=(1.-smooth(5.,26.,v))*smooth(1.,7.,v);
                    let spill=stunt::caldera::lava(p,dist,t.wall);
                    let slope=mix(ground,far,smooth(26.,162.,v))+raise+grit-2.3*cut-spill*3.;
                    mix(slope,ground-0.93-0.15*a,flat*(1.-smooth(9.,48.,v)))
                }
                crate::track::WILDFIRE=>{
                    let water=t.water(s);
                    let crease=(0.52-b).abs()*2.;
                    let bluffs=1.-smooth(0.07,0.34,crease);
                    let high=smooth(0.26,0.77,w+0.13*a);
                    let crags=1.-smooth(0.34,0.61,f)+smooth(0.72,0.98,f);
                    let valley=(1.-0.76*water)*(0.391+0.709*crags);
                    let distant=14.+(105.*w+36.*a)*(0.54+high*b*0.78)+bluffs*high*33.;
                    let close=(b-0.4)*18.+valley*high*(12.+61.*bluffs)*smooth(9.,51.,v);
                    let hillside=mix(ground,distant,smooth(17.,134.,v))+close*smooth(1.,18.,v);
                    let bank=mix(hillside,ground-0.63-0.15*a,(1.-smooth(4.,40.,v))*water);
                    bank+smooth(139.,379.,v)*b*71.
                },
                _=>{
                    let water=if inside{182.}else{72.+163.*a};
                    mix(ground.min(10.72),-6.,smooth(water-25.,water,v))
                }
            };
            let delta_min=if t.id==4{78.}else{55.};
            let mut val=hill;
            if t.bridge(s){
                let base=match t.id{
                    1|4=>(ground-delta_min+38.*(b-0.5)).max(5.),
                    3=>8.+17.*b,
                    5=>4.72,
                    _=>-8.,
                };
                val=mix(hill,base,1.-smooth(57.,217.,dist));
            }
            if t.tunnel(s){val=mix(val,if t.id==5{4.72}else{ground-2.},1.-smooth(17.,65.,dist))}
            let edgefade=if t.id==crate::track::CALDERA{
                smooth(702.,803.,(p-center).abs().y).max(smooth(1047.,1206.,(p-center).abs().x))
            }else{smooth(622.,792.,(p-center).abs().y).max(smooth(980.,1180.,(p-center).abs().x))};

            val=mix(val,-16.,edgefade);
            out.y[i]=val;
        }
        let original=out.y.clone();
        let mut temp=original.clone();
        for _ in 0..16{
            for i in W+1..L-W-1{
                let avg=(out.y[i-W]+out.y[i+W]+out.y[i+1]+out.y[i-1])*0.25;
                let dist=out.sd[i].abs();
                temp[i]=mix(out.y[i],avg,smooth(6.,22.,dist)*0.95);
            }
            std::mem::swap(&mut out.y,&mut temp);
        }
        for (i,orig) in original.into_iter().enumerate(){
            let d=out.sd[i].abs();let r=t.frame(out.station[i]);
            let influence=smooth(t.wall+2.,t.wall+9.,d);
            let bed=r.pos(out.sd[i]*direction,0.).y-0.32;
            let bridge=t.bridge(out.station[i])||t.id==5&&t.tunnel(out.station[i]);
            let val=out.y[i]+(orig-out.y[i]).clamp(-3.5,3.5)*0.64;
            out.y[i]=mix(if bridge{orig}else{bed},val,influence);
            if !bridge&&d<t.wall+3.{out.y[i]=out.y[i].min(bed);}
        }
        out.draw(t,m);
        mountains(t,m,rng);
        if t.id!=crate::track::CALDERA{out.plant(t,m,rng);}
        out
    }
    fn draw(&self,t:&Track,m:&mut Mesh){
        let mut starts=vec![0u32;L];
        for (i,idx) in starts.iter_mut().enumerate(){
            let p=self.pos(i);let y=self.y[i];
            let grad=vec3(self.y[i.saturating_sub(1)]-self.y[(i+1).min(L-1)],SIZE*2.,
                           self.y[i.saturating_sub(W)]-self.y[(i+W).min(L-1)]);
            let n=grad.normalize();
            let concavity=(self.y[i.saturating_sub(1)]+self.y[(i+1).min(L-1)]+self.y[i.saturating_sub(W)]+self.y[(i+W).min(L-1)])*0.25-y;
            let ao=(0.962-concavity*0.11).clamp(0.47,1.);
            let mat=mat(0xffffff,12,if t.gravel(){10}else{t.id as u8},0,200);
            let heat=if t.id==crate::track::CALDERA{
                let s=self.station[i];
                let dry=(1.-t.water(s)*2.3).max(0.)*smooth(111.,148.,t.delta(s,0.).abs());
                dry*stunt::caldera::lava(p,self.sd[i].abs(),t.wall)
            }else{0.};
            *idx=m.vertex(mat.v(lift(p,y),n,vec2(self.sd[i].abs(),heat),ao));
        }
        // Chunks share vertices to avoid cracks between their boundaries.
        for y in (0..H-1).step_by(22){for x in (0..W-1).step_by(22){
            let idx=y*W+x;
            let mut lo=f32::MAX;let mut hi=f32::MIN;
            let start=m.inds.len()as u32;
            for j in y..(y+22).min(H-1){for k in x..(x+22).min(W-1){
                let pt=j*W+k;
                for s in [pt,pt+1,pt+W,pt+W+1]{lo=lo.min(self.y[s]);hi=hi.max(self.y[s]);}
                let a=starts[pt];let b=a+W as u32;
                m.inds.extend([a,b,b+1,a,b+1,a+1]);
            }}
            if hi< -3.{m.inds.truncate(start as usize);continue}
            let center=lift(self.pos(idx)+Vec2::splat(11.*SIZE),(lo+hi)*0.5);
            m.batches.push(Batch{range:start..m.inds.len()as u32,center,radius:58.+(hi-lo)*0.5,near:0.,far:2350.,kind:LAND,object:0});
        }}
        m.first=m.inds.len()as u32;m.base=m.verts.len();
    }
    fn plant(&self,t:&Track,m:&mut Mesh,rng:&mut Rng){
        let mut trees=Vec::new();
        for _ in 0..crate::track::per_course([40000,84000,7700,0,69000,5000,0,32700,0,0,12810,0,39000,0,0])[t.id]{
            let p=vec2(rng.range(t.lo.x-175.,t.hi.x+175.),rng.range(t.lo.y-190.,t.hi.y+190.));
            let y=self.height(p);let k=self.at(p);let d=self.sd[k].abs();
            if y<4.5||d<t.wall+6.||d>335.{continue}
            let s=self.station[k];
            if t.tunnel(s)||(t.urban()&&t.bridge(s))||t.delta(s,0.).abs()<112.&&d<48.{continue;}
            if t.urban() && d>24.{continue}
            let cluster=noise(p*0.029)*0.55+noise(p*0.0087)*0.55;
            if cluster<crate::track::per_course([0.49,0.32,0.53,1.,0.395,0.53,1.,0.524,1.,1.,0.558,1.,0.442,1.,1.])[t.id]|| self.height(p+Vec2::X*2.)-y>2.6{continue;}
            let mut kind=if t.id==4{rng.pick(&[4,4,5,4,4,5])}else if t.id==1{rng.pick(&[4,5,4,5,4,2,3])}else{rng.pick(&[0,1,2,3,2,0,0])};
            if t.gravel(){
                if t.water(s)>0.02&&d<42.{continue}
                kind=rng.pick(&[2,2,2,1,8,3,8]);
            }
            if t.id==0&&y>36.&&rng.chance(0.42){kind=5;}
            let h=if kind==8{rng.range(2.1,4.91)}else if kind>=4{rng.range(9.,25.)}else{rng.range(4.,12.)};
            let a=rng.range(0.,TAU);
            let color=rng.pick(&[0xf0faef,0xe5f1f7,0xfffcee,0xd3e9e0,0xfefbd4]);
            let color=if t.gravel(){rng.pick(&[0xffc878,0xeac458,0xffe18a,0xecba54,0xd6be8f,0xcea756])}else if t.id==1&&kind<4&&cluster+0.23*noise(p*0.081)>0.661{
                if hash(p.x as i32,p.y as i32)>0.41{0xff4831}else{0xffb22a}
            }else{color};
            if d<t.wall+12. {
                let (s,offset)=t.project(p,s);
                if offset.abs()<t.wall+billboard_width(kind,h)*0.56+0.28||t.tunnel(s){continue}
            }
            trees.push((k/W/16, k%W/16,lift(p,y-h*0.062),h,a,kind,color));
        }
        trees.sort_unstable_by_key(|p|(p.0,p.1));
        for group in trees.chunk_by(|a,b|(a.0,a.1)==(b.0,b.1)){
            for far in [false,true]{
                for &(_,_,p,h,a,k,c) in group{tree(m,p,h,a,k,c,!far)}
                m.end_at(FLORA,if far{128.}else{0.},if far{970.}else{128.},0)
            }
        }
        // Roadside grasses and flowers get much smaller cells and an earlier cutoff.
        for i in 0..(t.len/38.).ceil()as i32 {
            for _ in 0..if t.urban()||t.id==4{22}else if t.id==3{69}else{214}{
                let s=i as f32*38.+rng.range(0.,38.);
                if t.bridge(s)||t.tunnel(s)||t.delta(s,0.).abs()<85.{continue}
                let d=rng.pick(&[-1.,1.])*(t.wall+rng.range(0.7,10.));
                let r=t.at(s);
                let mut p=r.pos(d,0.);
                if noise(p.xz()*0.46)<0.26||t.water(s)>0.26{continue}
                p.y=self.height(p.xz())-0.03;
                let h=rng.range(0.14,0.76);
                let k=if (t.id==3||t.gravel())&&rng.chance(0.3){7}else if rng.chance(0.13){8}else{6};
                let c=if t.id==3||t.gravel(){rng.pick(&[0xffc256,0xedc588,0xdcbc73,0xfdab40])}else{rng.pick(&[0xecffcb,0xfffae8,0xffdf94,0xd5ed91])};
                tree(m,p,h,rng.range(0.,TAU),k,c,false)
            }
            m.end(SMALL,106.);
        }
    }
}
fn billboard_width(kind:usize,h:f32)->f32{
    [0.972,1.253,0.956,1.273,0.35,0.414,1.335,6.628,0.506][kind]*h
}
pub(super) fn tree(m:&mut Mesh,pos:Vec3,h:f32,a:f32,kind:usize,c:u32,layers:bool){
    let width=billboard_width(kind,h);
    let top=Vec3::Y*h;
    for k in 0..2{
        let (sn,cs)=(a+k as f32*TAU*0.25).sin_cos();let right=vec3(cs,0.,-sn)*width;
        let normal=vec3(sn,0.,cs);
        let draw=|m:&mut Mesh,plane:i32| {
            let depth=[0.,-0.229,0.,0.229][plane as usize];
            let p=pos+normal*(depth*width);
            let tex=(kind*6+k*3)as u8;
            let mat=mat(c,14,tex,plane as u8,213);
            let q=right*0.5;
            m.face([p-q+top,p+q+top,p+q,p-q],normal,mat,1.,1.);
        };
        if layers{for j in 1..4{draw(m,j)}}else{draw(m,0)}
    }
}
pub(super) fn mountains(t:&Track,m:&mut Mesh,rng:&mut Rng){
    let center=(t.lo+t.hi)*0.5;
    for ring in 0..3{
        let dist=if t.id==crate::track::TYPHOON{[3690.,5550.,7860.][ring]}else{[2070.,3920.,7400.][ring]};
        let peaks=[248.,660.,1470.][ring]*crate::track::per_course([0.87,1.28,0.62,1.24,2.12,0.78,1.21,1.63,0.92,1.59,1.8,1.21,1.79,0.607,1.2])[t.id];
        for sector in 0..24{
            let base=m.verts.len()as u32;
            let w=71;let h=60;
            for j in 0..h{for i in 0..w{
                let x=sector as f32+i as f32/(w-1)as f32;
                let a=x/24.*TAU;
                let dir=vec2(a.cos(),a.sin());
                let u=j as f32/(h-1)as f32;
                let scallop=fbm(dir*3.5+ring as f32*15.);
                let group=if matches!(t.id,1|3|4|7|10){1.}else{smooth(0.28,0.71,scallop+0.42*dir.y+0.04*ring as f32)};
                let f=dir*(dist*(0.74+0.73*u+0.31*(0.5-scallop)));
                let r=fbm(f/dist*4.76+ring as f32*19.3);
                let summit=(0.5+0.22*(scallop-0.44)+0.33*(r-0.5)).clamp(0.25,0.75);
                let base=if u<summit{u/summit}else{(1.-u)/(1.-summit)};
                let spine=base.powf(0.8)*(0.93+0.28*(r-0.45));
                let ridge=(1.-(r*2.-1.).abs()).powf(1.63);
                let mut y=(group*peaks*(spine*(0.49+ridge*0.36+(r-0.4)*0.72))*(0.41+scallop)-31.).max(-68.);
                if t.id==3{
                    let mesa=0.27+0.45*scallop+0.1*r;
                    let top=peaks*(0.21+0.69*mesa);
                    y=mix(y*0.59,top+12.*r,smooth(0.48,0.81,y/top));
                }
                let p=lift(f+center,if j==0||j==h-1{-38.}else{y});
                m.vertex(mat(0xeaf5fd,12,6,0,198).v(p,Vec3::Y,vec2(1000.,ring as f32),rng.range(0.75,1.)));
            }}
            for j in 0..h-1{for i in 0..w-1{
                let k=base+j*w+i;
                m.inds.extend([k,k+1,k+w,k+w,k+1,k+w+1]);
                let a=m.verts[k as usize].pos;
                let b=m.verts[(k+1)as usize].pos;
                let c=m.verts[(k+w)as usize].pos;
                let ix=k as usize;
                let left=if i>0{m.verts[ix-1].pos}else{a};
                let low=if j>0{m.verts[ix-w as usize].pos}else{a};
                m.verts[ix].norm=(b-left).cross(c-low).normalize_or_zero();
            }}
            m.end(SKYLINE,17000.);
        }
    }
}
