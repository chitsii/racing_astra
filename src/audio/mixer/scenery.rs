//! Diegetic sound beds. Placement and attenuation on the game thread, a
//! de-zippered stereo loop on the audio thread. These share the very same
//! water trajectories and power-house portals that are used for rendering.
use super::*;
use crate::{camera,car::Car,track::{Track,CASCADE}};
use glam::Vec3;

const CLIP:[usize;4]=[30,31,33,29]; // falls, turbines, surf, maglev
#[derive(Default,Clone,Copy)]
pub(in crate::audio) struct Perspective{
    pub(super) strike:i32,
    pub(super) level:f32,
    pub(super) pan:f32,
    pub(super) train:Option<Pass>,
    gain:[Vec2;4],
    pitch:[f32;4],
}
impl Perspective{
    pub(in crate::audio) fn new(t:&Track,c:&Car,rain:f32,seconds:f32)->Self{
        let (ear,_,_,right)=camera::basis(t,c);
        let vel=camera::velocity(t,c);
        let mut out=Self{pitch:[1.;4],..Default::default()};
        if t.id==crate::track::MERIDIAN{
            let mut best=0.;
            let mut pass_gain=0.;
            for line in crate::world::transit::LINES{
                for train in line.service(){
                    let (pos,motion)=train.sound(seconds,ear);
                    // A loop follows the nearest coach. The separate transient
                    // belongs at the trailing pressure wave of a fast pass.
                    let rate=motion-vel;
                    let delta=train.position(crate::world::transit::CLOCK+seconds)-ear;
                    let relative=rate.length();
                    if relative>45.{
                        let eta=-delta.dot(rate)/rate.length_squared();
                        let offset=delta+rate*eta;
                        let miss=offset.length();
                        if (0.34..=0.834).contains(&eta)&&miss<114.{
                            let weight=relative.min(162.)/162./(1.+(miss/63.).powi(2));
                            if weight>pass_gain{
                                pass_gain=weight;
                                out.train=Some(Pass{
                                    pan:offset.normalize_or_zero().dot(right)*0.934,
                                    gain:weight*0.652,rate:0.735+relative*0.00272,
                                    delay:eta+miss/343.,
                                });
                            }
                        }
                    }
                    let d=pos-ear;
                    let amp=1./(1.+d.length_squared()/3161.);
                    if amp>best{
                        best=amp;
                        let u=d.normalize_or_zero();
                        out.gain[3]=mono(amp*0.183,u.dot(right)*0.898);
                        out.pitch[3]=((343.+u.dot(vel))/(343.+u.dot(motion))).clamp(0.647,1.56);
                    }
                }
            }
        }
        if t.id==CASCADE{
            let mut power=Vec2::ZERO;
            let mut fan=0.;
            let mut fan_gain=Vec2::ZERO;
            let mut add=|source:Vec3,k:f32|{
                let v=source-ear;
                let u=v.normalize_or_zero();
                let atten=k/(1.+v.length_squared()/876.);
                if atten>fan{
                    fan_gain=mono(atten*0.389,u.dot(right)*0.694);
                    out.pitch[1]=(338./(338.-u.dot(vel))).clamp(0.74,1.34);
                    fan=atten;
                }
            };
            for f in crate::world::FALLS{
                let v=f.spray_origin(ear)-ear;
                let d2=v.length_squared();
                if d2>580.*580.{continue}
                let width=(0.53+f.span*0.003).min(1.317);
                let spl=width/(1.+d2/12017.);
                let signal=mono(spl,v.normalize_or_zero().dot(right)*0.73);
                power+=signal*signal;
            }
            let closeness=vec2(power.x.sqrt(),power.y.sqrt());
            let inside=t.covered(c.s,c.lane);
            out.gain[0]=closeness.min(Vec2::splat(1.24))*if inside{0.046}else{0.243};
            if let Some(f)=t.district(0){
                let lane= -f.high*t.wall*0.5;
                for end in [-1.,1.]{
                    let r=t.frame_at((f.a+f.b)*0.5+end*144.,lane);
                    add(r.pos(lane,29.)+r.f*(end*7.31),1.68);
                }
            }
            if let Some(f)=t.district(1){
                let lane= -f.high*t.wall*0.5;
                for b in [0.,1.]{
                    for i in 0..4{
                        let s=f.a+f.len()*(0.226+0.377*b)+i as f32*48.;
                        let r=t.frame_at(s,lane);
                        add(r.pos(lane,0.)+r.r*f.high*18.61+Vec3::Y*(26.69+3.2*(i%2)as f32),1.72);
                    }
                }
            }
            out.gain[1]=fan_gain;
        }
        if t.id==crate::track::TYPHOON&&rain>0.76{
            let bolt=crate::world::storm::Strike::heard(seconds,ear);
            let to=bolt.base-ear;
            out.strike=bolt.number+1;
            out.level=1.32/(1.+to.length()*0.00052);
            out.pan=to.normalize_or_zero().dot(right)*0.81;
        }
        if matches!(t.id,0|2|6|9|13)&&!t.covered(c.s,c.lane){
            let close=1./(1.+(ear.y.max(0.)/26.).powi(2));
            let level=if t.id==13{0.263+rain*0.19}else if t.bridge(c.s)||t.id==6||t.id==9{0.15+0.124*rain}else{0.};
            out.gain[2]=Vec2::splat(close*level);
            out.pitch[2]=0.93+0.16*rain;
        }
        out
    }
}

#[derive(Clone,Copy)]
pub(super) struct Pass{
    pub(super) pan:f32,
    pub(super) gain:f32,
    pub(super) rate:f32,
    pub(super) delay:f32,
}

#[derive(Default)]
pub(super) struct Bed{
    gain:[Vec2;4],
    pitch:[f32;4],
    phase:[[f64;2];4],
}
impl Bed{
    pub(super) fn new()->Self{
        Self{pitch:[1.;4],phase:[[0.,165911.],[0.,4639.],[0.,301967.],[0.,5167.]],..Default::default()}
    }
    pub(super) fn render(&mut self,bank:&Bank,dt:f32,x:Perspective)->Vec2{
        let mut y=Vec2::ZERO;
        for (i,id) in CLIP.into_iter().enumerate(){
            let level=&mut self.gain[i];
            *level+=(x.gain[i]-*level)*dt*22.;
            if level.max_element()<0.00005{continue}
            self.pitch[i]+=(x.pitch[i]-self.pitch[i])*dt*15.;
            let rate=self.pitch[i]*dt*48000.;
            let l=read(&bank.clips[id],&mut self.phase[i][0],rate);
            let r=read(&bank.clips[id],&mut self.phase[i][1],rate);
            let stereo=if i==1{0.215}else{0.836};
            y+=vec2(l, l+(r-l)*stereo)**level;
        }
        y
    }
}
