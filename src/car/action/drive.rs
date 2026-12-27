//! The driver controls thrust, braking and lateral acceleration. Road-frame
//! dynamics keep the same steering law on a valley floor and on an inverted
//! bridge, without steering the car onto a pre-recorded racing line.
use super::*;
use std::f32::consts::TAU;

pub(in crate::car) const SAFETY_LIMIT:f32=210.;
pub(super) const DRAG:f32=4.24;
impl Car{
    pub(super) fn grip_factor(&self,t:&Track,rain:f32)->f32{
        let spec=self.spec();let tune=self.mods.tune;
        let fresh=if t.gravel(){0.854-0.088*t.water(self.s)}else if t.magnetic(){1.12}else{1.};
        let surface=(1.-rain*0.134)*fresh;
        surface*spec.mu/1.318*(1.+tune.response()*0.38+tune.downforce(spec)*43.-0.022)
    }
    pub(crate) fn side_power(&self,t:&Track,rain:f32,v:f32)->f32{
        (41.+0.238*v.min(115.))*self.grip_factor(t,rain)*(v*0.0667).clamp(0.22,1.)
    }
    pub(super) fn top(&self,t:&Track)->f32{
        let k=[1.,0.981,1.026,0.967,1.007,1.035][self.model];
        let tune=self.mods.tune;
        let track=if t.gravel(){0.876}else if t.extreme(){1.092}else{1.};
        71.4*k*track/tune.ratio().powf(0.548)
    }
    fn gears(&mut self,v:f32,input:Input,assist:Assist)->(f32,f32){
        let sp=self.spec();
        let tune=self.mods.tune;
        if self.gear>0&&v.abs()<0.56&&input.stop>0.4&&input.gas<0.1&&!input.ai&&!self.flying(){
            self.rev+=DT;
            if self.rev>=0.33{self.gear=-1;self.rev=0.;}
        }else{self.rev=0.;}
        if self.gear<0&&input.gas>0.&&v>=-0.62{self.gear=1;}
        let (gas,stop)=if self.gear<0{(input.stop,input.gas)}else{(input.gas,input.stop)};
        let gas=gas*(1.-stop*1.6).max(0.);
        self.gas=follow(self.gas,gas,23.);
        self.brake=follow(self.brake,stop,32.);
        let limiter=|g:i32|if g<1{57.}else{sp.gears[(g-1)as usize]/tune.ratio()*0.93};
        let mph=v.abs()*3.6;
        let mut ratio=mph/limiter(self.gear);
        if self.shift<=0.&&self.gear>0{
            let auto=!assist.manual||input.ai;
            let up=if auto{ratio>0.967}else{input.up};
            let down=if auto{ratio<0.582&&mph<limiter(self.gear-1)*0.865}else{input.down&&mph<limiter(self.gear-1)*1.031};
            if up&&self.gear<7{self.gear+=1;self.shift=0.103;}
            else if down&&self.gear>1{self.gear-=1;self.shift=0.071;}
            ratio=mph/limiter(self.gear);
        }
        let on_limit=(ratio-1.).max(0.);
        let rpm=(ratio.min(1.)*sp.redline).max(1000.+self.gas*2660.+self.skid*550.);
        let flutter=if on_limit>0.01{1.-0.046*(0.5+0.5*(self.axle*3.).sin())}else{1.};
        self.rpm=follow(self.rpm,rpm*flutter,32.);
        let clutch=if assist.manual&&!input.ai&&self.gear<7&&ratio>1.{0.}
            else if self.shift>0.032{0.58}else{1.};
        (clutch,if self.gear<0{-1.}else{1.})
    }

