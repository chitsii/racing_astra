//! A reproducible reference line for advanced time-trial ghosts. The driver
//! can change its mind only 7–10 times/s. Its only outputs are the five
//! digital buttons, including lifting and pressing the throttle for nitro.
use super::*;
use crate::race::{Field,Setup};

#[derive(Clone,Copy,Default)]
pub(crate) struct Pacer{ next:i32, input:Input, taps:u8, dir:f32, attack:bool }

impl Pacer{
    pub(crate) fn at(&mut self,t:&Track,f:&Field,s:&Setup,id:usize,mode:u8,salt:i32)->Input{
        if f.tick<0{return Input::default()}
        if f.tick<self.next{return self.input}
        self.next=f.tick+12+(salt*17+f.tick*13)%6;
        let c=f.cars[id];
        let road=t.road(c.s,c.lane);
        let v=c.vel.dot(road.dir()).max(0.);
        let lateral=c.vel.dot(road.dir().perp());
        let look=(v*0.32+15.).max(22.);
        let mut target=t.road(c.s+look,c.lane).line*0.68;
        let limit=c.safe(t,s.rain());
        let mut jump=false;
        let mut counter=false;
        let mut dive=false;
        let mut pad=f32::MAX;
        let mut pad_at=0.;
        if let Some((y,weight))=c.split_target(t,look,None){target+=(y-target)*weight;}
        if mode>=1{
            for tile in &t.features.pads{
                let gap=t.delta(tile.at,c.s);
                if gap>0.&&gap<pad&&gap<v*1.24+23.&&!t.apart(c.s,c.lane,tile.at,tile.lane){
                    pad=gap;
                    pad_at=tile.lane;
                }
            }
            target+=(pad_at-target)*((v*1.19+18.-pad)/(v*0.71+12.)).clamp(0.,1.);
        }
        if c.flying()&&!c.act.hop{
            let Some(j)=t.features.jumps.iter().find(|j|t.delta(j.at,c.arc.start).abs()<2.5)else{return Input{gas:1.,..Default::default()}};
            let aim=if t.wings(){j.guidance(c.arc.distance,false).map_or(0.,|r|r.side)}else if t.delta(j.ring(),c.s)>0.{j.side}else{0.};
            let steer=aim-c.lane-lateral*0.21;
            let shorten=mode>=1&&t.gravel()&&v+2.>limit;
            self.input=Input{gas:(!shorten)as u8 as f32,stop:shorten as u8 as f32,turn:if steer.abs()>0.94{steer.signum()}else{0.},
                slide:c.arc.airborne<0.26&&c.arc.turns==0,..Default::default()};
            return self.input
        }
        let mut best=f32::MAX;
        let mut danger=false;
        if mode>=2{
            for (k,p) in f.cars[..f.count].iter().enumerate(){
                if k==id||p.invuln>0.||p.act.guard!=0||t.apart(c.s,c.lane,p.s,p.lane){continue}
                let gap=t.delta(p.s,c.s);
                let off=p.lane-c.lane;
                let diff=v-p.speed();
                if off.abs()>6.4||gap.abs()>54.{continue}
                if p.act.hop{
                    if gap.abs()<4.3&&off.abs()<2.56&&p.arc.height>1.0&&p.arc.vz<4.{
                        danger=true;
                        counter=mode>=3&&c.can_jump();
                    }
                }else if c.act.hop{
                    let left=((1.-c.arc.airborne)*0.86).max(0.);
                    let aim=gap-diff*left-7.*left*left;
                    if aim.abs()<5.&&aim.abs()<best&&off.abs()<4.6{
                        best=aim.abs();target=p.lane;
                        dive=c.arc.height>1.8&&aim< -2.8&&gap> -3.5;
                    }
                }else if gap>2.3&&v>18.&&diff> -4.{
                    let aim=gap-diff*0.85-if c.arc.held{17.}else{8.};
                    if aim.abs()<best&&aim.abs()<7.4&&c.energy>0.184&&c.can_jump()&&v<limit+7.{
                        best=aim.abs();
                        target=p.lane;
                        jump=aim.abs()<3.7&&off.abs()<2.61;
                    }else if best==f32::MAX&&gap>21.&&diff<3.&&gap<50.&&off.abs()<3.5&&pad>v*0.65{
                        target=p.lane;
                    }
                }
            }
        }
        let bend=t.turn(c.s+v*1.41,c.lane);
        let mut cap=limit;
        if mode>=4{
            for future in [0.71,1.13,1.55]{
                let next=t.approach(c.s+v*future,c.lane)*(1.-0.069*s.rain());
                cap=cap.min(next);
            }
        }
        let carve=v+3.<1.24*cap&&mode>=4&&f.time()>3.&&c.can_jump()&&!c.act.drifting()&&
            c.energy>0.33&&v>56.&&c.drift.release<0.55&&pad>v*0.79&&
            !danger&&!jump&&t.fork_at(c.s).is_none()&&(bend.abs()*v*v>29.||bend.abs()>0.004&&c.energy<0.56);
        if carve{self.dir=bend.signum();self.taps=3;}
        if !c.act.hop&&!carve{self.taps=0;}
        let hit=counter||jump||carve;
        let cash=c.drift.charge>=1.&&v<limit*1.141;
        let curve_brake=mode>=4&&c.act.drifting()&&(v>limit*1.226||v>cap*1.337&&v>limit*1.113);
        let early=mode>=4&&self.taps==0&&c.act.arm!=0&&v>limit*1.236&&c.arc.airborne>0.66;
        let mut stop=if c.act.hop{dive||early}else{curve_brake||mode>=1&&v>limit*1.048+2.12&&!hit&&!c.act.drifting()&&!cash};
        let mut gas=!stop;
        if c.act.hop&&c.energy<0.06{stop=false;}
        let want=c.energy>if self.attack{0.207}else if mode>=2{0.535}else{0.225}&&v>39.&&
            v<limit-if self.attack{6.}else{19.}&&!hit&&!c.act.hop;
        if mode>=1&&gas&&c.arc.held!=want&&self.input.gas>0.5&&!hit&&!c.act.hop{
            gas=false;
        }
        if mode>=1&&c.arc.held&&!want&&self.input.gas==0.{gas=false;}
        if mode>=2&&c.energy<0.21&&pad>v*1.58&&c.draft<0.12&&!c.act.drifting()&&!c.act.hop&&!hit&&v>48.{
            gas=false;
        }
        if !gas&&self.input.gas<0.5&&want{gas=true;}
        self.attack=want;
        let next=t.turn(c.s+v*0.12,c.lane);
        let error=target-c.lane-lateral*0.19;
        let lock=if c.act.hop{0.59}else{0.883};
        let need=(error*18.+next*v*v*lock-lateral*2.28)/c.side_power(t,s.rain(),v).max(8.);
        let mut turn=if need.abs()>0.44{need.signum()}else{0.};
        if c.act.hop&&self.taps>0&&c.arc.airborne>0.4{
            turn=if self.taps==2{0.}else{self.dir};self.taps-=1;
        }else if c.act.drifting(){
            turn=if c.drift.charge>2.8||c.act.slide_age>141||next*(c.act.slide as f32)< -0.002{0.}else if c.lane*c.act.slide as f32>t.half-3.9{-c.act.slide as f32}else{c.act.slide as f32};
        }
        self.input=Input{gas:if gas&&!stop{1.}else{0.},stop:stop as u8 as f32,
            slide:hit&&!self.input.slide,turn,..Default::default()};
        if mode==7&&let Some(ref lines)=f.special.lines{
            self.input=lines.drive(t,s,id,&c,self.input);
        }
        self.input
    }
}
