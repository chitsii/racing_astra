//! Presentation only. No filtered values are fed back into the car or sent online.
mod stunt;
use super::{aim,basis,lift,Params,Car,Track};
use crate::track::angle_wrap;
use serde::{Serialize,Deserialize};
#[derive(Clone,Copy,Debug,Default,Serialize,Deserialize)]
#[serde(default)]
pub struct Optics{
    pub fov:[i8;5],pub dist:i8,pub height:i8,pub seat:i8,pub reach:i8,
    pub pitch:[i8;5],pub stiffness:usize,pub fixed:bool,
}
impl Optics{
    pub fn sanitize(&mut self){
        for v in &mut self.fov{*v=(*v).clamp(-12,12);}
        for v in &mut self.pitch{*v=(*v).clamp(-6,6);}
        self.stiffness=self.stiffness.min(2);
        self.dist=self.dist.clamp(-4,10);
        self.height=self.height.clamp(-4,10);
        self.seat=self.seat.clamp(-4,4);
        self.reach=self.reach.clamp(-5,6);
    }
    pub fn base_fov(self,model:usize,mode:usize)->f32{
        [49.,50.,if matches!(model,0|4){69.}else{77.},59.,63.][mode]+self.fov[mode]as f32
    }
}
#[derive(Default,Clone,Copy)]
pub struct Rig{
    heading:Option<f32>,sway:f32,surge:f32,pan:f32,pub danger:f32,pub attack:f32,
}
impl Rig{
    pub fn update(&mut self,c:&Car,opt:Optics,look:f32,dt:f32){
        let speed=c.speed();
        let slip=angle_wrap(c.vel.y.atan2(c.vel.x)-c.yaw);
        let touring=opt.stiffness==1;
        let locked=opt.stiffness==2;
        let mix=((speed-4.)/12.).clamp(0.,1.)*((1.76-slip.abs())*2.2).clamp(0.,1.);
        let target=c.yaw+if locked{0.}else{slip.clamp(-0.73,0.73)*mix*if touring{0.93}else{0.77}};
        let smooth=|v:f32|1.-(-dt*v).exp();
        let old=self.heading.unwrap_or(target);
        let next=if locked{target}else{old+angle_wrap(target-old)*smooth(if touring{7.5}else{15.1})};
        self.heading=Some(angle_wrap(next));

        let gain=if locked{0.}else if touring{0.69}else{1.};
        self.sway+=(c.lat_g.clamp(-1.56,1.56)*gain-self.sway)*smooth(6.2);
        self.surge+=(c.lon_g.clamp(-1.39,1.39)*gain-self.surge)*smooth(9.6);
        self.pan+=(look.clamp(-1.,1.)-self.pan)*smooth(15.4);
    }
    // Keep the hood lens ahead of the wiper and above each vehicle's
    // individual intake. Use body coordinates even on inverted sections.
    fn bonnet(c:&Car)->(f32,f32){
        [(0.94,1.045),(1.03,1.12),(0.88,1.065),(1.083,1.267),(0.88,1.025),(0.94,1.213)][c.model]
    }
    pub fn apply(&self,p:&mut Params,t:&Track,c:&Car,mode:usize,back:bool,opt:Optics){
        let mut cockpit=*c;
        if mode>=2&&!back{cockpit.act.spin=0;}
        let c=&cockpit;
        if t.extreme(){self.stunt(p,t,c,mode,back,opt);return;}
        let (pos,mut f,u,mut r)=if mode>=2&&!back{super::driver_basis(t,c)}else{basis(t,c)};
        let road=t.at(c.s);
        if back{f=-f;r=-r;}
        let speed=if opt.fixed{0.}else{(c.speed()/78.).min(1.)};
        let base=opt.base_fov(c.model,mode);
        let slide=if !back{self.pan}else{0.};
        p.weather[2]=c.speed();
        if p.velocity==[0.;4]{p.velocity=lift(c.vel,c.speed()*road.f.y).extend(c.omega).to_array();}
        p.lens[2]=c.nitro();p.lens[3]=if back{-1.}else{mode as f32};
        let yaw_bias=if back{0.}else{(c.omega*0.21).clamp(-0.146,0.146)};
        let roll=road.r.y;
        let (sn,cs)=(slide*1.18).sin_cos();
        let gaze=f*cs+r*(sn+yaw_bias*(1.-slide.abs()));
        if mode==2&&!back{
            let (x,y,z)=[(0.274,1.002,0.),(-0.288,1.089,-0.395),(-0.397,1.041,-0.394),(-0.279,1.172,-0.397),(-0.412,0.978,0.),(-0.451,1.076,-0.39)][c.model];
            let eye=pos+f*(x+0.01*opt.reach as f32-0.011*self.surge)+u*(y+0.01*opt.seat as f32)+r*(z-0.016*self.sway);
            let look=f*cs+r*(sn+yaw_bias*0.25*(1.-slide.abs()));
            aim(p,eye,eye+look*12.-u*(0.85-0.17*slide.abs()),base+speed*3.,roll+c.roll*0.72);
        }else if mode==3&&!back{
            let (x,y)=Self::bonnet(c);
            let eye=pos+f*x+u*y;
            aim(p,eye,eye+gaze*16.-u*0.52,base+4.*speed,roll+c.roll*0.29);
        }else if mode==4&&!back{
            let eye=pos+f*2.48+u*0.48;
            aim(p,eye,eye+gaze*16.-u*0.22,base+4.*speed,roll);
        }else{
            let close=mode==1;
            let air=if c.act.hop{(c.arc.height/3.).clamp(0.,1.)}else{0.};
            let contest=if back{0.}else{self.danger};
            let attack=if back{0.}else{self.attack};
            let k=if opt.fixed{0.}else{1.};
            let dist=if close{5.72}else{7.12}+speed*0.57+c.nitro()*0.37*k+0.147*self.surge+0.15*opt.dist as f32+air*1.615+contest*1.95-1.18*attack;
            let height=if close{1.84}else{2.676}+speed*0.14-0.12*self.surge+0.115*opt.height as f32+air*1.42+contest*1.83+attack*3.21;
            let delta=if back{0.}else{angle_wrap(self.heading.unwrap_or(c.yaw)-c.yaw)};
            let pan=slide*1.51;
            let (s0,c0)=(delta+pan).sin_cos();
            let line=f*c0+r*s0;let side=r*c0-f*s0;
            let lean=(1.-slide.abs())*if back{0.}else{1.};
            let eye=pos-line*dist+u*height+side*(yaw_bias*2.61-0.124*self.sway-attack*3.46)*lean;
            let eye=super::clearance::protect(t,c.s,c.lane,eye);
            let ahead=if close{7.65}else{7.42};
            let aim_y=if close{0.25}else{0.065};
            let kph=if close{50.}else{49.};
            let target=pos+line*ahead+side*(yaw_bias*ahead+0.202*self.sway+1.57*attack)*lean+u*(aim_y-air*0.97+contest*0.69+attack*0.08);
            aim(p,eye,target,if back{kph+speed*6.2}else{base+speed*6.2+c.nitro()*4.3*k+air*3.1+contest*6.5+attack*3.5},roll*0.42+c.roll*0.31);
        }
        if !back{p.pitch+=opt.pitch[mode]as f32;}

    }
}