    /// Acceleration under its own power is always possible. Launching, air
    /// thrust and sustained nitro all spend the same remaining charge. There
    /// is no extra pool for a defensive jump.
    fn thrust(&mut self,input:Input,t:&Track,v:f32,clutch:f32,sign:f32,rain:f32)->f32{
        let hop=self.act.hop;
        let drift=self.act.drifting();
        let spec=self.spec();
        let tune=self.mods.tune;
        let attack=((1510.-spec.mass)/380.).clamp(0.,1.);
        let jet=tune.boost();
        if self.energy<=0.0001{self.boost_empty=true;}
        if self.energy>=0.054{self.boost_empty=false;}
        let power=input.gas>0.17&&input.stop<0.2&&self.act.spin==0&&sign>0.;
        let fire=power&&input.boost&&!self.boost_empty&&(v>1.6||hop);
        let air=hop&&power&&!self.boost_empty;
        self.act.thrust=air;
        let burst=if fire{1.}else if air{0.62}else{0.};
        self.boost=follow(self.boost,burst,17.);
        let draft=self.draft;
        let burn=if fire&&hop{(1.-((self.arc.airborne-0.16)/0.14)).clamp(0.,1.)}else{0.};
        let charge=if self.act.spin>0{0.18}
        else if hop{if fire{-(0.32+0.40*burn)*jet}else if air{-0.134}else{0.}}
        else if self.wall_scrape(){0.}
        else if fire{-0.31*jet}
        else if self.brake>0.08&&v>4.{0.48*self.brake*(v/48.).clamp(0.12,1.)}
        else if self.gear<0{0.012}
        else if self.gas<0.15{if v>5.{0.145}else{0.066}}
        else{
            let spent=if v<self.top(t)*0.97{0.013}else{0.003};
            0.139*draft+if drift{0.091}else{0.}-spent*self.gas
        };
        self.energy=(self.energy+DT*charge).clamp(0.,1.);
        if self.energy<=0.0001{self.boost_empty=true;self.arc.overdrive=false;}
        let fade=(1.-(v.max(0.)/SAFETY_LIMIT).powi(4)).clamp(0.,1.);
        let drag=tune.drag(spec);
        let base=if hop{0.143}else{0.33+drag*v.abs()*v.abs()*0.17};
        let drive=(0.77+0.23*(self.energy/0.12).clamp(0.,1.))*clutch;
        let grit=if t.gravel(){0.88-rain*0.079}else{1.-rain*0.05};
        let overrun=self.arc.overdrive;
        let top=if sign<0.{14.94}else{self.top(t)};
        let r=(v*sign/top).clamp(0.,1.);
        let accel=if sign<0.{10.}else{15.84+2.81*attack+spec.kw*0.0035};
        let push=accel*drive*tune.ratio()*(1.-r.powi(3)).max(0.)*grit;
        let spool=if v*sign<top+0.2{base.min(1.)}else{0.};
        let launch=(self.launch*1.94).min(1.);
        let mut ax=(push+spool)*self.gas*sign*(1.+0.36*launch)*if hop{0.68}else{1.};
        let resistance=(1.+(v/133.).powi(2)*0.61).recip();
        let extra=if fire{(if hop{26.3+59.*burn}else{22.31})*jet*if overrun{1.23}else{1.}}
            else if air{15.3*self.gas}else{0.};
        let strip=self.arc.surface_push(t);
        let energy=if power{extra+draft*16.37+strip
            +self.arc.sky_burst()*4.7}else{0.};
        ax+=fade*resistance*energy;
        if power{ax+=self.act.evade.kick(v)*fade;}
        let rolling=base*(1.-draft*0.54)+if drift{1.34}else{0.};
        let brake=if hop{5.8}else{38.24*grit*(1.+(tune.front()-spec.front-0.12)*0.48)};
        ax-v.signum()*(rolling+(brake+if hop{0.}else{self.act.evade.brake_force(v)})*self.brake)
    }
    fn wall_scrape(&self)->bool{self.rail&&self.contact_age<0.12}
    fn begin_step(&mut self){
        self.scrape=(self.scrape-DT*6.).max(0.);
        self.contact_age=(self.contact_age+DT).min(2.);
        self.invuln=(self.invuln-DT).max(0.);
        self.recovery=(self.recovery-DT).max(0.);
        self.shift=(self.shift-DT).max(0.);
        self.impact=(self.impact-2.3*DT).max(0.);
        self.launch=(self.launch-DT).max(0.);
    }
    fn powerslide(&mut self,input:Input,speed:f32){
        if !self.act.drifting(){return;}
        let a=&mut self.act;
        let pedal=input.turn*a.slide as f32;
        a.slide_age=a.slide_age.saturating_add(1);
        if pedal.abs()>0.26{a.exit=a.exit.max(23);}
        if a.exit==0||a.slide_age>=219||speed<10.||a.hop||self.gear<0||self.scrape>0.14{
            if speed<10.||self.scrape>0.14{self.drift.cancel();}
            a.slide=0;a.exit=0;
        }
    }
    pub(in crate::car) fn road_step(&mut self,t:&Track,mut input:Input,assist:Assist,rain:f32){
        self.begin_step();
        let last=self.s;
        let lane=self.lane;
        let road=t.road(last,lane);
        let u=road.dir();
        let spec=self.spec();
        let v=self.vel.dot(u);let lateral=self.vel.dot(u.perp());
        let speed=v.abs();
        let (stride,curve)=if t.magnetic(){let (stride,bend)=t.magnetic_step(last,lane);(stride,bend/stride)}
            else{let stride=((1.-lane*road.curve)*t.branch_scale(last,lane)).clamp(0.7,1.43);(stride,road.curve/stride)};
        self.powerslide(input,v);
        let drift=self.act.drifting();
        let air=self.act.hop;
        let side_power=self.side_power(t,rain,speed);
        let demand=curve*v*v;
        if assist.brake&&!input.ai&&!drift&&!air&&v>14.{
            let limit=self.safe(t,rain);
            input.stop=input.stop.max(((v-limit)*0.29).clamp(0.,1.)*0.81);
        }
        let (clutch,sign)=self.gears(v,input,assist);
        let ax=self.thrust(input,t,v,clutch,sign,rain);
        let slip=((lane.abs()-t.half-0.47)*1.03).clamp(0.,1.);
        let rough=if air{0.}else{slip};
        self.curb=if air{0.}else{((lane.abs()-t.half+1.03)*2.32).clamp(0.,1.)*(1.-rough)*(speed/16.).min(1.)};
        let steer=if input.analog&&!input.ai{input.turn*(0.7+0.3*input.turn.abs())}else{input.turn};
        let k=if steer.abs()>0.02{if input.analog{19.}else{13.1}}else{18.};
        self.steer_cmd=follow(self.steer_cmd,steer,k);
        let steer=self.steer_cmd*sign;
        let mut driver=steer;
        if !input.ai&&assist.steer>=1&&v>8.&&self.act.spin==0{
            // Assist damps the driver's own lock and prevents vibration along
            // narrow dividers. It never initiates a corner with the keys up.
            let heavy=(demand.abs()/side_power).min(1.);
            if assist.steer==2&&steer*demand>0.{
                let target=(demand*0.874/side_power).clamp(-1.,1.);
                let guide=(0.47*heavy+0.1)*(steer.abs()*2.).min(1.);
                driver+=(target-driver)*guide;
            }
            let margin=t.wall-1.12;
            let predict=lane+lateral*0.19;
            let danger=((predict.abs()-margin+2.54)*0.36).clamp(0.,1.);
            if driver*predict>0.{driver*=1.-danger*0.74;}
        }
        if assist.steer==2&&!input.ai&&v>16.&&self.act.spin==0{
            // Ease a near-centre approach onto the chosen leg. The sign
            // comes from the player's line. Do not switch a committed fork.
            let range=v*0.55+14.;
            if let Some((fork,d))=t.fork_cue(last,range){
                let projected=lane+lateral*0.24;
                let side=if d<=0.{lane.signum()}else if lane.abs()>1.67{lane.signum()}
                    else if projected.abs()>0.35{projected.signum()}else if steer.abs()>0.19{steer.signum()}else{-fork.high};
                let protect=((2.84-side*projected)/1.43).clamp(0.,1.)
                    *((range-d)/(0.36*range)).clamp(0.,1.)*((fork.len()+d)/range).clamp(0.,1.);
                let minimum=(demand*0.874/side_power*side+0.75).min(1.);
                driver+=side*(minimum-side*driver).max(0.)*protect;
            }
        }
        let power=if air{0.83}else if drift{1.23}else{1.};
        let drag=if air{3.84}else if drift{4.12}else{DRAG};
        // A loaded outside tyre starts to wash wide; clean threshold
        // braking or a deliberate drift restores turning authority.
        let compensation=if air{0.49}else if drift{0.62}else{0.874};
        let load=(demand*compensation).clamp(-148.,148.)*if self.act.spin>21{0.08}else{1.};
        let bite=side_power*power*(1.-rough*0.17)*(1.+0.19*self.brake);
        let wash=((load.abs()/bite-1.)*1.52).clamp(0.,1.);
        let traction=bite*(1.-0.215*wash);
        let turn=if drift{
            let inside=self.act.slide as f32*load>0.;
            let angle=if inside{(load/traction).clamp(-1.,1.)}else{0.};
            let tighten=if steer*self.act.slide as f32>=0.{0.19}else{0.42};
            (angle+driver*tighten).clamp(-1.,1.)
        }else{driver};
        let turn_grip=if self.act.spin>21{0.}else{turn*traction};
        let mut side=lateral+(turn_grip-load-lateral*drag*(1.-0.32*wash))*DT;
        let max_side=(speed*0.68).min(18.+12.*wash);
        side=side.clamp(-max_side,max_side);
        let grade=-road.f.y*2.57*sign_correct(speed);
        let wall_loss=if self.wall_scrape()&&self.act.wall_grace>0&&(self.lane.abs()>t.wall-1.61||t.divider(self.s)>0.83&&self.lane.abs()<1.98){10.4}else{0.};
        let abuse=(load.abs()-traction).max(0.)*0.33;
        let loss=rough*(5.7+speed*0.12)+abuse+wall_loss;
        let mut ahead=(v+DT*(ax+grade-v.signum()*loss)).clamp(-16.,SAFETY_LIMIT);
        if ahead*v<0.&&v*sign>0.||v.abs()<0.19&&self.gas<0.08||v*sign<=0.&&self.brake>0.1&&v.abs()<0.35{ahead=0.;}
        if self.act.spin>21{side*=0.972;}
        self.s+=DT*(v+ahead)*0.5/stride;
        let next=lane+(lateral+side)*DT*0.5;
        self.lane=if t.divider(self.s)>0.001&&lane*next<0.{lane.signum()*0.0001}else{next};
        let new=t.road(self.s,self.lane);
        let axis=new.dir();
        self.vel=axis*ahead+axis.perp()*side;
        let lean=if drift{self.act.slide as f32*(0.33+0.12*steer.abs())}
            else if air{0.043*steer+0.095*self.act.arm as f32}else{0.04*steer};
        let drift_angle=side.atan2(speed.max(8.));
        let local=(drift_angle*0.87+lean*sign_correct(speed)).clamp(-0.76,0.76);
        let old=angle_wrap(self.yaw-road.heading());
        let face=follow(old,local,if drift{14.}else{13.});
        self.yaw=angle_wrap(new.heading()+face);
        self.omega=follow(self.omega,(curve*ahead+(face-old)/DT).clamp(-3.6,3.6),15.);
        self.steer=follow(self.steer,(steer*(0.155+0.127*(1.-speed/57.).clamp(0.,1.))+curve*spec.base).clamp(-0.52,0.52),19.);
        self.lat_g=follow(self.lat_g,((turn_grip+(0.30*demand)-lateral*drag)/24.).clamp(-3.,3.),11.);
        self.lon_g=follow(self.lon_g,(ax/14.).clamp(-2.74,2.74),13.);
        self.roll=follow(self.roll,if air{(-steer*0.143).clamp(-0.14,0.14)}else{(-self.lat_g*0.039).clamp(-0.081,0.081)},11.);
        let pitch=if air{(self.arc.vz*0.0144).clamp(-0.226,0.177)}else{(self.lon_g*0.027).clamp(-0.065,0.042)};
        self.pitch=follow(self.pitch,pitch,14.);
        self.heave=if air{0.}else{(self.s*4.).sin()*self.curb*0.016+(self.s*2.71).sin()*rough*0.015};
        self.slip=follow(self.slip,if drift{0.95}else{((side.abs()-8.)/9.).clamp(0.,1.)},16.);
        self.skid=if air{0.}else{
            let peel=if v<14.&&v>0.{self.gas*0.43}else{0.};
            follow(self.skid,self.slip.max(peel).max(self.brake*(speed/70.).min(0.77)),14.)
        };
        self.axle=(self.axle+ahead*DT/0.35).rem_euclid(TAU);
        self.wall(t);
        if air{self.step_hop(input);}
        input.slide=drift;
        self.track_drift(t,last,input);
        self.after_move(t,last);
    }
}
