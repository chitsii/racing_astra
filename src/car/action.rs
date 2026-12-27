//! Arcade handling and airborne combat. Every choice, including the button
//! edges, is a function of the same 120 Hz input stream on both peers.
use super::*;
mod drive;
pub mod evade;
pub(super) use drive::SAFETY_LIMIT;
pub(super) mod duel;
mod pilot;
pub(crate) mod pacer;
#[cfg(test)] mod tests;
#[cfg(test)] mod lab;
#[cfg(test)] mod keys;

pub const COST:f32=0.15;
pub const GRAVITY:f32=25.2;
const LIFT:f32=12.36;
pub const SPIN:u8=66;
pub const GUARD:u8=185;
pub const RISE:u8=45;
const GAS:u8=1;
const PRESS:u8=2;
const LEFT:u8=4;
const RIGHT:u8=8;
const BOOST:u8=16;
const UP:u8=32;
const DOWN:u8=64;
const AIR_TAP:u8=128;

#[derive(Clone,Copy,Default,Debug,PartialEq,Eq,Hash,Serialize,Deserialize)]
#[repr(u8)]
pub enum Clash{
    #[default] None,
    Stomp, Upper, Crushed, Launched,
}
impl Clash{
    pub fn scored(self)->bool{matches!(self,Self::Stomp|Self::Upper)}
}

/// Counters in ticks, not wall time. No additional bytes are needed in
/// normal input datagrams, including for W re-press and air steering taps.
#[derive(Clone,Copy,Default,Debug,PartialEq,Eq,Hash,Serialize,Deserialize)]
pub struct Action{
    buttons:u8, lift_wait:u8, gas_wait:u8, pub(super) queued:u8,
    pub hop:bool, pub thrust:bool, pub dry:u8,
    pub arm:i8, pub slide:i8, pub slide_age:u8, pub exit:u8,
    pub spin:u8, pub guard:u8, pub clash:Clash, pub flash:u8,
    pub combo:u8, pub stomps:u16, pub uppers:u16, pub taken:u16, pub hops:u16,
    pub wall_grace:u8, pub evade:evade::Evade,
}
impl Action{
    pub fn valid(&self)->bool{
        self.evade.valid()&&self.gas_wait<=34&&self.lift_wait<=30&&self.queued<=15&&self.dry<=90&&
        (-1..=1).contains(&self.arm)&&(-1..=1).contains(&self.slide)&&self.exit<=69&&
        self.spin<=SPIN&&self.guard<=GUARD&&self.flash<=137&&self.wall_grace<=48&&
        (self.flash==0)==(self.clash==Clash::None)&&
        (self.spin==0||self.guard>=self.spin&&matches!(self.clash,Clash::Crushed|Clash::Launched))&&
        (self.arm==0||self.hop)&&(!self.hop||self.slide==0)
    }
    pub fn spin_angle(&self)->f32{
        if self.spin==0{return 0.}
        let u=1.-self.spin as f32/SPIN as f32;
        let flip=if self.clash==Clash::Launched{-1.}else{1.};
        flip*std::f32::consts::TAU*(u+0.75*u*(1.-u))
    }
    pub fn on_rise(&self)->bool{self.hop&&self.spin==0&&self.guard==0}
    pub fn drifting(&self)->bool{self.slide!=0}
    pub fn ready(&self)->bool{!self.hop&&self.lift_wait==0&&self.spin==0}
    fn age(&mut self){
        self.evade.age();
        for x in [&mut self.lift_wait,&mut self.gas_wait,&mut self.queued,&mut self.dry,
            &mut self.exit,&mut self.spin,&mut self.guard,&mut self.flash,&mut self.wall_grace]{
            *x=x.saturating_sub(1);
        }
        if self.flash==0{self.clash=Clash::None;self.combo=0;}
    }
}

