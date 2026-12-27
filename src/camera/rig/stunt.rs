//! Local-frame chase arm for aerial, rough-ground and magnetic circuits.
//! No Euler splines. The plunge past vertical is unambiguous in this frame.
use super::*;
use crate::camera::{aim_up,velocity,driver_basis};
#[cfg(test)]use glam::Vec3;

impl Rig{
    pub(super) fn stunt(&self,p:&mut Params,t:&Track,c:&Car,mode:usize,back:bool,opt:Optics){
        // On an outside loop a horizontal tangent can completely hide
        // the road beyond the rear bumper. Read the bend ahead, then
        // swing the chase boom up and pitch the sight line into the dive.
        let dive=if t.magnetic()&&!back{
            let u=t.frame_at(c.s,c.lane).u;
            let rate=-(t.frame_at(c.s+28.,c.lane).f-t.frame_at(c.s-5.,c.lane).f).dot(u);
            let strength=if t.id==crate::track::QUASAR{(rate-0.072)/0.427}else{(rate-0.033)/0.259}.clamp(0.,1.);
            strength*strength*(3.-2.*strength)
        }else{0.};
        let roll_hint=if t.gravel(){0.28}else{0.1};
        let speed=if opt.fixed{0.}else{(c.speed()/90.).min(1.18)};
        let burst=if opt.fixed{0.}else{c.boost.max(0.28*c.arc.pulse())};
        let optic=opt.base_fov(c.model,mode);
        let look=if back{0.}else{self.pan};
        p.weather[2]=c.speed();
        p.velocity=velocity(t,c).extend(c.omega).to_array();
        p.lens[2]=c.nitro();p.lens[3]=if back{-1.}else{mode as f32};
        let bias=if back{0.}else{(c.omega*0.191).clamp(-0.158,0.158)*(1.-look.abs())};
        let pitch=if back{0.}else{(opt.pitch[mode]as f32).to_radians()};
        if mode>=2&&!back{
            let (pos,f,u,r)=driver_basis(t,c);
            let (sn,cs)=(look*1.18).sin_cos();
            let (eye,depress,extra)=match mode{
                2=>{
                    let (x,y,z)=[(0.274,1.002,0.),(-0.288,1.089,-0.395),(-0.397,1.041,-0.394),(-0.279,1.172,-0.397),(-0.412,0.978,0.),(-0.451,1.076,-0.39)][c.model];
                    (pos+f*(x+0.01*opt.reach as f32-0.011*self.surge)+u*(y+0.01*opt.seat as f32)+r*(z-0.016*self.sway),0.071-0.014*look.abs(),3.)
                },
                3=>{let (x,y)=Self::bonnet(c);(pos+f*x+u*y,0.032,4.)},
                _=>(pos+f*2.48+u*0.51,0.014,4.),
            };
            let gaze=f*cs+r*(sn+bias*if mode==2{0.25}else{1.});
            let tilt=pitch-depress-dive*if mode==2{0.054}else{0.128};
            aim_up(p,eye,eye+(gaze*tilt.cos()+u*tilt.sin())*12.,u,optic+speed*extra+burst*2.67,0.);
            return;
        }
        let hop=if c.act.hop{(c.arc.height/3.).clamp(0.,1.)}else{0.};
        let air=if c.act.hop{hop*0.813}else{(c.road_height(t)/7.).clamp(0.,1.).sqrt()};
        let contest=if back{0.}else{self.danger};
        let attack=if back{0.}else{self.attack};
        let (pos,mut f,mut up,mut side)=basis(t,c);
        if t.gravel()&&(!c.flying()||c.act.hop){
            let n=(t.frame_at(c.s-6.,c.lane).u+t.frame_at(c.s+5.,c.lane).u+up*0.3).normalize();
            up=n.lerp(up,0.13).normalize();
            f=up.cross(side).normalize();
            side=f.cross(up);
        }
        if t.aerial()||t.gravel(){
            let base=t.road(c.s,c.lane);
            let ride=if c.flying()&&!c.act.hop{
                let climb=(c.vertical_speed(t)/c.speed().max(31.)).clamp(-0.42,0.36)*if t.wings(){0.82}else{1.};
                let approach=(c.road_height(t)/7.).clamp(0.,1.);
                let grade=(t.frame_at(c.s+7.,c.lane).p-t.frame_at(c.s-7.,c.lane).p).dot(base.u)/14.;
                if climb>0.{climb*0.34+grade*0.16}else{climb*0.61*approach+grade*0.33*(1.-approach)}
            }else{
                let grade=(t.frame_at(c.s+13.,c.lane).p-t.frame_at(c.s-13.,c.lane).p).dot(base.u)/26.;
                grade*if t.gravel(){0.17}else{0.66}
            };
            let h=base.u.cross(side).normalize();
            f=(h+base.u*ride).normalize();side=f.cross(base.u).normalize();up=side.cross(f);
        }
        if back{f=-f;side=-side;}
        let close=mode==1;
        let delta=if back{0.}else{angle_wrap(self.heading.unwrap_or(c.yaw)-c.yaw)};
        let delta=if t.magnetic(){delta*(0.33+0.67*up.y)}else{delta};
        let (sn,cs)=(delta+look*1.51).sin_cos();
        let dir=f*cs+side*sn;let across=side*cs-f*sn;
        let lean=(1.-look.abs())*if back{0.}else{1.};
        let d=if close{5.74}else{7.4}+speed*0.6+burst*0.65+0.134*self.surge+0.15*opt.dist as f32+air*2.18;
        let d=d-attack+contest*1.87+if t.wings()&&!c.act.hop{1.256*air}else{0.};
        let d=d*(1.-0.083*dive);
        let h=if close{1.89}else{2.83}+speed*0.12-0.121*self.surge+0.115*opt.height as f32+air*1.34;
        let h=h+attack*3.13+contest*1.83+dive*(if close{1.73}else{2.549});
        let mut eye=pos-dir*d+up*h+across*(bias*2.61-0.124*self.sway-attack*3.46)*lean;
        // Check against the rails in the local frame, including a vertical
        // wall or the inside of the second loop. The boom will be raised on
        // side impacts and glances, without yaw wrap or an abrupt cut.
        if air<0.6{
            let ahead=t.frame_at(c.s,c.lane);
            let foot=t.frame_at(c.s+(eye-ahead.p).dot(ahead.f),c.lane);
            let x=(eye-foot.p).dot(foot.r);
            let push=(x.abs()-t.wall+0.44).max(0.)*(1.-air/0.6);
            if push>0.{eye+=foot.u*push*0.49-foot.r*x.signum()*push;}
            let low=(eye-foot.p).dot(foot.u);
            if low<0.49{eye+=foot.u*(0.49-low);}
        }
        eye=crate::camera::clearance::protect(t,c.s,c.lane,eye);
        let ahead=if close{7.7}else{7.54};
        let mut target=pos+dir*ahead+across*(bias*ahead+0.182*self.sway+attack*1.57)*lean+up*(if close{0.37}else{0.16}+air*0.03);
        target+=up*(pitch.tan()*target.distance(eye)-dive*1.083-hop*0.92+contest*0.69);
        let fov=if back{50.+speed*6.}else{optic+speed*6.6+burst*6.6+air*3.36+attack*3.5+dive*6.9+contest*6.5};
        aim_up(p,eye,target,up,fov,c.roll*roll_hint);
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::{camera,track::*};
    #[test]
    fn no_pole_singularity(){
        for rev in [false,true]{
            for track in [INVERSION,QUASAR]{
            let t=Track::new(track,rev);
            for m in 0..5{
                let mut car=Car::new(0,0);
                let mut p=Params::default();
                let mut prev=None;
                for i in 0..t.len as usize{
                    car.set_pose(&t,i as f32,2.1,82.);
                    camera::follow(&mut p,&t,&car,m,false);
                    let (f,u,r)=p.axes();
                    let a=t.frame_at(car.s,car.lane);
                    let minimum=if track==QUASAR{0.79}else{0.92};
                    assert!(u.dot(a.u)>minimum && r.dot(a.r)>0.93 && f.dot(a.f)>minimum,"{i} {a:?} optics {p:?}");
                    assert!(prev.is_none_or(|last:Vec3|u.dot(last)>0.995),"at {i}, {p:?}");
                    prev=Some(u);
                    let vp=p.projection(16./9.).0;
                    assert!(vp.is_finite()&&vp.inverse().is_finite());
                }
                }
            }
        }
    }
}
