//! Tire dynamics live in the tangent plane. The lap coordinate is unfolded
//! for collision queries, so its XZ heading is generally *different* from the
//! turn a driver sees. Parallel-transport the heading and velocity in this
//! plane, excluding the road's pitch and the roll about its own tangent.
use super::*;

impl Track{
    /// True length per map meter and the yaw per map meter seen at the wheel.
    /// Using the lateral distance of this car accounts for the shorter inside
    /// lane, including on ceilings where the inside changes sides.
    pub(crate) fn magnetic_step(&self,s:f32,lane:f32)->(f32,f32){
        let r=self.frame_at(s,lane);
        let a=self.frame_at(s-3.77,lane);
        let b=self.frame_at(s+3.77,lane);
        let along=(b.pos(lane,0.)-a.pos(lane,0.)).dot(r.f)/7.54;
        let bend=(b.f-a.f).dot(r.r)/7.54;
        (along.clamp(0.69,1.52),bend)
    }
    pub fn turn(&self,s:f32,lane:f32)->f32{
        if !self.magnetic(){return self.road(s,lane).curve}
        let (stride,bend)=self.magnetic_step(s,lane);
        bend/stride
    }
}

impl Car{
    pub(super) fn advance_magnetic(&mut self,t:&Track,road:Road,dt:f32){
        let f=road.dir();
        let dx=self.vel.dot(f)*dt;
        let dz=self.vel.dot(f.perp())*dt;
        let (stride,bend)=t.magnetic_step(self.s,self.lane);
        let ds=dx/stride;
        let dyaw=ds*bend;
        self.s+=ds;
        let next=self.lane+dz-0.5*dyaw*dx;
        if t.divider(self.s)>0.001&&next*self.lane<0.{
            self.lane=self.lane.signum()*0.0001;
        }else{self.lane=next;}
        let to=t.road(self.s,self.lane).dir();
        let correction=f.angle_to(to)-dyaw;
        self.yaw=angle_wrap(self.yaw+correction);
        self.vel=Vec2::from_angle(correction).rotate(self.vel);
    }
    /// Pure pursuit target, unfolded into the car's tangent plane. Integrate
    /// the turn in two half steps. Vertical crests and helix pitch should not
    /// pull a steering assist sideways.
    #[cfg(test)]
    pub(crate) fn target_point(&self,t:&Track,look:f32,goal:Road,lane:f32)->Vec2{
        if !t.magnetic(){return goal.pos(lane,0.).xz()}
        let base=t.road(self.s,self.lane);
        let f=base.dir();
        let side=if t.fork_at(self.s).is_some(){self.lane}else{lane};
        let k1=t.turn(self.s+look*0.25,side);
        let k2=t.turn(self.s+look*0.75,side);
        let step=look*0.5;
        let theta=k1*step;
        let displacement=Vec2::from_angle(theta*0.5)*step
            +Vec2::from_angle(theta+0.5*k2*step)*step;
        self.pos(t)+f*displacement.x+f.perp()*(displacement.y+lane-self.lane)
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::track::{INVERSION,MERIDIAN,QUASAR};
    #[test]
    #[ignore="long wet, damp and dry telemetry sweep on the gravity circuits"]
    fn magnetic_pace(){
        let mut incidents=0;
        for track in [INVERSION,QUASAR,MERIDIAN]{
            for reverse in [false,true]{
                let t=Track::new(track,reverse);
                for skill in [0.968,0.994,1.017]{
                    for rain in [0.,0.42,1.]{
                        for model in 0..CAR_COUNT{
                            let mut c=Car::new(model,0);
                            let mut recent=std::collections::VecDeque::new();
                            c.set_pose(&t,-560.,t.at(-560.).line*0.68,32.);
                            let mut first=true;
                            let mut worst=0f32;
                            let mut scrape=0.;
                            for tick in 0..30000{
                                let mut input=c.driver(&t,&[],0,skill,rain,tick as f32*DT+4.);
                                if c.s< -42.{input.boost=false;c.energy=0.75}
                                if tick%24==0{
                                    let pace=c.safe(&t,rain)*skill;
                                    let k=t.turn(c.s,c.lane);
                                    let base=t.at(c.s);
                                    recent.push_back((c.s,c.lane,c.speed(),pace,k*1000.,base.line,c.steer,c.skid,c.boost,c.arc.pad));
                                    if recent.len()>12{recent.pop_front();}
                                }
                                worst=worst.max(c.lane.abs());
                                c.tick(&t,input,Assist::default(),rain);
                                scrape+=if c.scrape>0.1{DT}else{0.};
                                if c.hits>0&&first{
                                    println!("TRACE {track} {reverse} {model} {skill} {rain} AT {:0.1}: {:0.2?}",c.s,recent);
                                    first=false;
                                }
                                if c.s>=t.len{break;}
                            }
                            incidents+=c.hits;
                            println!("PACE {track} {reverse} {model} {skill} {rain} {:0.1} {:0.2} {}",worst,scrape,c.hits);
                            assert!(c.s>=t.len);
                        }
                    }
                }
            }
        }
        assert_eq!(incidents,0);
    }
    #[test]
    fn curve_agrees_with_the_view_from_the_seat(){
        for id in [INVERSION,QUASAR,MERIDIAN]{
            for rev in [false,true]{
                let t=Track::new(id,rev);
                let (mut mirrored,mut upright)=(0,0);
                let mut tight=0f32;
                for i in (0..t.points.len()).step_by(9){
                    let s=i as f32*t.step;
                    let r=t.frame_at(s,0.);
                    let base=t.road(s,0.);
                    let k=t.turn(s,0.);
                    tight=tight.max(k.abs());
                    if k.abs()<0.00097||t.fork_at(s).is_some(){continue}
                    if r.u.y< -0.75&&base.curve*k<0.{mirrored+=1;}
                    if r.u.y>0.76{upright+=1;}
                    let short=t.frame_at(s+1.,0.);
                    assert_eq!(k.signum(),(short.f-r.f).dot(r.r).signum());
                    let mut c=Car::new(1,0);
                    c.set_pose(&t,s,0.,53.);
                    let speed=c.speed();
                    c.advance_magnetic(&t,base,DT);
                    // Coasting carries the car outward; the sign must agree
                    // with the 3D curve and the HUD even when upside down.
                    assert!(c.lane*k<0.);
                    let error=angle_wrap(c.yaw-t.road(c.s,c.lane).heading());
                    assert!(error*k<0.,"{id} {rev} {s} k:{k} err:{error}");
                    assert!((speed-c.speed()).abs()<0.001);
                }
                println!("Tangent {id} {rev} upright:{upright} ceiling:{mirrored} tightest:{:0.1}m",1./tight);
                assert!(upright>=15&&mirrored>=3);
            }
        }
    }
}