impl Car{
    pub fn can_jump(&self)->bool{
        self.act.ready()&&!self.flying()&&self.gear>0&&self.energy>=COST&&self.out_tick==0
    }
    pub fn rising(&self)->bool{
        self.act.on_rise()&&self.arc.vz>0.&&self.arc.airborne<=RISE as f32*DT
    }
    // These are reserves, not a promise that the other driver is grounded.
    pub fn fuel_bars(&self)->u8{
        if self.energy<COST{0}else if self.energy<2.*COST{1}else{2}
    }
    pub fn fuel_color(&self)->u32{
        [0x414954,0xff812b,0x27dcff][self.fuel_bars() as usize]
    }
    pub(super) fn input_edges(&mut self,mut v:Input)->Input{
        let a=&mut self.act;
        a.age();
        let gas=v.gas>0.53&&v.stop<0.12;
        let left=v.turn< -0.42;
        let right=v.turn>0.42;
        let old=a.buttons;
        let held=|key:u8|old&key!=0;
        let prior=held(GAS);
        let edge=v.slide&&!held(PRESS);
        let tap=if right&&!held(RIGHT){1}else if left&&!held(LEFT){-1}else{0};
        if v.stop>0.12||v.ai||a.spin!=0{a.gas_wait=0;}
        else if prior&&!gas{a.gas_wait=29;}
        let reapply=gas&&(held(BOOST)||!prior&&a.gas_wait>0)&&!v.ai;
        v.boost|=reapply;
        if gas{a.gas_wait=0;}
        let mut airborne_tap=held(AIR_TAP);
        if edge&&a.spin==0&&!self.arc.flight(){a.queued=14;}
        if self.arc.flight()&&a.hop&&self.arc.vz<0.&&self.arc.height<1.22&&edge&&a.spin==0{
            a.queued=15;
        }
        let jumping=a.queued>0&&a.ready()&&!self.arc.flight()&&self.gear>0&&self.out_tick==0;
        if jumping{
            a.queued=0;
            if self.energy>=COST{
                self.energy-=COST;
                a.hops=a.hops.saturating_add(1);a.dry=0;
                self.start_hop(LIFT);
                airborne_tap=left||right;
            }else{a.dry=55;}
        }else if self.arc.flight(){
            // The last tap picks the exit. No rate bonus for mashing.
            if tap!=0&&self.act.hop{
                if airborne_tap{self.act.arm=tap;}
                airborne_tap=true;
            }
        }else{airborne_tap=false;}
        self.act.buttons=(gas as u8)*GAS|(v.slide as u8)*PRESS|(left as u8)*LEFT|
            (right as u8)*RIGHT|(reapply as u8)*BOOST|(v.up as u8)*UP|(v.down as u8)*DOWN|
            (airborne_tap as u8)*AIR_TAP;
        if self.act.spin>0{
            if self.act.spin>21{v.gas=0.;v.stop=0.;v.turn=0.;}
            v.slide=false;v.boost=false;
        }
        v
    }
    /// A manual hop lives in road coordinates. Even on a tilted wall the
    /// direction of launch, intercept and shadow is the local surface normal.
    fn start_hop(&mut self,vz:f32){
        let a=&mut self.act;
        a.hop=true;a.slide=0;a.arm=0;a.slide_age=0;a.exit=0;a.queued=0;
        self.drift.cancel();
        let q=&mut self.arc;
        q.airborne=DT;q.start=self.s;q.land=0.;q.launch=0.31;q.bounty=0;
        q.turns=0;q.last=0;q.trick=0;q.phase=0.;q.max=0.;q.angles=[0.;3];
        q.distance=0.;q.height=0.;q.vz=vz;
        self.skid=0.;self.heave=0.;
    }
    fn touch_down(&mut self,impact:f32){
        let q=&mut self.arc;
        let a=&mut self.act;
        q.land=2.;q.impact=impact;q.height=0.;q.vz=0.;q.airborne=0.;q.launch=0.;
        a.hop=false;
        self.landing();
    }
    pub(super) fn landing(&mut self){
        let a=&mut self.act;
        a.lift_wait=6;a.thrust=false;
        if a.arm!=0&&a.spin==0&&self.vel.length()>12.&&self.gear>0{
            a.slide=a.arm;a.slide_age=0;a.exit=64;
        }
        a.arm=0;a.buttons&=!AIR_TAP;
        self.pitch=self.pitch.clamp(-0.09,0.083);
    }
    pub(super) fn step_hop(&mut self,v:Input){
        let q=&mut self.arc;
        let dive=self.act.spin==0&&v.stop>0.32;
        let gravity=if dive{GRAVITY+58.*v.stop}else{GRAVITY};
        q.height+=(q.vz-0.5*gravity*DT)*DT;
        q.vz-=gravity*DT;q.airborne+=DT;
        q.max=q.max.max(q.height);
        q.distance=self.s-q.start;
        if q.height<=0.||q.airborne>1.65{
            let impact=(-q.vz/19.).clamp(0.33,1.);
            self.touch_down(impact);
        }
    }
}
