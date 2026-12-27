use super::*;
mod weather;
mod waterfalls;
mod squall;
mod rush;
mod cinders;
mod gates;
mod special;
mod breakline;
mod action;
use crate::{camera,car::{Car,GRID},game::{View,Game,Screen},track::Track};
use bytemuck::{Pod,Zeroable};
use glam::{Vec3,Vec4,vec3,vec4};
use std::collections::VecDeque;
const LIMIT:usize=144_000;
#[repr(C)]
#[derive(Clone,Copy,Pod,Zeroable)]
struct V{pos:Vec3,col:[f32;4],local:[f32;2],kind:u32}
#[derive(Clone,Copy)]
struct Particle{
    p:Vec3,v:Vec3,tint:Vec3,life:f32,age:f32,scale:f32,kind:u32,ground:Vec3,normal:Vec3,
}
struct Mark{edge:[Vec3;4],t:f32,strength:f32}
pub struct Effects{
    pipe:RenderPipeline,group:BindGroup,vb:Buffer,
    v:Vec<V>,particles:Vec<Particle>,marks:VecDeque<Mark>,
    paths:[VecDeque<rush::Trace>;GRID],
    old:[Car;GRID],seed:u32,time:f32,acc:f32,track:usize,
    eye:Vec3,right:Vec3,up:Vec3,forward:Vec3,velocity:Vec3,
    active:bool,party:bool,
}
impl Effects{
    pub fn new(g:&Gpu)->Result<Self>{
        let d=&g.device;
        let code=module(d,&["effects"])?;
        let pipe=d.create_render_pipeline(&RenderPipelineDescriptor{
            label:Some("Road effects and particles"),layout:None,
            vertex:VertexState{module:&code,entry_point:Some("vs"),compilation_options:Default::default(),
                buffers:&[VertexBufferLayout{array_stride:size_of::<V>()as u64,step_mode:VertexStepMode::Vertex,
                    attributes:&vertex_attr_array![0=>Float32x3,1=>Float32x4,2=>Float32x2,3=>Uint32]}]},
            fragment:Some(FragmentState{module:&code,entry_point:Some("fs"),compilation_options:Default::default(),targets:&[
                Some(ColorTargetState{format:HDR,blend:Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask:ColorWrites::RED|ColorWrites::GREEN|ColorWrites::BLUE})]}),
            primitive:PrimitiveState{cull_mode:None,..Default::default()},
            depth_stencil:Some(DepthStencilState{format:TextureFormat::Depth32Float,depth_write_enabled:false,
                depth_compare:CompareFunction::GreaterEqual,stencil:Default::default(),
                bias:DepthBiasState{constant:1,slope_scale:0.45,clamp:0.}}),
            multisample:Default::default(),multiview:None,cache:None
        });
        let group=d.create_bind_group(&BindGroupDescriptor{label:None,layout:&pipe.get_bind_group_layout(0),
            entries:&[BindGroupEntry{binding:0,resource:g.globals.as_entire_binding()}]});
        let vb=d.create_buffer(&BufferDescriptor{label:Some("FX stream"),size:(LIMIT*size_of::<V>())as u64,mapped_at_creation:false,
            usage:BufferUsages::VERTEX|BufferUsages::COPY_DST});
        Ok(Self{pipe,group,vb,v:Vec::with_capacity(24000),particles:vec![],marks:VecDeque::new(),paths:Default::default(),old:[Car::new(0,0);GRID],
            seed:314159,time:-1.,track:99,eye:Vec3::ZERO,right:Vec3::Z,up:Vec3::Y,forward:Vec3::X,velocity:Vec3::ZERO,acc:0.,active:false,party:false})
    }
    fn rand(&mut self)->f32{
        let mut n=self.seed;n^=n<<13;n^=n>>17;n^=n<<5;self.seed=n;(n>>8)as f32/16777216.
    }
    fn quad(&mut self,p:[Vec3;4],col:Vec4,kind:u32){
        if self.v.len()>=LIMIT{return}
        for i in [0,1,2,2,3,0]{
            self.v.push(V{pos:p[i],col:col.to_array(),local:[[-1.,-1.],[1.,-1.],[1.,1.],[-1.,1.]][i],kind});
        }
    }
    fn sprite(&mut self,p:Vec3,x:Vec3,y:Vec3,c:Vec4,kind:u32){
        self.quad([p-x-y,p+x-y,p+x+y,p-x+y],c,kind);
    }
    fn streak(&mut self,tail:Vec3,p:Vec3,size:f32,color:Vec4){
        let side=(p-tail).cross(self.eye-p).normalize_or_zero()*size;
        self.quad([tail-side*0.36,p-side,p+side,tail+side*0.36],color,0);
    }
    fn ball(&mut self,p:Vec3,r:f32,c:Vec4){self.sprite(p,self.right*r,self.up*r,c,1);}
    fn sparks(&mut self,t:&Track,c:Car,count:usize){
        let road=t.frame_at(c.s,c.lane);
        let (pos,f,u,z)=camera::basis(t,&c);
        let sign=if c.rail{if c.lane.abs()<t.wall*0.5{c.lane.signum()}else{-c.lane.signum()}}else if (c.touch-c.pos(t)).dot(t.road(c.s,c.lane).dir().perp())>0.{1.}else{-1.};
        let (s,lane)=t.project_from(c.touch,c.s,c.lane);
        let base=t.frame_at(s,c.lane).pos(lane,c.road_height(t));
        let origin=base+u*0.37;
        if origin.distance_squared(pos)>440.{return}
        let energy=(0.36+c.impact*0.83+c.scrape*0.26).min(1.25);
        let tangent=if c.rail{road.f}else{f};
        let side=if c.rail{road.r}else{z};
        let v=c.speed();
        for _ in 0..count{
            let a=self.rand();let b=self.rand();let k=self.rand();let e=self.rand();
            let burst=self.rand();
            let sp=if c.rail{a*14.}else{(a-0.5)*31.};
            let velocity=tangent*(v*(0.31+0.63*e)-b*10.)+side*sign*sp*energy+u*(k*k*13.3-2.46)*energy;
            let life=0.105+0.58*burst;
            let p=origin+tangent*(self.rand()-0.5)*0.49+u*(self.rand()-0.5)*0.27+side*sign*0.11;
            let tint=vec3(1.,0.046+0.39*burst,0.004+k*k*0.112)*(18.+e*57.);
            let scale=0.006+0.022*self.rand().powi(3);
            self.particles.push(Particle{p,v:velocity,tint,life,age:0.,scale,kind:0,ground:base,normal:u});
        }
        self.ball(origin+u*0.1,0.56*energy,vec4(18.,4.2,0.44,energy));
    }
    fn plume(&mut self,src:Vec3,c:Car,dir:Vec3,up:Vec3,density:f32,wet:bool,dust:bool){
        let n=self.rand();let age=self.rand();
        let p=src+up*0.15+dir*(self.rand()-0.5)*0.27;
        let v=up.cross(dir)*c.speed()*(0.23+0.51*age)+up*(1.3+2.3*n)+dir*(self.rand()-0.5)*3.;
        let life=if wet{0.28+0.36*age}else{0.68+0.69*age};
        let color=if wet{vec3(0.52,0.585,0.69)}else if dust&&self.track==crate::track::CALDERA{vec3(0.239,0.211,0.201)}else if dust{vec3(0.55,0.305,0.16)}else{vec3(0.77,0.79,0.84)};
        self.particles.push(Particle{p,v,tint:color,life,age:0.,scale:density,kind:2,ground:Vec3::ZERO,normal:up});
    }
    fn spawn(&mut self,g:&Game,view:&View,dt:f32){
        let t=&g.track;
        let wet=view.p.weather[0]>0.4;
        self.acc+=dt*120.;
        let ticks=(self.acc as usize).min(14);self.acc=self.acc.fract();
        for i in 0..view.n{
            let c=view.cars[i];let old=self.old[i];
            if c.out_tick>0&&view.focus!=i{continue}
            let (p,f,u,r)=camera::basis(t,&c);
            let dist=(self.eye-p).length();
            if dist>148.{continue}
            let v=c.speed();
            let near=(1.-dist/138.).clamp(0.1,1.);
            self.stunt_particles(t,i,&c,&old,near,ticks);
            let strike=(c.hits!=old.hits||c.impact>old.impact+0.14||old.scrape<0.035&&c.scrape>0.59)&&c.scrape>0.065;
            if c.scrape>0.045&&self.particles.len()<5300&&
                (c.rail||!(0..i).any(|k|view.cars[k].touch==c.touch&&view.cars[k].scrape>0.045)){
                let count=(near*((if strike&&c.act.flash>127{308.}else if strike{68.+c.impact*215.}else{0.})+ticks as f32*c.scrape*13.))as usize;
                if count>0{self.sparks(t,c,count);}
            }
            let dry=((c.skid-0.32)*1.45).clamp(0.,1.);
            let spray=wet&&!t.covered(c.s,c.lane)||t.water(c.s)>0.04;
            let dust=!spray&&(t.gravel()||c.lane.abs()>t.half+0.86);
            let intensity=if t.water(c.s)>0.04{0.74*t.water(c.s)}else if dust&&t.gravel(){0.21+0.16*dry}else if dust{0.39}else if spray{(v/60.).min(1.)*0.19}else{dry*0.42};
            if c.arc.land>old.arc.land&&c.arc.impact>0.05{
                let hard=(c.arc.impact*near).min(1.);
                let count=(77.*hard)as i32;
                for k in 0..count{
                    let sign=if k%2==0{1.}else{-1.};
                    let src=p-f*(1.18+self.rand()*0.57)+r*sign*(0.31+self.rand()*0.6)+u*0.09;
                    let velocity=f*(v*(0.25+0.49*self.rand()))+r*sign*(self.rand()*8.)+u*self.rand()*4.5;
                    let life=0.09+0.32*self.rand();
                    let tint=if t.gravel(){vec3(4.,0.43,0.07)}else{vec3(25.,5.,0.12)};
                    self.particles.push(Particle{p:src,v:velocity,tint,life,age:0.,scale:0.009+hard*0.011,kind:0,ground:p,normal:u});
                    if k<12{self.plume(src,c,r*sign,u,0.49*near,spray,dust);}
                }
            }
            if !c.flying()&&t.induction(c.s)<0.076&&v>3.&&self.particles.len()<5600&&ticks>0&&(intensity>0.01||dry>0.085){
                let (op,of,ou,or)=camera::basis(t,&old);
                let l=-c.spec().base*0.5;
                for sign in [-1.,1.]{
                    let src=p+f*l+r*(sign*0.815)+u*0.014;
                    let prev=op+of*l+or*(sign*0.815)+ou*0.014;
                    let far=src.distance(prev);
                    if intensity>0.&&far<11.{
                        let amount=(near*(0.47+intensity*1.16)*ticks as f32+self.rand())as usize;
                        for k in 0..amount{
                            self.plume(prev.lerp(src,(k+1)as f32/amount as f32),c,r,u,intensity*near,spray,dust);
                        }
                    }
                    if dry>0.085&&far<5.&&far>0.015&&!spray&&!dust{
                        let edge=[prev-or*0.15,prev+or*0.15,src+r*0.15,src-r*0.15];
                        self.marks.push_back(Mark{edge,t:self.time,strength:dry});
                    }
                }
            }
        }
        if g.attempt().is_none()&&g.finish_age>0.&&!self.party&&g.field.rank(g.me)==0&&g.event.mode!=crate::race::Mode::Trial{
            self.party=true;
            let c=view.cars[view.focus];
            for i in 0..710{
                let road=t.frame_at(c.s+1.+self.rand()*111.,c.lane);
                let p=road.pos((self.rand()-0.5)*19.,2.+self.rand()*8.);
                let vel=road.u*(1.+self.rand()*8.)+road.r*((self.rand()-0.5)*11.)+road.f*(self.rand()*7.);
                let tint=[vec3(1.,0.085,0.003),vec3(1.,0.62,0.09),vec3(0.11,0.62,1.),Vec3::splat(1.5)][i%4];
                self.particles.push(Particle{p,v:vel,tint,life:3.55,age:0.,scale:1.,kind:5,ground:road.p,normal:road.u});
            }
        }
        while self.marks.front().is_some_and(|m|self.time-m.t>12.||self.marks.len()>4700){self.marks.pop_front();}
    }

