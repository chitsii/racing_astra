//! Grounded escapes. A brake check lets the attacker overshoot. Steering
//! off their line keeps momentum but gives up a lane. Track one real hull
//! from take-off until the roof danger has passed, even across lap zero.
use super::*;

pub const BURST:u8=132;
const DEAD:u8=0;
const STEER_L:u8=1;
const STEER_R:u8=2;
const MISS:u8=4;

#[derive(Clone,Copy,Default,Debug,PartialEq,Eq,Hash,Serialize,Deserialize)]
pub struct Evade{
    source:u8, lane:i8, intent:u8, brake:u8, entry:u8, lost:u16,
    pub burst:u8, pub count:u16,
}
impl Evade{
    pub fn valid(&self)->bool{
        self.source as usize<=GRID && self.intent<=7 && self.entry<=211 && self.burst<=BURST &&
        (self.source==DEAD || self.burst==0)
    }
    pub fn target(self)->Option<usize>{self.source.checked_sub(1).map(usize::from)}
    fn cancel(&mut self){
        *self=Self{count:self.count,burst:self.burst, ..Self::default()};
    }
    pub fn age(&mut self){
        self.burst=self.burst.saturating_sub(1);
        if self.burst==0 && self.source==DEAD {self.entry=0;self.brake=0;}
    }
    pub fn interrupt(&mut self){self.burst=0;self.cancel();}
    pub fn trail(self)->f32{(self.burst as f32/89.).min(1.)}
    // A brief, finite load on the brakes. Holding S in the clear never
    // changes normal corner entry. The tyres remain solid the whole time.
    pub fn brake_force(self,speed:f32)->f32{
        if self.source==DEAD||self.brake==0{0.}else{
            let room=((speed-self.entry as f32*0.53)*0.18).clamp(0.,1.);
            104.*room*((26.-self.brake as f32)*0.2).clamp(0.,1.)
        }
    }
    pub fn kick(&mut self,speed:f32)->f32{
        if self.burst==0{return 0.}
        let lost=(self.entry as f32-speed).clamp(0.,42.);
        if lost<0.3||self.burst<85{self.entry=0;}
        let rise=if self.entry>0{(lost*31.).min(352.)}else{0.};
        // A brake escape leaves us in the other driver's wake. Front-load
        // its boost so the newly-earned jump is useful before the next bend.
        let spring=if self.brake>=9{82.}else{59.};
        rise+spring*(self.burst as f32/BURST as f32).powi(2)
    }
}
impl Car{
    fn exposed(&self)->bool{
        self.out_tick==0&&!self.flying()&&self.invuln<=0.&&self.act.guard==0&&
        self.act.spin==0&&self.gear>0&&self.contact_age>0.08&&self.act.evade.burst==0
    }

    /// Read the same pre-step snapshot as slipstreaming. Ignore jumps on
    /// another branch, behind the pack, or heading safely over the target.
    pub(crate) fn watch_roof(&mut self,t:&Track,drivers:&[Peer],i:usize,input:Input){
        if !self.exposed(){return;}
        let me=drivers[i];
        let e=&mut self.act.evade;
        if e.source==DEAD{
            if me.spd<18. || self.brake>0.35{return}
            let mut best=100.;
            for (j,p) in drivers.iter().enumerate(){
                if !p.hop||p.ghost||p.shield||p.rising<1.||p.height<0.16||p.spd<12.{continue}
                let gap=t.delta(me.s,p.s);
                if !(-0.6..34.).contains(&gap)||(me.lane-p.lane).abs()>2.26||t.apart(me.s,me.lane,p.s,p.lane){continue}
                let eta=(p.rising+(p.rising*p.rising+2.*GRAVITY*(p.height-1.4)).max(0.).sqrt())/GRAVITY;
                let miss=(gap-(p.spd-me.spd)*eta-8.*eta*eta).abs();
                let score=miss+(p.lane-me.lane).abs();
                if miss<=6.9&&score<best{
                    best=score;
                    e.source=(j+1)as u8;
                    e.lane=(me.lane*8.).round()as i8;
                }
            }
            if e.source==DEAD{return}
        }
        if input.turn< -0.42{e.intent|=STEER_L}
        if input.turn>0.42{e.intent|=STEER_R}
        if input.stop>0.45{
            if e.brake==0{e.entry=me.spd.round()as u8;}
            e.brake=e.brake.saturating_add(1);
        }
        if e.brake>0{
            // Longitudinal retreat in 1/120 m. Reject a jump that was
            // always going to fly past, even if the driver tapped the brake.
            e.lost=e.lost.saturating_add((e.entry as f32-me.spd).clamp(0.,75.).round()as u16);
        }
    }

    /// Run only after the actual hull contacts. Never phase through a car
    /// and never award an escape when either car collided on the way down.
    pub(crate) fn resolve_roof(&mut self,t:&Track,foe:Car){
        if !self.exposed()||foe.out_tick!=0||foe.invuln>0.||foe.act.spin>0||foe.act.guard>0||
            foe.contact_age<0.06||foe.flying()&&!foe.act.hop||t.apart(self.s,self.lane,foe.s,foe.lane)||
            self.lane.abs()>t.half+0.48{
            self.act.evade.cancel();return;
        }
        if foe.act.hop&&(foe.arc.vz>=0.||foe.arc.height>1.54){return}
        let gap=t.delta(foe.s,self.s);
        let e=&mut self.act.evade;
        let line=e.lane as f32*0.125;
        let shift=self.lane-line;
        let side=(self.lane-foe.lane).abs();
        let turned=shift.abs()>1.38&&e.intent&(if shift<0.{STEER_L}else{STEER_R})!=0;
        let wide=turned&&(1.96..6.15).contains(&side)&&gap.abs()<5.1&&(foe.lane-line).abs()<2.45;
        let short=e.brake>=9&&side<2.61&&(4.1..18.5).contains(&gap)&&
            (gap-e.lost as f32*DT).abs()<4.98;
        if wide||short{e.intent|=MISS;}
        if foe.act.hop&&foe.arc.height>0.28{return;}
        let won=e.intent&MISS!=0;
        let entry=e.entry;
        let brake=e.brake;
        e.cancel();
        if won{
            e.burst=BURST;
            e.entry=entry;e.brake=brake;
            e.count=e.count.saturating_add(1);
            self.energy=(self.energy+COST+0.008).min(1.);
            self.boost_empty=false;
            self.act.dry=0;
        }
    }
}
