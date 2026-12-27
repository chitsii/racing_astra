//! A powered glide follows the change in elevation of the ravine. The inner
//! flight controller tracks a lift curve. Throttle and brake command climb and
//! dive around it. Speed, bank and the projected line retain player control.
use super::*;
use crate::track::stunt::HoopType;

fn ease(x:f32)->f32{
    let v=x.clamp(0.,1.);
    v*v*(3.-2.*v)
}
impl Car{
    pub fn wing_open(&self,t:&Track)->f32{
        if self.act.hop||!t.wings()||!self.flying(){return 0.}
        let a=&self.arc;
        let end=t.features.jumps.iter().find(|j|t.delta(j.at,a.start).abs()<2.5)
            .map_or(60.,|j|j.span-a.distance);
        ease(a.airborne/0.32)*ease((end+22.)/47.)
    }
    pub(super) fn glide(&mut self,t:&Track,j:Jump,i:Input,assist:Assist,rain:f32){
        let d=self.s-self.arc.start;
        let dest=j.glide_length();
        let to_end=dest-d;
        let fade=ease((to_end-37.)/112.);
        let low=i.stop>0.31&&!i.slide||i.ai&&self.style<0.42;
        let next=j.guidance(d,low);
        let old=t.at(self.s);
        let forward=old.dir();
        let v=self.vel.dot(forward).clamp(46.,SAFETY_LIMIT);
        let lift=(v/122.).clamp(1.,1.75);
        let scan=next.map_or(t.at(self.s+to_end).line*0.41,|g|g.side);
        let assist_dir=((scan-self.lane)*2.41).clamp(-16.,16.)*lift;
        let steer=if i.ai{assist_dir}else{
            let turn=if i.slide{0.}else{i.turn};
            let k=if assist.steer==2&&turn.abs()<0.1{0.21}else{0.};
            turn*17.4*lift+assist_dir*k
        };
        let allowed=t.half-1.31;
        let mut side=follow(self.vel.dot(forward.perp()),steer*fade+assist_dir*(1.-fade),4.8*lift);
        self.lane+=side*DT;
        if self.lane.abs()>allowed{
            self.lane=self.lane.signum()*allowed;side*= -0.19;
        }

        // The driver can move a full 18 metres between the two lanes. Vertical
        // speed has inertia, bounded acceleration and a soft return to trim.
        let (h,slope)=j.glide_path(d);
        let target=if i.ai{
            next.map_or(0.,|g|g.height-j.glide_path(g.distance).0)
        }else if i.slide&&i.stop>0.4{0.}else{self.gas*7.72-self.brake*17.88};
        let trim=(target.clamp(-10.6,8.4)*fade*ease(d/66.)+j.climb+h).max(0.5);
        let rel=self.arc.height-trim;
        let dh=v*slope+(-rel*4.1).clamp(-21.,21.)*lift;
        self.arc.vz=toward(self.arc.vz,dh,67.*lift*lift).clamp(-73.,67.);
        let assist=(i.ai||assist.brake)&&to_end<247.;
        let limit=self.safe(t,rain);
        let drag=1.18+0.00018*v*v;
        let wing=(0.8-self.arc.vz*0.196).clamp(-4.,7.);
        // A dive trades altitude for speed. Even a low-speed reset at the lip
        // has sufficient airspeed to reach the opposite side.
        let jet=self.jets(t,self.act.thrust,v);
        let mut dv=jet+wing-drag;
        if assist&&v>limit{dv=dv.min(-(v-limit).min(25.));}
        let floor=if assist{limit.clamp(39.,58.)}else{58.};
        let v=(v+dv*DT).clamp(floor.max(j.glide_floor()),SAFETY_LIMIT);
        self.s+=v*DT/(1.-old.curve*self.lane).clamp(0.88,1.12);
        let base=t.at(self.s);
        self.vel=base.dir()*v+base.dir().perp()*side;
        self.yaw=angle_wrap(self.yaw+angle_wrap(base.heading()+side.atan2(v)*0.84-self.yaw)*DT*9.);
        self.omega=follow(self.omega,base.curve*v,5.);
        self.steer=follow(self.steer,side*0.011,9.);
        self.axle=(self.axle+v*DT/0.35).rem_euclid(TAU);
        self.rpm=follow(self.rpm,(0.53+0.46*self.gas)*self.spec().redline,4.);
        self.roll=follow(self.roll,(side*0.023+base.curve*v*0.45).clamp(-0.47,0.47)*fade,5.75);
        self.lat_g=follow(self.lat_g,side*0.05,4.);
        self.lon_g=follow(self.lon_g,dv*0.051,3.);
        self.pitch=follow(self.pitch,self.arc.vz.atan2(v).clamp(-0.42,0.39)*0.81,6.7);

        let a=&mut self.arc;
        a.distance=self.s-a.start;
        a.airborne+=DT;
        let left=(to_end-14.)/(v+7.4).min(SAFETY_LIMIT);
        let mut trick=i;
        if i.ai{
            trick.ai=false;
            trick.slide=a.airborne>0.32&&a.turns<if self.style>0.83{4}else{2}&&left>1.07;
            trick.turn=if a.turns==1{0.}else if self.style>0.39{1.}else{-1.};
            trick.boost=self.style>0.68;trick.stop=0.;
        }
        a.turn_for(trick,left,self.style);
        a.height+=a.vz*DT;
        a.max=a.max.max(a.height-j.climb);
        for ring in j.hoops(){
            if d>=ring.distance||a.distance<ring.distance{continue}
            let cross=vec2(self.lane-ring.side,a.height-j.climb-ring.height);
            if cross.length()<7.18{
                a.rings=a.rings.saturating_add(1);
                a.chain=(a.chain+1).min(3);

                let dive=ring.kind==HoopType::Dive;
                let high=ring.kind==HoopType::Power;
                self.energy=(self.energy+if high{0.923}else{0.182}).min(1.);
                self.boost_empty=false;
                if high{a.overdrive=a.held;}
                a.pad=if dive{1.56}else{0.688};
                let speedup:f32=if dive{9.4}else{3.8};
                self.vel+=base.dir()*speedup.min(SAFETY_LIMIT-v);
                break
            }
        }
        if a.distance>=j.span+8.&&a.height<=t.elevation(self.s)+0.045&&a.vz<0.||a.distance>dest+88.{
            let rings=a.chain;
            let perfect=rings==3&&a.turns>0;
            a.bounty=if perfect{100}else{(a.turns*8+9*rings+if rings==3{21}else{7}).min(83)};
            a.jumps=a.jumps.saturating_add(1);a.tricks=a.tricks.saturating_add(a.turns as u16);
            a.height=0.;a.airborne=0.;a.phase=0.;a.trick=0;a.angles=[0.;3];
            a.impact=(-a.vz/24.).clamp(0.39,1.);a.land=2.;a.vz=0.;
            self.energy=(self.energy+a.bounty as f32*0.01).min(1.);
            a.pad=a.pad.max(0.44+a.turns as f32*0.15+rings as f32*0.313).min(1.95);
            if perfect{
                a.pad=1.989;
                a.overdrive=a.held;
                if !assist||limit>v+6.7{self.vel+=base.dir()*(SAFETY_LIMIT-v).clamp(0.,5.6);}
            }
            self.pitch=self.pitch.clamp(-0.102,0.102);
            self.boost_empty=false;
        }else{
            a.height=a.height.max(t.elevation(self.s)+0.018);
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::track::ZEPHYR;
    #[test]
    fn glide_at_extremes(){
        let mut min=f32::MAX;
        let mut top=0f32;
        let mut slow=f32::MAX;
        let mut total=0;
        for (track,rev) in [ZEPHYR,crate::track::TYPHOON].into_iter().flat_map(|t|[(t,true),(t,false)]){
            let t=Track::new(track,rev);
            for model in 0..crate::car::CAR_COUNT{
                for j in &t.features.jumps{
                    for speed in [2.9,29.,61.,92.,124.,162.,202.]{
                        for mode in 0..6{
                            let mut c=Car::new(model,2);
                            let side=if mode%2==0{-1.}else{1.};
                            c.set_pose(&t,j.at-0.007,side*7.5,speed);
                            let mut prev_angle=0.;
                            let mut open=0.;
                            let mut active=false;
                            let mut high=0f32;
                            for k in 0..1570{
                                let input=Input{
                                    gas:if mode==1&&k>6{0.}else{1.},boost:mode==3||mode==5,
                                    stop:if mode==1&&k>6{1.}else{0.},
                                    slide:mode>=4&&k>17,turn:if mode<2{0.}else{side},
                                    analog:false,..Default::default()
                                };
                                c.tick(&t,input,Assist{brake:mode%2==0,steer:2,manual:false},if mode>2{1.}else{0.});
                                let wing=c.wing_open(&t);
                                high=high.max(c.arc.height);
                                active|=wing>0.999;
                                assert!((wing-open).abs()<0.072,"wing snap {wing} from {open} at {}",c.arc.distance);
                                open=wing;
                                assert!(c.arc.valid(),"invalid pose at {speed} {mode} {:?}",c.arc);
                                assert!((c.pitch-prev_angle).abs()<0.31);
                                prev_angle=c.pitch;
                                if !c.flying(){break}
                            }
                            assert!(active&&high>17.);
                            assert_eq!(c.arc.jumps,1);
                            assert_eq!(c.arc.trick,0);
                            if mode>=4{assert!(c.arc.tricks>=if speed<=124.{3}else{1},"entry {speed} {:?}",c.arc);}
                            assert!(c.arc.distance>j.span+13.);
                            assert!(c.arc.distance<j.span+162.);
                            min=min.min(c.arc.distance-j.span);top=top.max(high);
                            slow=slow.min(c.speed());
                            total+=1;
                        }
                    }
                }
            }
        }
        println!("Powered glides {total} flights  minimum deck margin {min:0.1} m   peak {top:0.2} m    slowest landing {:0.1} km/h",slow*3.6);
    }

    // Sample only digital keys every 100 ms. Steer using the next visible
    // ring and hold the selected route through the middle pair.
    #[test]
    fn both_routes_from_keyboard(){
        for (track,rev) in [ZEPHYR,crate::track::TYPHOON].into_iter().flat_map(|t|[(t,true),(t,false)]){
            let t=Track::new(track,rev);
            for j in &t.features.jumps{
                for lower in [false,true]{
                    let mut c=Car::new(0,0);
                    c.set_pose(&t,j.at-0.31,0.,77.);
                    let mut v=Input::default();
                    let mut middle=0.;
                    let mut pos=0.;
                    let mut energy=0.;
                    c.energy=0.09;
                    for step in 0..1580{
                        if step%12==0{
                            let next=j.guidance(c.arc.distance,lower);
                            let goal=next.map_or(0.,|r|r.side);
                            let side=c.vel.dot(t.at(c.s).dir().perp());
                            let err=goal-c.lane-side*0.196;
                            let down=next.is_some_and(|n|n.kind==HoopType::Dive);
                            let slide=step==12;
                            v=Input{slide,gas:if down{0.}else{1.},stop:if down{1.}else{0.},
                                turn:if err.abs()>0.94{err.signum()}else{0.},..Default::default()};
                        }
                        c.tick(&t,v,Assist{steer:1,manual:false,brake:true},0.);
                        if c.arc.distance<=j.span*0.51{continue}
                        if middle==0.{middle=c.arc.height-j.climb;pos=c.lane;energy=c.energy;}
                        if !c.flying(){break}
                    }
                    let want=j.hoops()[if lower{2}else{1}];
                    println!("Wing path {rev} {:0.1} dive {lower} hits {} middle {pos:0.2}/{middle:0.2} target {:0.1}/{:0.1} energy {energy:0.2}",j.at,c.arc.rings,want.side,want.height);
                    assert_eq!(c.arc.rings,3);
                    assert_eq!(c.arc.chain,3);
                    assert_eq!(c.arc.turns,1);
                    assert_eq!(c.arc.sky_burst(),1.);
                    assert_eq!(c.energy,1.);
                    assert!((middle-want.height).abs()<5.);
                    assert_eq!(energy>0.82,!lower);
                }
            }
        }
    }
}
