use crate::{car::Car,track::{Track,lift},params::Params};
use glam::{Vec3,vec3,Mat4};
mod clearance;
mod rig;
pub use rig::{Optics,Rig};
pub fn weather(kind:usize,time:f32)->Params{
    let (sun_az,sun_el,storm,exposure,wet,lamps)=match kind{
        1=>(-18.,5.8,0.,0.26,0.065,0.55),
        2=>(-28.,18.,0.69,0.38,1.,1.),
        3=>(-46.,1.4,0.19,-0.26,0.24,1.),
        4=>(-17.,-13.,0.,0.25,0.,1.),
        5=>(-12.,-16.,0.54,0.37,1.,1.),
        _=>(-49.,33.,0.,-0.12,0.,0.),
    };
    Params{sun_az,sun_el,storm,exposure,time,weather:[wet,lamps,0.,1.],..Params::default()}
}
pub fn aim(p:&mut Params,eye:Vec3,at:Vec3,fov:f32,roll:f32){
    let dir=(at-eye).normalize_or_zero();
    p.travel=[eye.x,eye.z];p.eye=eye.y;
    p.yaw=dir.z.atan2(dir.x).to_degrees();
    p.pitch=dir.y.atan2(dir.x.hypot(dir.z)).to_degrees();
    p.roll=roll;p.fov=fov;
}
pub fn aim_up(p:&mut Params,eye:Vec3,at:Vec3,up:Vec3,fov:f32,amount:f32){
    aim(p,eye,at,fov,0.);
    let (_,u,r)=p.axes();
    p.roll=up.dot(r).atan2(up.dot(u))+amount;
}
pub fn basis(t:&Track,c:&Car)->(Vec3,Vec3,Vec3,Vec3){
    let a=t.frame_at(c.s,c.lane);
    let b=t.road(c.s,c.lane);
    let (sn,cs)=(c.yaw-b.heading()).sin_cos();
    // While jumping, pitch follows the ballistic arc rather than the ramp
    // underneath. Keep the unrotated axes for the chase boom.
    let ballistic=c.flying()&&!c.act.hop;
    let up=if ballistic{b.u}else{a.u};
    let f=if ballistic{b.f*cs+b.r*sn}else{a.f*cs+a.r*sn};
    (a.pos(c.lane,c.heave+c.road_height(t)+0.236*t.induction(c.s)),f,up,f.cross(up))
}
pub fn velocity(t:&Track,c:&Car)->Vec3{
    let base=t.road(c.s,c.lane);
    let a=if c.flying()&&!c.act.hop{base}else{t.frame_at(c.s,c.lane)};
    a.f*c.vel.dot(base.dir())+a.r*c.vel.dot(base.dir().perp())+a.u*c.vertical_speed(t)
}
pub fn transforms(t:&Track,c:&Car)->(Mat4,Mat4){
    let (pos,f,u,r)=basis(t,c);
    let chassis=Mat4::from_cols(f.extend(0.),u.extend(0.),r.extend(0.),(pos+u*0.0025).extend(1.));
    let chassis=if c.act.spin==0{chassis}else{chassis*Mat4::from_rotation_y(-c.act.spin_angle())};
    let around=|height:f32,m:Mat4| Mat4::from_translation(Vec3::Y*height)*m*Mat4::from_translation(Vec3::NEG_Y*height);
    let tilt=Mat4::from_rotation_z(c.pitch)*Mat4::from_rotation_x(-c.roll);
    if c.flying(){
        let [barrel,flip,yaw]=c.arc.angles;
        let spin=Mat4::from_rotation_x(-barrel)*Mat4::from_rotation_z(-flip)*Mat4::from_rotation_y(-yaw);
        let rig=chassis*around(0.59,tilt*spin);
        (rig,rig)
    }else{
        (chassis,chassis*around(0.36,tilt))
    }
}
pub fn wheel_mount(pivot:Vec3,steer:f32,amount:f32)->Mat4{
    let side=pivot.z.signum();
    let outward=side*0.298*amount*(2.-amount);
    let axis=vec3(pivot.x,pivot.y-0.062*amount,pivot.z+outward);
    Mat4::from_translation(axis)
        *Mat4::from_rotation_y(-steer*(1.-amount))
        *Mat4::from_rotation_x(-side*std::f32::consts::FRAC_PI_2*amount)
}
pub fn wing_mount(side:f32,openness:f32)->Mat4{
    Mat4::from_translation(vec3(-0.157,0.514,0.713*side))
        *Mat4::from_rotation_x(-side*(0.099+0.841*(1.-openness)))
        *Mat4::from_rotation_y(-side*(1.-openness)*0.836)
        *Mat4::from_scale(vec3(0.46+0.54*openness,0.65+0.35*openness,openness))
}
pub fn driver_basis(t:&Track,c:&Car)->(Vec3,Vec3,Vec3,Vec3){
    let body=transforms(t,c).1;
    (body.w_axis.truncate(),body.x_axis.truncate(),body.y_axis.truncate(),body.z_axis.truncate())
}
pub fn follow(p:&mut Params,t:&Track,c:&Car,mode:usize,back:bool){
    Rig::default().apply(p,t,c,mode,back,Optics::default());
}
pub fn orbit(p:&mut Params,t:&Track,c:&Car,az:f32,dist:f32,h:f32,fov:f32,shift:f32){
    let (pos,f,u,z)=basis(t,c);
    let (s,k)=az.sin_cos();
    let center=pos+u*0.602;
    let eye=pos+(f*k+z*s)*dist+u*h;
    let right=(center-eye).normalize().cross(u).normalize();
    aim_up(p,eye,center+right*shift,if t.extreme(){u}else{Vec3::Y},fov,0.);
}
const BATTLE_LENS:f32 = -2.;
/// Watch a recorded pass from the inside of the road. The lens follows
/// the local track plane, never the spin or pitch of the two car bodies.
pub fn battle(p:&mut Params,t:&Track,me:&Car,rival:&Car,side:f32,time:f32){
    let distance=t.delta(rival.s,me.s);
    let joint=if t.apart(me.s,me.lane,rival.s,rival.lane){0.}else{((32.-distance.abs())/18.).clamp(0.,1.)};
    let influence=joint*joint*(3.-2.*joint);
    // Saturating midpoint keeps the camera moving smoothly as the gap
    // grows before and after a much faster car passes.
    let spread=distance.abs()*influence;
    let ds=(distance/9.).tanh()*4.5*influence;
    let lane=me.lane+(rival.lane-me.lane)*0.5*influence;
    let s=me.s+ds;
    let road=t.frame_at(s,lane);
    let h=me.road_height(t);
    let mid=0.67+h+(rival.road_height(t)-h)*0.5*influence;
    let target=road.pos(lane,mid);
    let approach=(1.-time.abs()/1.57).clamp(0.,1.);
    let boom=10.2-2.42*approach+0.36*spread;
    let inset=5.3+2.63*approach;
    let mut offset=(lane+side*inset).clamp(0.72-t.wall,t.wall-0.72);
    if let Some(branch)=t.fork_at(s){
        let k=branch.divider(s.rem_euclid(t.len));
        offset=lane.signum()*(offset*lane.signum()).max(k+0.47);
    }
    let overhead=6.27+0.145*spread;
    let eye=clearance::protect(t,s,lane,road.pos(offset,overhead+mid*0.27)-road.f*boom);
    let range=eye.distance(target);
    let hfov=((4.67+0.193*spread)/range.max(3.)).atan();
    aim_up(p,eye,target,road.u,(hfov.to_degrees()*2.).clamp(34.,70.),0.);
    p.weather[2]=me.speed()*0.36;
    // In this shot both bodies are subjects. Fade only a car actually
    // entering the lens, never the jumping attacker crossing the boom.
    p.lens[3]=BATTLE_LENS;
}
pub fn eye(p:&Params)->Vec3{vec3(p.travel[0],p.eye,p.travel[1])}
/// A high tropical sun reaches the narrow floor of the gorge. Both the
/// sky and the cascaded shadow map must be rendered with the same angles.
pub fn location(p:&mut Params){
    if p.clock[1]==crate::track::MERIDIAN as f32{
        if p.sun_el>26.{p.sun_el=49.;p.sun_az=48.;}
        p.exposure+=if p.sun_el<0.{0.13}else{0.043};
    }
    if p.clock[1]==crate::track::TYPHOON as f32{
        if p.sun_el>26.{p.sun_el=29.;p.sun_az=118.;}
        if p.weather[0]>0.76{
            p.storm+=0.034;
            p.exposure+=if p.sun_el<0.{0.09}else{0.02};
        }
    }
    if p.clock[1]==crate::track::CASCADE as f32{
        if p.sun_el>26.{p.sun_el=55.;p.sun_az=118.;}
        p.exposure+=0.16;
    }
}

