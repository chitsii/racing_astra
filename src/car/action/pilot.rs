//! Arcade rivals observe the other hulls and their charge in the same
//! snapshot. They have to lift, line up a jump and commit before takeoff.
use super::*;
use crate::race::special::Cell;

#[derive(Clone,Copy,Default)]
struct Plan{target:f32,attack:bool,dash:bool,dive:bool}

impl Car{
    fn rival_play(&self,t:&Track,cars:&[Peer],idx:usize,skill:f32,time:f32,limit:f32)->Option<Plan>{
        if idx>=cars.len()||self.act.guard>0||self.act.spin>0||time<1.08||self.gear<1{return None;}
        let me=cars[idx];
        if me.spd<12.||self.flying()&&!me.hop{return None;}
        let mut score=0.;
        let mut intent=None;
        let aggression=((skill-0.684)*2.57+self.style*0.16).clamp(0.14,0.95);
        let roll=|n:usize,rate:f32|((time*rate).floor()*0.618+self.style*5.97+n as f32*0.363).fract();
        for (j,p) in cars.iter().enumerate(){
            if j==idx||p.ghost||p.shield||t.apart(me.s,me.lane,p.s,p.lane){continue}
            let dist=t.delta(p.s,me.s);
            let lateral=p.lane-me.lane;
            let approach=(me.spd-p.spd).clamp(-45.,45.);
            if dist.abs()>53.||lateral.abs()>9.5{continue}
            let mut prefer=|value:f32,target:f32,attack:bool,dash:bool,dive:bool|{
                if value>score{
                    score=value;
                    intent=Some(Plan{target,attack,dash,dive});
                }
            };
            if me.hop{
                if p.hop||p.height>1.{continue}
                let left=(me.rising+(me.rising*me.rising+2.*GRAVITY*(me.height-1.37)).max(0.).sqrt())/GRAVITY;
                let aim=dist-approach*left-5.75*left*left;
                if aim.abs()<7.&&lateral.abs()<3.+9.*left{
                    let strike=aim< -2.&&dist> -3.6&&me.height>1.26;
                    let lane=p.lane+(p.lateral*left).clamp(-1.97,1.97);
                    prefer(52.-aim.abs()-2.*lateral.abs(),lane,false,false,strike);
                }
            }else if p.hop{
                let eta=(p.rising+(p.rising*p.rising+2.*GRAVITY*(p.height-1.36)).max(0.).sqrt())/GRAVITY;
                let crossing=dist-eta*approach;
                // Pick a defence once per visible jump. With space, some
                // drivers try to keep speed by taking a free lane. Boxed in
                // or dry, braking can put the attacker in front for a reply.
                if self.act.evade.target()==Some(j)&&p.rising<5.1&&p.height>1.43&&
                    dist.abs()<15.&&crossing.abs()<7.4&&lateral.abs()<3.4&&t.fork_cue(me.s,me.spd*0.61).is_none(){
                    let pick=(self.style*4.62+j as f32*0.188+p.hops as f32*0.382).fract();
                    let budget=if self.can_jump(){0.47}else{0.92};
                    if pick<aggression*budget{
                        let edge=if lateral.abs()>0.25{-lateral.signum()}else if me.lane>0.{-1.}else{1.};
                        let target=p.lane+edge*4.62;
                        let crowded=target.abs()>t.half-1.41||cars.iter().enumerate().any(|(k,r)|
                            k!=idx&&k!=j&&!r.ghost&&(r.lane-target).abs()<2.85&&t.delta(r.s,me.s).abs()<7.);
                        if !crowded&&pick>aggression*budget*0.24{
                            prefer(74.,target,false,false,false);
                        }else if p.rising> -2.45&&me.spd>19.&&dist<1.{
                            prefer(74.,me.lane,false,false,true);
                        }
                    }
                }
                // A driver must see the shadow, and can still be baited into
                // jumping early or fooled by a well timed burst of thrust.
                if p.height>0.46&&p.rising<5.&&dist.abs()<11.&&crossing.abs()<6.7&&lateral.abs()<3.5{
                    let interval=if skill>0.94{12}else if skill>0.845{16}else{19};
                    let observe=((time/DT).round()as usize+idx*13)%interval==0;
                    let counter=observe&&p.rising<2.1&&roll(j,0.61)<0.72*aggression&&self.can_jump()&&
                        (dist-0.135*approach).abs()<3.9&&lateral.abs()<2.55;
                    if counter{prefer(69.,p.lane,true,false,false);}
                    else if p.rising< -3.1&&roll(j,1.22)<aggression*0.8{
                        let side=if lateral.abs()>0.29{-lateral.signum()}else if me.lane>0.{-1.}else{1.};
                        prefer(28.,me.lane+side*3.08,false,false,false);
                    }
                }
            }else if dist>1.&&dist<46.&&approach> -5.&&p.spd>8.&&limit>me.spd-6.{
                let hover=dist-0.86*approach;
                let fast=hover>11.&&self.energy>0.48&&limit>me.spd+9.;
                let aim=if fast{17.3}else{if me.spd<36.{5.6}else{7.15}};
                let eager=roll(j,0.53)<(aggression+0.142+if p.fuel<COST{0.17}else{0.});
                if self.energy>COST+0.043&&eager&&(hover-aim).abs()<6.8&&lateral.abs()<6.1{
                    let aligned=lateral.abs()<2.9&&(hover-aim).abs()<(if fast{3.44}else{2.65});
                    let lane=p.lane+(p.lateral*0.317).clamp(-2.,2.);
                    prefer(24.-(hover-aim).abs()-lateral.abs(),lane,aligned,fast&&aligned,false);
                }
            }
        }
        intent
    }
    pub fn pilot(&mut self,t:&Track,peers:&[Peer],idx:usize,(skill,rain,time):(f32,f32,f32),cell:Option<Cell>)->Input{
        let r=t.road(self.s,self.lane);
        let v=self.vel.dot(r.dir()).max(0.);
        let lateral=self.vel.dot(r.dir().perp());
        let look=(v*0.347+4.).min(49.);
        let width=t.half-1.32;
        let route=self.split_target(t,look,None);
        let pick=route.map_or(self.lane,|r|r.0);
        let goal=t.road(self.s+look,pick);
        let mut limit=self.safe(t,rain)*(skill*0.68+0.366).clamp(0.68,1.12);
        let mut target=goal.line*0.43+0.77*(self.style*6.78+self.s*0.0082).sin();
        if let Some((x,w))=route{target+=(x-target)*w;}
        let under=self.act.hop;
        if !self.flying(){
            if let Some(cell)=cell{
                let d=cell.s-self.s;
                let reach=((v*1.37+46.-d)/(v*0.79+21.)).clamp(0.,1.);
                if d>=0.{
                    let desire=cell.target(self.lane*0.71+target);
                    target+=(desire-target)*reach*reach*(3.-2.*reach)*((skill-0.57)*3.8).clamp(0.47,1.);
                }
            }else if self.energy<0.751&&self.style<0.911{
                let mut near=v*1.22+36.;
                for pad in &t.features.pads{
                    let d=t.delta(pad.at,self.s);
                    if d<0.||d>near||t.apart(self.s,self.lane,pad.at,pad.lane)||
                        (route.is_some()&&pad.lane*pick<0.&&t.divider(pad.at)>0.1){continue;}
                    near=d;
                    let w=((v*1.13+23.-d)/(v*0.81+8.)).clamp(0.,1.);
                    target+=(pad.lane-target)*w;
                }
            }
        }
        let race=peers.len()>=2&&time>1.1;
        let risk=((skill-0.813)*4.52+0.24*self.style).clamp(0.,0.97);
        let future=self.s+v*1.41;
        let corner_ahead=t.turn(future,pick);
        let probability=(self.style*31.722+(future/117.).floor()*0.638).fract();
        let carve=race&&risk>probability&&v>42.&&self.energy>0.31&&self.can_jump()&&
            !self.act.drifting()&&self.drift.release<0.48&&self.arc.land<1.21&&
            corner_ahead.abs()*v*v>33.&&self.lane.abs()<width-1.81&&
            t.fork_cue(self.s,v*1.46).is_none()&&
            !t.features.jumps.iter().any(|j|t.delta(j.at,self.s)>0.&&t.delta(j.at,self.s)<v*1.5)&&
            !t.features.pads.iter().any(|p|t.delta(p.at,self.s)>0.&&t.delta(p.at,self.s)<v*0.81)&&
            !peers.iter().enumerate().any(|(k,p)|k!=idx&&(p.s-self.s).abs()<9.&&(p.lane-self.lane).abs()<3.7);
        let mut strike=carve;
        let mut dash=false;
        let mut dive=false;
        let mut fighting=false;
        if let Some(p)=self.rival_play(t,peers,idx,skill,time,limit){
            target=p.target;
            strike=p.attack;dash=p.dash;dive=p.dive;fighting=true;
            self.avoid_timer=0.;
        }else if idx<peers.len()&&peers.len()>1&&self.recovery<=0.&&!self.flying(){
            (target,limit)=self.plan_traffic(t,peers,idx,target,limit,width);
        }
        if time<1.32{target=self.lane;}
        target=self.fence_aim(t,look,target.clamp(-width,width));
        let heading=self.lane;
        let next=self.s+v*0.058;
        let k=t.turn(next,pick);
        let k=if t.magnetic(){k}else{k/(1.-k*heading).clamp(0.7,1.37)};
        let drift=self.act.drifting();
        let corner=k*v*v*if under{0.49}else if drift{0.62}else{0.874};
        let steer=self.side_power(t,rain,v)*if under{0.83}else if drift{1.23}else{1.};
        let control=((target-heading)*15.2-lateral*3.64).clamp(-53.,53.);
        let mut turn=(corner+control)/steer.max(1.);
        if drift{
            let dir=self.act.slide as f32;
            // Match the tyre angle generated by the drift, then hold or
            // countersteer it using the same inputs a driver has.
            let base=if dir*corner>0.{(corner/steer.max(1.)).clamp(-1.,1.)}else{0.};
            let lock=turn-base;
            turn=if lock*dir>=0.{lock/0.19}else{lock/0.42};
            let active=self.drift.charge<2.945&&self.act.slide_age<160&&self.lane.abs()<width-0.65;
            if !active{turn=0.;}else if turn.abs()<0.27{turn=0.31*dir;}
            limit*=1.+0.189*risk;
        }else if race&&under&&!fighting&&self.act.spin==0&&skill>0.835&&self.lane.abs()<width-1.78{
            // Two distinct taps while airborne. A late evasive move cancels
            // the setup, just as it would for the player.
            let elapsed=self.arc.airborne;
            let dir=t.turn(self.s+v*(1.35-elapsed),self.lane);
            if dir.abs()*v*v>17.&&self.act.arm==0&&(0.375..=0.802).contains(&elapsed){
                turn=if (0.442..=0.516).contains(&elapsed)||elapsed>0.699{dir.signum()*0.63}else{0.};
            }
        }
        if v<1.&&time>2.{self.stuck+=DT;}else{self.stuck=0.;}
        if self.stuck>1.68{self.recover(t);}
        // Anticipate a braking zone, but never erase earned speed on a
        // straight. A rival with no fuel can still race on engine power.
        let motor=self.top(t)*((skill-0.758)*2.38+0.927).clamp(0.66,1.6);
        if limit>motor&&motor<self.top(t)&&!self.flying(){limit=motor;}
        let err=limit-v;
        let air=self.flying();
        let power=if v<4.{1.}else{(0.24+0.226*err).clamp(0.,1.)};
        let stop=if strike{0.}else if dive{1.}else{(-0.295*err).clamp(0.,1.)};
        let skill_boost=skill>0.755&&power>0.77&&self.act.spin==0;
        let room=limit-v>if self.arc.held{2.9}else{10.};
        let boost=if under{self.arc.held&&self.energy>0.027}
            else if strike{dash}
            else if skill_boost&&room&&v>27.{
                if self.arc.held{self.energy>if peers.is_empty(){0.036}else{0.181}}
                else{self.energy>if peers.is_empty(){0.305}else{0.522-0.22*(skill-0.85)}&&self.arc.cooldown<=0.16}
            }else{false};
        let gas=if strike||air&&err> -4.{1.}else{power};
        Input{turn:turn.clamp(-1.,1.),gas,stop,slide:strike,boost,ai:true,analog:true,..Default::default()}
    }
}