    fn advance(&mut self,dt:f32){
        self.particles.retain_mut(|p|{
            p.age+=dt;
            if p.age>=p.life{return false}
            if p.kind!=2{
                p.v.y-=dt*if p.kind==0{24.}else{9.8};
                p.v*=1.-dt*if p.kind==0{0.54}else{0.81};
            }else{p.v*=1.-dt*1.37;}
            p.p+=p.v*dt;
            if p.kind!=2{
                let h=(p.p-p.ground).dot(p.normal);
                if h<0.{
                    p.p-=p.normal*(h-0.019);
                    p.v-=p.normal*(p.normal.dot(p.v).min(0.)*1.47);p.v*=0.81;
                    if p.kind==0{p.life*=0.81;}else{p.life=p.age+0.012;}
                }
            }
            true
        });
    }
    fn draw_particles(&mut self){
        for i in 0..self.particles.len(){
            let a=self.particles[i];let p=a.p;let d=p-self.eye;
            if d.dot(self.forward)<0.12||d.length_squared()>22000.{continue}
            let e=a.age/a.life;
            match a.kind{
                0=>{
                    let movement=a.v-self.velocity;
                    let tail=p-movement*(0.011+0.027*a.scale*33.)*(1.-0.59*e);
                    let w=a.scale*(1.-0.68*e);
                    let power=(1.-e)*(1.-e*0.67);
                    self.streak(tail,p,w,a.tint.extend(power));
                    if d.length_squared()<900.{
                        self.ball(p,w*2.55,a.tint.extend(power*0.81));
                        self.streak(tail,p,w*4.,a.tint.extend(power*0.085));
                    }
                }
                2=>{
                    let r=0.29+1.23*e;
                    let col=a.tint.extend((1.-e).powi(2)*a.scale);
                    self.sprite(p,self.right*r,self.up*r*0.8,col,2);
                }
                _=>{
                    let v=a.v.normalize_or_zero();let w=v.cross(Vec3::Y);
                    let (s,c)=(a.age*13.+p.x).sin_cos();
                    let h=(v*c+v.cross(w)*s)*0.095;
                    self.sprite(p,w*0.041,h,(a.tint*(0.61+(s+0.7).abs())).extend(0.91),5);
                }
            }
        }
    }
    fn exhaust(&mut self,c:&Car,t:&Track){
        let (p,f,u,r)=camera::driver_basis(t,c);
        if p.distance_squared(self.eye)>5800.{return}
        let (x,y,w,z)=[(-2.187,0.243,0.609,0.752),(-2.25,0.254,0.554,0.695),(-2.29,0.254,0.554,0.695),
            (-2.189,0.219,0.091,0.),(-2.505,0.438,0.181,0.),(-2.373,0.211,0.602,0.743)][c.model];
        let thrust=c.nitro();
        let burn=if c.shift>0.049&&c.rpm>4200.&&c.gas>0.75{(c.shift*8.3).min(1.)}else{0.};
        if thrust<0.045&&burn<0.065{return}
        for s in [-1.,1.]{
            for z in [w,z]{
                if z==0.{continue}
                let src=p+f*x+r*(s*z)+u*y;
                let color=if burn>0.15{vec3(36.,5.,0.45)}
                    else if c.arc.overdrive{vec3(0.92,7.9,20.)}
                    else if c.drift.release>0.12{match c.drift.awarded{1=>vec3(0.21,6.,22.),2=>vec3(0.096,17.,8.),_=>vec3(19.,6.2,0.12)}}
                    else if c.arc.flux_drive(t)>0.01{vec3(3.14,9.51,21.)}
                    else if c.arc.slingshot>0.38{vec3(0.28,15.,8.)}
                    else if c.arc.pad>0.2{vec3(0.37,4.53,22.)}
                    else{vec3(1.13,3.76,21.)};
                let e=thrust.max(burn);
                let pulse=(self.time*87.+s*1.3+z*11.).sin();
                let flash=c.arc.tap*2.55;
                let len=(0.36+pulse*0.079+flash*0.55+thrust*if t.extreme(){1.39}else{0.88})*e;
                self.ball(src-f*0.069,0.22*e,color.extend(0.58*e));
                let tail=src-f*len+u*(0.01*pulse+0.032)*len;
                let side=(src-tail).cross(self.eye-src).normalize_or_zero()*(0.109+e*0.042);
                self.quad([tail-side*0.57,src-side,src+side,tail+side*0.57],color.extend(e*1.15),10);
                self.streak(tail,src,0.229,color.extend(0.124*e));
                let point=src-f*0.22;
                self.ball(point,0.389*e,color.extend(0.099*e));
                if c.arc.overdrive&&thrust>0.56{
                    self.sprite(point,self.right*(0.65+flash*0.36),self.up*0.048,vec4(0.49,1.29,4.,0.65*e),1);
                }
            }
        }
    }
    fn line(&mut self,t:&Track,c:&Car,rain:f32){
        let start=(c.s/5.5).ceil()*5.5;
        for i in 0..32{
            let s=start+i as f32*5.5;let d=s-c.s;
            let fade=((d-7.)/14.).clamp(0.,1.)*((163.-d)/51.).clamp(0.,1.);
            if fade<0.001{continue}
            if t.aerial()&&t.jump(s).is_some(){continue}
            let pick=c.split_target(t,8.+c.speed()*0.54,Some(c.steer_cmd)).map_or(c.lane,|p|p.0);
            
            let limit=t.approach(s,pick)*(c.spec().mu/1.318*(1.-0.134*rain)).sqrt();
            let margin=(c.speed()+2.8-d*0.010)-limit*0.943;
            let color=if margin>1.5{vec3(2.25,0.036,0.008)}
                else if margin> -4.2{vec3(1.75,0.67,0.028)}else{vec3(0.023,0.85,1.35)};
            let warn=if margin> -4.2{0.94}else{0.52};
            let half=if margin>1.5{0.91}else{0.76};
            let near=guide_frame(t,s-1.64,pick);
            let far=guide_frame(t,s+1.64,pick);
            self.quad([near.pos(near.line-half,0.034),near.pos(near.line+half,0.034),
                far.pos(far.line+half,0.034),far.pos(far.line-half,0.034)],color.extend(fade*warn),3);
        }
    }
    pub fn prepare(&mut self,q:&Queue,g:&Game,view:&View){
        self.v.clear();
        let active=g.inspecting()||g.in_race&&!matches!(g.screen,Screen::Loading|Screen::Results|Screen::Match|Screen::FlightGuide);
        if !active{self.active=false;return}
        let dt=view.p.time-self.time;
        let cut=!self.active||dt<0.||dt>0.28||self.track!=g.track.id||g.snap&&g.is_replay();
        self.active=true;
        self.time=view.p.time;self.track=g.track.id;
        self.eye=camera::eye(&view.p);
        (self.forward,self.up,self.right)=view.p.axes();
        let c=view.cars[view.focus];
        self.velocity=camera::velocity(&g.track,&c);
        if g.inspecting(){
            self.active=false;
            self.exhaust(&c,&g.track);
            if !self.v.is_empty(){q.write_buffer(&self.vb,0,bytemuck::cast_slice(&self.v));}
            return
        }
        if cut{
            self.marks.clear();self.particles.clear();self.old=view.cars;self.party=false;
            for path in &mut self.paths{path.clear();}
        }else if dt>0. {
            self.advance(dt.min(0.095));
            self.spawn(g,view,dt);self.old=view.cars;
        }
        for i in 0..self.marks.len(){
            let m=&self.marks[i];
            let alpha=(1.-(self.time-m.t)/12.)*m.strength*0.69;
            self.quad(m.edge,vec4(0.007,0.008,0.01,alpha),4);
        }
        if let Some(m)=g.event.mission(){
            self.signals(&g.track,m,view);
        }
        if g.profile.line&&g.driving_cues()&&!g.lookback&&g.event.mission().is_none_or(|m|!matches!(m.kind,crate::challenge::Kind::Slalom|crate::challenge::Kind::Speed)){
            self.line(&g.track,&c,g.event.rain());
        }
        self.pickups(g,view);
        if g.track.id==crate::track::CASCADE{self.waterfalls(view.p.sun_el);}
        if g.track.id==crate::track::TYPHOON{self.squall(view);}
        if g.track.id==crate::track::CALDERA{self.volcanic_debris(&g.track,&c,view.p.sun_el);}
        self.lamps(&g.track,view);
        for (i,car) in view.cars[..view.n].iter().enumerate(){
            if car.out_tick>0&&view.focus!=i{continue}
            let occlusion=if i==view.focus{0.}else{camera::occlusion(&g.track,&c,car,self.eye,view.p.lens[3])};
            self.action(g,view,i,occlusion);
            if occlusion>0.18{continue;}
            self.exhaust(car,&g.track);
            self.light_trails(i,car,&g.track,view.focus==i,view.p.lens[0]);
            self.glints(car,&g.track,i==view.focus,view);
        }
        self.draw_particles();
        self.rain(view);
        if !self.v.is_empty(){q.write_buffer(&self.vb,0,bytemuck::cast_slice(&self.v));}
    }
    pub fn paint(&self,pass:&mut RenderPass<'_>){
        if self.v.is_empty(){return}
        pass.set_pipeline(&self.pipe);pass.set_bind_group(0,&self.group,&[]);
        pass.set_vertex_buffer(0,self.vb.slice(..));pass.draw(0..self.v.len()as u32,0..1);
    }
}
fn guide_frame(t:&Track,s:f32,lane:f32)->crate::track::Road{
    let mut road=t.frame_at(s,lane);
    if !t.forks.is_empty()&&t.fork_at(s).is_none(){
        for f in &t.forks{
            let rem=t.delta(f.a,s);
            let end= -rem-f.len();
            let x=if rem>=0.{rem/93.}else{end/72.};
            if (0. ..1.).contains(&x){
                let w=1.-x*x*(3.-2.*x);
                road.line+=(lane.signum()*t.wall*0.44-road.line)*w;
            }
        }
    }
    road
}
