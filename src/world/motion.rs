//! Animated scenery is evaluated from the race clock, also during replay and photos.
use glam::{Mat4,Vec3,vec3};
#[cfg(test)] use std::f32::consts::TAU;

#[derive(Clone,Copy)]
pub struct Span{pub a:Vec3,pub b:Vec3,pub sag:f32}
impl Span{
    pub fn point(self,t:f32)->Vec3{self.a.lerp(self.b,t)-Vec3::Y*(4.*self.sag*t*(1.-t))}
}
pub enum Motion{
    Turbine(Vec3,f32),
    Elevator{delta:Vec3,period:f32,phase:f32},
    Rotor{hub:Vec3,axis:Vec3,rad_s:f32,phase:f32},
    AirRace{origin:Vec3,r:Vec3,f:Vec3,period:f32,phase:f32,angle:f32},
    Wheel(Vec3),
    Cabin(Vec3,Vec3),
    Balloon(f32),
    Mooring{center:Vec3,axis:Vec3,period:f32,phase:f32,heave:f32},
    Crane{slew:Vec3,drop:f32,period:f32,phase:f32,wire:Option<(f32,f32)>},
    Gondola(Span,f32,f32),
    Express{a:Vec3,b:Vec3,speed:f32,phase:f32},
}
impl Motion{
    pub fn transform(&self,time:f32)->Mat4{
        let axial=|pivot,angle|Mat4::from_translation(pivot)*Mat4::from_rotation_x(angle)*Mat4::from_translation(-pivot);
        let shift=Mat4::from_translation;
        match *self{
            Motion::Rotor{hub,axis,rad_s,phase}=>shift(hub)*Mat4::from_axis_angle(axis.normalize(),time*rad_s+phase)*shift(-hub),
            Motion::AirRace{origin,r,f,period,phase,angle}=>{
                let a=phase+time*std::f32::consts::TAU/period;
                let v=r*a.cos()+f*a.sin();
                let d=(f*a.cos()-r*a.sin()).normalize();
                let n=d.cross(Vec3::Y).normalize();
                let u=n.cross(d);
                let rot=Mat4::from_cols(d.extend(0.),u.extend(0.),n.extend(0.),(origin+v).extend(1.));
                rot*Mat4::from_rotation_x(angle)
            }
            Motion::Turbine(at,phase)=>axial(at,time*0.705+phase),
            Motion::Mooring{center,axis,period,phase,heave}=>{
                let a=time*(std::f32::consts::TAU/period)+phase;
                let drift=axis.cross(Vec3::Y)*(heave*0.673*(a*0.467).sin());
                let pitch=Mat4::from_axis_angle(axis.cross(Vec3::Y),heave*(a*0.936).cos()*0.0057);
                let roll=Mat4::from_axis_angle(axis,heave*(a*1.14).sin()*0.021);
                shift(center+drift+Vec3::Y*(a.sin()*heave))*roll*pitch*shift(-center)
            }
            Motion::Crane{slew,drop,period,phase,wire}=>{
                let a=time*(std::f32::consts::TAU/period)+phase;
                let extend=(a.sin()*1.56).clamp(-1.,1.);
                let smooth=extend*(1.5-0.5*extend*extend);
                let y=((a.cos().abs()-0.15)*1.38).clamp(0.,1.);
                let lift=(1.-y*y*(3.-2.*y))*drop;
                if let Some((height,span))=wire{
                    let pivot=Vec3::Y*height;
                    shift(slew*smooth+pivot)*Mat4::from_scale(vec3(1.,1.+lift/span,1.))*shift(-pivot)
                }else{shift(slew*smooth-Vec3::Y*lift)}
            }
            Motion::Elevator{delta,period,phase}=>{
                let f=std::f32::consts::TAU*(time/period+phase);
                shift(delta*(f.sin()*1.191).clamp(-1.,1.))
            }
            Motion::Wheel(hub)=>axial(hub,time*0.054),
            Motion::Cabin(hub,at)=>shift(axial(hub,time*0.054).transform_point3(at)-at),
            Motion::Balloon(offset)=>{
                let f=offset+time*0.041;
                shift(vec3(f.sin()*21.,(f*1.74).sin()*9.,f.cos()*13.))
            }
            Motion::Gondola(span,offset,speed)=>{
                let t=(offset+time*speed/span.a.distance(span.b)).rem_euclid(1.);
                shift(span.point(t)-span.point(offset))
            }
            Motion::Express{a,b,speed,phase}=>{
                let w=(phase+time*speed/a.distance(b)).rem_euclid(1.);
                shift((b-a)*(w-phase))
            }
        }
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn curve_and_transform_match(){
        let a=vec3(372.,87.,130.);let b=vec3(122.,141.,950.);
        let span=Span{a,b,sag:16.};
        for w in [0.04,0.55,0.99]{
            for dir in [-6.,6.]{
                let sample=Motion::Gondola(span,w,dir);
                for time in [0.,24.,407.]{
                    let u=(w+time*dir/a.distance(b)).rem_euclid(1.);
                    let base=span.point(w)-Vec3::Y*2.;
                    assert!(sample.transform(time).transform_point3(base).distance(span.point(u)-Vec3::Y*2.)<0.001);
                }
            }
        }
        let q=vec3(73.,9.,-48.);
        assert!(Motion::Cabin(a,q).transform(TAU/0.054).transform_point3(q).distance(q)<0.001);
    }
}