/// Fade a rival across a chase boom or a mounted camera. For a camera
/// riding in the car the boom is practically zero. Test the actual lens
/// against the moving, rotating body, including in banked or inverted turns.
pub fn occlusion(t:&Track,me:&Car,other:&Car,eye:Vec3,mode:f32)->f32{
    if t.delta(other.s,me.s).abs()>21.{return 0.}
    if mode>=2.||mode==BATTLE_LENS{
        let (p,f,u,r)=driver_basis(t,other);
        let q=eye-p;
        let (length,width)=other.dimensions(t);
        let dist=vec3(q.dot(f).abs()-length,(q.dot(u)-0.69).abs()-0.79,q.dot(r).abs()-width);
        // Signed distance beyond the hull. Zero at and inside the skin.
        let clearance=dist.max(Vec3::ZERO).length();
        let risk=other.act.spin>0||me.act.spin>0||other.flying()||me.flying();
        let range=if risk{1.59}else{0.714};
        let weight=((range-clearance)/(range-0.123)).clamp(0.,1.);
        return weight*weight*(3.-2.*weight)
    }
    let (a,_,up,_)=basis(t,me);
    let (b,_,u,_)=basis(t,other);
    let boom=a+up*0.75-eye;
    let dist=boom.length();
    if !(3.55..17.5).contains(&dist){return 0.;}
    let sight=boom/dist;
    let delta=b+u*0.64-eye;
    let depth=delta.dot(sight);
    let radial=(delta-sight*depth).length();
    let fade=((dist-depth+0.39)/2.1).clamp(0.,1.);
    let weight=((2.74-radial)/1.51).clamp(0.,1.);
    if depth< -3.{0.}else{(fade*weight).max(((3.86-delta.length())/1.18).clamp(0.,1.))}
}

