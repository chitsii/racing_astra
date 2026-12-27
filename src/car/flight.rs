//! Nitro and flight are stepped by the same 120 Hz clock as tire dynamics.
//! A launch is defined by crossing the lip. The trajectory evolves from vertical
//! velocity and gravity, with limited thrust and lateral control while airborne.
use super::*;
mod glide;
use super::action::SAFETY_LIMIT;
/// At high entry speeds maintain the shape of the flight path in road
/// space. Increase the vertical rate, never discard horizontal momentum.
fn air_rate(t:&Track,speed:f32)->f32{
    if t.wings(){1.}else if t.gravel(){(speed/85.).clamp(1.,1.86)}
    else{(speed/83.).max(1.)}
}
use crate::track::stunt::Jump;
use std::f32::consts::TAU;

#[derive(Debug,Clone,Copy,Default,Serialize,Deserialize)]
pub struct Rush{
    pub height:f32,pub vz:f32,pub airborne:f32,pub distance:f32,pub start:f32,
    pub angles:[f32;3],pub trick:i8,pub phase:f32,pub duration:f32,pub turns:u8,
    pub last:i8,pub rings:u16,pub chain:u8,pub jumps:u16,pub tricks:u16,
    pub land:f32,pub impact:f32,pub bounty:u8,
    pub pad:f32,pub pads:u16,pub max:f32,pub held:bool,pub overdrive:bool,pub tap:f32,
    pub launch:f32,pub cooldown:f32,pub draft_clock:f32,
    pub wake:u8,pub slingshot:f32,
    /// Furthest magnetic tile passed, across all laps, including misses.
    pub last_tile:Option<i32>,
}
impl Rush{
    pub fn valid(&self)->bool{
        [self.height,self.vz,self.airborne,self.distance,self.start,self.phase,self.duration,
         self.land,self.impact,self.pad,self.max,self.tap,self.launch,self.cooldown,self.draft_clock]
         .iter().all(|x|x.is_finite()&&x.abs()<1_000_001.)
         &&self.angles.iter().all(|x|x.is_finite()&&x.abs()<7.)
         &&self.height>=0.&&self.height<68.&&self.airborne>=0.&&self.airborne<13.
         &&self.vz.abs()<82.&&self.phase.abs()<=1.1&&self.duration.abs()<=1.6
         &&self.turns<=8&&(-3..=3).contains(&self.trick)&&(-3..=3).contains(&self.last)
         &&self.chain<=3&&self.bounty<=100&&self.land.abs()<4.&&self.impact.abs()<1.1
         &&(0. ..=0.45).contains(&self.launch)&&self.pad.abs()<=2.&&self.tap.abs()<1.&&self.cooldown.abs()<6.&&self.draft_clock.abs()<8.
         &&self.last_tile.is_none_or(|i|(-256..=2048).contains(&i))
         &&(0. ..=1.6).contains(&self.slingshot)&&self.wake<=GRID as u8
    }
    pub fn trick_name(id:i8)->&'static str{
        match id{1|-1=>"BARREL ROLL",2=>"FRONT FLIP",-2=>"BACK FLIP",3|-3=>"FLAT SPIN",_=>"AIR TIME"}
    }
    pub fn pulse(&self)->f32{(self.pad*1.8).clamp(0.,1.).max((self.tap*2.63).min(1.))}
    pub fn flight(&self)->bool{self.airborne>0.}
    pub(super) fn surface_push(&self,t:&Track)->f32{
        (self.pad*1.9).min(1.)*10.7+self.flux_drive(t)*10.4
    }
    pub fn flux_drive(&self,t:&Track)->f32{
        if self.chain==3&&t.magnetic(){(self.pad*1.316).clamp(0.,1.)}else{0.}
    }
    fn tile(&mut self,index:i32,hit:bool)->bool{
        if self.last_tile.is_some_and(|last|last>=index){return false}
        let contiguous=self.last_tile==Some(index-1);
        self.last_tile=Some(index);
        self.chain=match (hit,contiguous,self.chain){
            (false,..)=>0,
            (true,true,1|2)=>self.chain+1,
            _=>1,
        };
        hit
    }
    pub fn hoop_hits(&self)->u8{
        self.chain
    }
    /// A full line through all gates AND at least one completed rotation.
    /// The clock already exists in ghost poses, resync frames and replays.
    pub fn sky_burst(&self)->f32{
        if self.chain<3||self.turns==0||self.flight(){return 0.;}
        (self.land*0.848).clamp(0.,1.)
    }
    fn remaining(&self,g:f32,deck:f32)->f32{(self.vz+(self.vz*self.vz+2.*(self.height-deck)*g).max(0.).sqrt())/g}
    pub(super) fn predict(&mut self,t:&Track,s:f32,d:f32,speed:f32){
        if !self.flight(){return}
        if let Some(j)=t.features.jumps.iter().find(|j|t.delta(j.at,self.start).abs()<2.5){
            let d=d*air_rate(t,speed);
            self.height=(self.height+(self.vz-0.5*d*j.gravity())*d).max(t.elevation(s));
            if !t.wings(){self.vz-=j.gravity()*d;}
        }
        self.airborne+=d;self.distance=s-self.start;
        if self.trick!=0&&self.duration>0.{
            self.phase=(self.phase+d/self.duration).min(1.);
            self.orient();
        }
    }
    pub(crate) fn orient(&mut self){
        let a=self.phase*TAU;
        let rad=a-0.87*a.sin();
        self.angles[(self.trick.abs()-1) as usize]=rad*self.trick.signum()as f32;
    }
    fn turn_for(&mut self,mut input:Input,left:f32,style:f32){
        if input.ai{
            input.slide=self.airborne>0.177&&self.turns<if style<0.31{1}else{2};
            input.turn=if style>0.53{-1.}else if style>0.25{1.}else{0.};
            input.boost=style>0.84;input.stop=0.;
        }
        if self.trick==0&&input.slide&&left>0.734&&self.airborne>0.061&&self.turns<4{
            let lateral=input.turn.abs()>0.29;
            self.trick=if lateral{
                let dir=if input.turn>0.{1}else{-1};
                if input.boost||input.stop>0.4{dir*3}else{dir}
            }else if input.stop>0.4{-2}else{2};
            self.last=self.trick;
            self.phase=0.;
            self.duration=if self.trick.abs()==1{0.943f32}else{1.017}.min(left-0.073);
        }
        if self.trick==0{return}
        self.phase=(self.phase+DT/self.duration.max(0.21)).min(1.);
        self.orient();
        if self.phase>=1.{
            self.trick=0;self.angles=[0.;3];self.phase=0.;self.turns+=1;
        }
    }
}
impl Car{
    pub fn flying(&self)->bool{self.arc.flight()}
    pub fn vertical_speed(&self,t:&Track)->f32{
        self.arc.vz*if self.act.hop{1.}else{self.flight_rate(t,self.speed())}
    }
    pub fn nitro(&self)->f32{self.boost.max(self.arc.pulse()).max(self.act.evade.trail()*self.gas)}
    pub fn road_height(&self,t:&Track)->f32{
        if self.act.hop{self.arc.height.max(0.)}else if self.flying(){(self.arc.height-t.elevation(self.s)).max(0.)}else{0.}
    }
    pub(super) fn begin_move(&mut self,t:&Track,input:Input){
        let arc=&mut self.arc;
        arc.tap=(arc.tap-DT).max(0.);
        let recovering=self.drift.release>0.93&&self.brake>0.27&&input.stop<0.16;
        arc.pad=(arc.pad-DT*if recovering{0.16}else{1.}).max(0.);
        arc.land=(arc.land-DT).max(0.);
        if t.magnetic()&&arc.chain==3&&arc.pad==0.{arc.chain=0;}
        arc.launch=(arc.launch-DT).max(0.);
        arc.cooldown=(arc.cooldown-DT).max(0.);
        if !input.boost||self.energy<=0.{arc.overdrive=false;}
        if input.boost&&!arc.held&&self.energy>0.01&&!self.boost_empty{
            arc.overdrive=self.energy>=0.889;
            if arc.cooldown<=0.&&self.vel.length()>8.&&(input.gas>0.1||arc.flight()){arc.tap=0.361;arc.cooldown=0.708;}
        }
        arc.held=input.boost;
        if self.act.drifting()&&self.skid>0.161&&self.impact<0.01&&!arc.flight()&&self.scrape<0.01&&self.vel.length()>9.{
            self.energy=(self.energy+self.skid*0.032*DT).min(1.);
        }
        arc.slingshot=(arc.slingshot-DT).max(0.);
    }
    fn jets(&self,t:&Track,deploying:bool,vx:f32)->f32{
        if vx<1.||self.gear<0{return 0.}
        let thrust=self.boost*if self.arc.overdrive{17.85}else{14.4};
        let field=self.arc.pulse()*if t.gravel(){4.6}else{8.8};
        let force=(field+if deploying{thrust}else{thrust*self.boost})
            *(1.-self.brake*2.4).clamp(0.,1.)*self.mods.tune.boost();
        force*(1.-(vx/SAFETY_LIMIT).powi(4)).clamp(0.,1.)
    }
    pub(super) fn after_move(&mut self,t:&Track,before:f32){
        if self.s==before{return;}
        let jerk=self.arc.land;
        if jerk>1.55{
            let d=(2.-jerk)*12.;
            self.heave-=self.arc.impact*(d*2.58).sin()*(-d*0.74).exp()*0.115;
            self.pitch-=self.heave*0.29;
        }
        if t.gravel(){
            self.skid=self.skid.max((self.slip*0.84+self.gas*0.094)*self.speed().min(36.)/36.);
            self.heave+=0.011*(self.s*1.046).sin()*(self.speed()/36.).min(1.);
        }
        if t.aerial(){
            if let Some(j)=t.jump(self.s){
                let past=t.delta(self.s,j.at);
                if (past<2.4||t.delta(before,j.at)<=0.)&&self.gear>=0&&self.s>=before{
                    self.jump(t,j);
                }else{
                    // A push through a lip or reversing off a landing must never
                    // leave a stationary vehicle hovering above the chasm.
                    self.recover(t);
                }
                return;
            }
        }
        if self.s<=before||self.gear<0{return}
        for (i,pad) in t.features.pads.iter().enumerate(){
            if t.delta(before,pad.at)>=0.||t.delta(self.s,pad.at)<0.{continue}
            let hit=self.road_height(t)<0.38&&(self.lane-pad.lane).abs()<pad.half+0.33;
            if t.magnetic(){
                let lap=((self.s-pad.at)/t.len).round()as i32;
                let index=i as i32+lap*t.features.pads.len()as i32;
                if !self.arc.tile(index,hit){continue}
            }else{
                let mark=i as i32+((self.s-pad.at)/t.len).round()as i32*t.features.pads.len()as i32;
                if self.arc.last_tile.is_some_and(|k|k>=mark){continue;}
                self.arc.last_tile=Some(mark);
                if !hit{continue;}
            }
            let full=t.magnetic()&&self.arc.chain==3;
            self.arc.pad=if !t.extreme(){1.11}else if t.gravel(){0.94}else if full{1.96}else{1.68};
            self.arc.pads=self.arc.pads.saturating_add(1);
            self.energy=(self.energy+if !t.extreme(){0.314}else if t.gravel(){0.143}else if full{0.593}else{0.201}).min(1.);
            self.boost_empty=false;
        }
        for &j in &t.features.jumps{
            if t.delta(before,j.at)<0.&&t.delta(self.s,j.at)>=0.&&self.arc.cooldown<1.2{
                self.jump(t,j);break
            }
        }
    }
    fn jump(&mut self,t:&Track,j:Jump){
        let extra=if self.act.hop{self.arc.height}else{0.};
        self.act.hop=false;self.act.thrust=false;self.act.arm=0;self.act.slide=0;self.act.queued=0;
        self.drift.cancel();
        let r=t.at(self.s);
        let dir=r.dir();
        let min_speed=if t.wings(){j.glide_floor().max(57.)}else if j.across{j.span/(j.duration()-0.163)}else{16.};
        let v=self.vel.dot(dir).max(min_speed);
        self.vel=dir*v+dir.perp()*self.vel.dot(dir.perp()).clamp(-7.,7.)*0.49;
        self.yaw=r.heading()+angle_wrap(self.yaw-r.heading()).clamp(-0.19,0.19)*0.68;
        self.pitch=(j.climb*2./j.incline).atan();self.omega=0.;self.heave=0.;self.skid=0.;self.curb=0.;
        let q=&mut self.arc;
        q.airborne=DT;q.start=self.s-t.delta(self.s,j.at);q.launch=0.44;q.land=0.;q.bounty=0;q.turns=0;q.trick=0;q.chain=0;
        q.phase=0.;q.last=0;q.distance=0.;q.angles=[0.;3];q.max=0.;
        q.height=j.climb+0.024+extra;
        q.vz=j.gravity()*0.5*j.duration()+((v-61.)*0.059).clamp(-0.238,1.67);
        if t.wings(){q.vz=v*j.glide_path(0.).1+4.6;}
        if !j.across{q.vz*=((v+12.)/47.).clamp(0.61,1.08);}
    }
    // Dirt crests have a continuous landing zone. Pressing S trades
    // distance for an early touchdown and a shorter braking run.
    fn flight_rate(&self,t:&Track,speed:f32)->f32{
        let dive=if t.gravel(){0.38*self.brake}else{0.};
        air_rate(t,speed)*(1.+dive)
    }
    pub(super) fn airborne(&mut self,t:&Track,input:Input,assist:Assist,rain:f32){
        let Some(j)=t.features.jumps.iter().find(|j|t.delta(j.at,self.arc.start).abs()<2.5).copied()else{
            self.arc=Rush::default();return
        };
        self.scrape=(self.scrape-DT*6.).max(0.);
        self.impact=(self.impact-DT*2.3).max(0.);
        self.contact_age=(self.contact_age+DT).min(2.);
        self.invuln=(self.invuln-DT).max(0.);self.recovery=(self.recovery-DT).max(0.);
        self.launch=(self.launch-DT).max(0.);
        self.shift=(self.shift-DT).max(0.);
        self.gas=follow(self.gas,input.gas,13.);
        self.brake=follow(self.brake,input.stop,13.);
        let powered=input.gas>0.15&&input.stop<0.24&&!self.boost_empty&&self.energy>0.;
        let thrust=powered&&input.boost;
        self.act.thrust=powered;
        self.boost=follow(self.boost,if thrust{1.}else if powered{0.49*self.gas}else{0.},14.);
        let draw=if thrust{-0.224*self.mods.tune.boost()}else if powered{-0.064}else{0.026};
        self.energy=(self.energy+DT*draw).clamp(0.,1.);
        if self.energy==0.{self.boost_empty=true;}else if self.energy>0.06{self.boost_empty=false;}
        if t.wings(){self.glide(t,j,input,assist,rain);return}
        let lane=self.lane;
        let old=t.at(self.s);
        let forward=old.dir();let gravity=j.gravity();
        let mut v=self.vel.dot(forward).max(8.);
        let control=if j.across{1.}else{0.55};
        let mut side=self.vel.dot(forward.perp());
        let goal=j.ring();
        let ring_gap=t.delta(goal,self.s);
        let rate=self.flight_rate(t,v);
        let time_left=self.arc.remaining(gravity,j.climb)/rate;
        let align=if j.across&&ring_gap>0.{j.side}else{t.at(self.s+v*time_left*0.82).line*0.54};
        let auto=((align-lane)*2.4).clamp(-7.,7.);
        let stick=if input.ai{auto}else{
            let manual=if input.slide{0.}else{input.turn};
            let guide=if assist.steer==2&&manual.abs()<0.06{if j.across&&ring_gap>0.{0.18}else{0.43}}else{0.};
            manual*11.8*control+guide*auto
        };
        side=follow(side,stick,if j.across{3.26}else{2.08});
        let mut drag=1.112+0.00013*v*v;
        if !j.across{drag+=0.964;}
        // The lip accelerator and the magnetic guide prevent a slow restart
        // or a side impact from leaving the car stranded over open sky.
        let d_to_deck=t.delta(j.exit(),self.s);
        let safe=self.safe(t,rain);
        if (input.ai||assist.brake)&&d_to_deck<5.&&v>safe{
            drag+=((v-safe)*1.6).min(15.);
        }
        let brake=if j.across{8.21}else{8.21+16.72*((v-29.)/48.).clamp(0.,1.)};
        let dv=self.jets(t,powered,v)-drag-self.brake*brake;
        v=(v+dv*DT).clamp(4.,SAFETY_LIMIT);
        if j.across&&d_to_deck>0.{v=v.max(((d_to_deck+5.2)*(1.-lane*old.curve).clamp(0.82,1.22)/time_left.max(0.05)).min(86.));}
        self.s+=DT*v/(1.-lane*old.curve).clamp(0.82,1.22);
        self.lane+=side*DT;
        let margin=t.wall-1.59;
        if self.lane.abs()>margin{self.lane=self.lane.signum()*margin;side*=-0.29;}
        let road=t.at(self.s);
        self.vel=road.dir()*v+road.dir().perp()*side;
        let desired=road.heading()+side.atan2(v)*0.76;
        self.yaw=angle_wrap(self.yaw+angle_wrap(desired-self.yaw)*DT*6.8);
        self.omega=follow(self.omega,v*road.curve,4.);
        self.steer=follow(self.steer,side*0.013,9.);
        self.rpm=follow(self.rpm,(0.57+0.42*self.gas)*self.spec().redline,4.);
        self.axle=(self.axle+v*DT/0.35).rem_euclid(TAU);
        self.roll=follow(self.roll,-side*0.011,5.6);
        self.lat_g=follow(self.lat_g,side*0.061,3.);
        self.lon_g=follow(self.lon_g,dv*0.051,3.);
        self.pitch=follow(self.pitch,(self.arc.vz*rate).atan2(v).clamp(-0.41,0.41)*0.77,6.2);
        let q=&mut self.arc;
        q.distance=self.s-q.start;
        q.airborne+=DT;
        q.turn_for(input,time_left,self.style);
        let elapsed=rate*DT;
        q.height+=(q.vz-0.5*elapsed*gravity)*elapsed;
        q.vz-=gravity*elapsed;
        q.max=q.max.max(q.height-j.climb);
        if j.across&&q.chain==0&&ring_gap>0.&&t.delta(goal,self.s)<=0.{
            let rel=vec2((self.lane-j.side)/6.34,(q.height-j.climb-j.altitude())/6.42);
            if rel.length()<1.{
                q.chain=1;q.rings=q.rings.saturating_add(1);
                self.energy=(self.energy+0.21).min(1.);
            }
        }
        let arrived=(!j.across||t.delta(self.s,j.exit())>=0.)&&q.height<=t.elevation(self.s)&&q.vz<0.;
        if arrived||q.airborne>5.4{
            q.bounty=((q.turns*9+if q.chain>0{16}else{0})+if q.distance>135.{7}else{3}).min(72);
            q.jumps=q.jumps.saturating_add(1);q.tricks=q.tricks.saturating_add(q.turns as u16);
            q.height=0.;q.airborne=0.;q.phase=0.;q.trick=0;q.angles=[0.;3];
            q.impact=(-q.vz/24.).clamp(0.23,1.);q.land=2.;q.vz=0.;
            self.energy=(self.energy+q.bounty as f32*0.01).min(1.);
            if q.turns>0||q.chain>0{
                q.pad=q.pad.max(0.621+q.turns as f32*0.227+if q.chain>0{0.419}else{0.}).min(1.95);
            }
            self.pitch=self.pitch.clamp(-0.102,0.102);
            self.boost_empty=false;
        }else{q.height=q.height.max(t.elevation(self.s)+0.002);}
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::track::*;
    #[test]
    fn all_tricks_and_safe_decks(){
        let mut worst=1000f32;
        let mut jumps=0;
        for reverse in [false,true]{
            let t=Track::new(SKYBREAK,reverse);
            for (k,jump) in t.features.jumps.iter().enumerate(){
                for (i,speed) in [3.,42.,61.,85.,115.,156.,203.].into_iter().enumerate(){
                    for (model,trick) in [-3,-2,-1,1,2,3i8].into_iter().enumerate(){
                        let mut car=Car::new(model,0);
                        car.set_pose(&t,jump.at-0.05,jump.side,speed);
                        car.energy=1.;
                        let mut turns=0;
                        let mut seen=false;
                        let mut high=0f32;
                        for step in 0..720{
                            let input=Input{gas:1.,slide:step>=10&&car.arc.turns==0,
                                stop:if trick== -2&&step>=10{1.}else{0.},
                                turn:if step<10||trick.abs()==2{0.}else{trick.signum()as f32},
                                boost:trick.abs()==3, ..Default::default()};
                            car.tick(&t,input,Assist::default(),if i%2==0{0.}else{1.});
                            assert!(car.arc.valid(),"flight {k}/{model}/{i} step {step} {:?}",car.arc);
                            turns=turns.max(car.arc.turns);
                            high=high.max(car.arc.height);
                            if car.flying(){
                                seen=true;
                                let display=crate::camera::transforms(&t,&car).1;
                                assert!(display.is_finite()&&(display.determinant()-1.).abs()<0.002);
                                if car.arc.trick!=0{assert_eq!(car.arc.trick,trick);}
                            }else if seen{break}
                        }
                        assert!(seen&&!car.flying(),"jump {k} v={speed} did not end");
                        assert_eq!(turns,1);assert_eq!(car.arc.tricks,1);
                        assert_eq!(car.arc.angles,[0.;3]);
                        assert!(car.arc.land>1.98&&car.arc.bounty>=16&&car.arc.pad>0.68);
                        let gap=t.delta(car.s,jump.exit());
                        worst=worst.min(gap);
                        assert!(gap>=4.&&high>jump.climb+6.,"jump {k} v={speed} arc {:?}",car.arc);
                        jumps+=1;
                    }
                }
            }
        }
        println!("flight launches {jumps} minimum landing margin {worst:0.1}m");
    }
    #[test]
    fn ring_and_control(){
        for reverse in [false,true]{
            let t=Track::new(SKYBREAK,reverse);
            for j in &t.features.jumps{
                for aim in [true,false]{
                    let mut c=Car::new(0,0);
                    let x=if aim{j.side}else{-j.side.signum()*7.2};
                    c.set_pose(&t,j.at-0.21,x,68.);
                    for _ in 0..720{
                        c.tick(&t,Input{gas:1.,..Default::default()},Assist{steer:0,..Default::default()},0.);
                        if c.arc.land>0.{break}
                    }
                    assert_eq!(c.arc.rings,aim as u16);assert_eq!(c.arc.chain>0,aim);
                    assert_eq!(c.arc.jumps,1);
                    c.set_pose(&t,j.exit()+0.002,0.,-4.);
                    c.gear=-1;
                    c.tick(&t,Input::default(),Assist::default(),0.);
                    assert!(!c.flying()&&t.jump(c.s).is_none());
                }
            }
        }
    }
    #[test]
    fn full_charge_and_braking(){
        for track in 0..TRACK_COUNT{
            let t=Track::new(track,false);
            let sample=|energy:f32,boost:bool|{
                let mut c=Car::new(1,0);
                c.set_pose(&t,6.,0.,38.);
                c.energy=energy;
                for _ in 0..144{
                    c.tick(&t,Input{gas:1.,boost,..Default::default()},Assist::default(),0.);
                }
                c
            };
            let base=sample(1.,false);
            let low=sample(0.74,true);let full=sample(0.96,true);
            let extra=(full.speed()-base.speed())*3.6;
            println!("nitro {track} +{:0.1} / +{:0.1} km/h",3.6*(low.speed()-base.speed()),extra);
            assert!(low.speed()>base.speed()+0.34&&full.speed()>low.speed()+0.43);
            assert!(full.arc.overdrive&&!low.arc.overdrive);
            assert!(extra>if t.extreme(){25.}else{6.});
            let mut b=full;
            b.brake=1.;
            assert_eq!(b.jets(&t,true,43.),0.);
        }
    }
}

#[cfg(test)]
mod flux_tests{
    use super::*;
    #[test]
    fn three_consecutive_plates_release_once(){
        for id in [crate::track::INVERSION,crate::track::QUASAR,crate::track::MERIDIAN]{
            for rev in [false,true]{
                let t=Track::new(id,rev);
                let mut c=Car::new(1,0);c.energy=0.;
                let pass=|c:&mut Car,id:usize,lane:f32|{
                    let p=t.features.pads[id];
                    c.gear=4;c.s=p.at+0.25;c.lane=lane;
                    c.after_move(&t,c.s-0.52);
                };
                pass(&mut c,0,t.features.pads[0].lane);
                assert_eq!(c.arc.chain,1);
                pass(&mut c,0,t.features.pads[0].lane);
                assert_eq!((c.arc.chain,c.arc.pads),(1,1));
                pass(&mut c,1,99.);
                assert_eq!(c.arc.chain,0);
                for i in 2..=4{
                    pass(&mut c,i,t.features.pads[i].lane);
                    assert_eq!(c.arc.chain,(i-1)as u8);
                }
                assert_eq!(c.arc.flux_drive(&t),1.);
                assert_eq!(c.energy,1.);
                let perf=c.arc.surface_push(&t);
                assert!(c.arc.valid());
                for _ in 0..270{c.begin_move(&t,Input::default())}
                assert_eq!(c.arc.flux_drive(&t),0.);
                pass(&mut c,4,t.features.pads[4].lane);
                assert_eq!(c.arc.chain,0);
                pass(&mut c,5,t.features.pads[5].lane);
                assert!(perf>c.arc.surface_push(&t)*1.91);
            }
        }
    }
}