#[cfg(test)]
mod visibility_tests{
    use super::*;
    use crate::car::{CAR_COUNT,action::SPIN};
    #[test]
    fn cockpit_does_not_spin_or_see_inside_a_rival(){
        for track in [0,crate::track::QUASAR]{
            let t=Track::new(track,false);
            let s=if track==0{171.}else{(0..t.len as usize)
                .find(|&s|t.frame_at(s as f32,0.).u.y< -0.95).expect("inverted section")as f32};
            for model in 0..CAR_COUNT{
                let mut me=Car::new(model,0);
                me.set_pose(&t,s,0.,89.);
                me.act.hop=true;me.arc.airborne=0.48;me.arc.height=3.;
                let mut p=Params::default();
                follow(&mut p,&t,&me,2,false);
                let (forward,up,_)=p.axes();
                let mut other=me;
                other.model=(model+1)%CAR_COUNT;
                for spin in 1..=SPIN{
                    other.act.spin=spin;
                    me.act.spin=SPIN+1-spin;
                    follow(&mut p,&t,&me,2,false);
                    assert!(forward.dot(p.axes().0)>0.9999&&up.dot(p.axes().1)>0.9999);
                    assert!(occlusion(&t,&me,&other,eye(&p),2.)>0.99);
                }
                for side in [-1.,1.]{
                    for i in 0..17{
                        other.s=s+(i-8)as f32;
                        other.arc.height=1.61;
                        battle(&mut p,&t,&me,&other,side,i as f32/16.-0.5);
                        assert_eq!(occlusion(&t,&me,&other,eye(&p),p.lens[3]),0.);
                        assert!(p.projection(16./9.).0.is_finite());
                    }
                }
                other.s=s+13.;
                follow(&mut p,&t,&me,2,false);
                assert_eq!(occlusion(&t,&me,&other,eye(&p),2.),0.);
                other=me;other.s-=5.;
                follow(&mut p,&t,&me,0,false);
                let fade=occlusion(&t,&me,&other,eye(&p),0.);
                assert!((0. ..=1.).contains(&fade));
            }
        }
    }
}
