//! Extra display state for action replays. The compact recording contains
//! no inputs or timers needed solely for driving or network prediction.
use super::*;
use crate::car::action::{Clash,SPIN,GUARD};

const CLASHES:[Clash;5]=[Clash::None,Clash::Stomp,Clash::Upper,Clash::Crushed,Clash::Launched];

#[derive(Clone,Copy,Pod,Zeroable)]
#[repr(C)]
pub(super) struct Motion{
    flags:u8, pub spin:u8, guard:u8, clash:u8,
    flash:u8,combo:u8,slide:i8,arm:i8,
    pub stomps:u16,pub uppers:u16,pub taken:u16,hops:u16,
    pub exits:u16,rings:u16,
    pub evades:u16,burst:u8,pad:u8,
}
impl Motion{
    pub(super) fn clash(self)->Clash{CLASHES[self.clash as usize]}
    pub(super) fn capture(c:&Car)->Self{
        let a=c.act;
        Self{flags:a.hop as u8|((a.thrust as u8)<<1)|((c.arc.held as u8)<<2),
            spin:a.spin,guard:a.guard,clash:a.clash as u8,flash:a.flash,combo:a.combo,
            slide:a.slide,arm:a.arm,stomps:a.stomps,uppers:a.uppers,taken:a.taken,hops:a.hops,
            exits:c.drift.exits,rings:c.arc.rings,evades:a.evade.count,burst:a.evade.burst,pad:0}
    }
    pub(super) fn valid(self,p:Pose)->bool{
        self.burst<=crate::car::action::evade::BURST&&self.flags<=7&&(self.flags&1==0||p.air>0.)&&self.spin<=SPIN&&self.guard<=GUARD
            &&self.flash<=137&&(self.clash as usize)<CLASHES.len()&&(-1..=1).contains(&self.arm)
            &&(-1..=1).contains(&self.slide)
    }
    pub(super) fn show(self,b:Self,t:f32,c:&mut Car){
        let v=if t<0.5{self}else{b};
        // Countdown counters run at 120 Hz. Use their interpolated age on
        // all four ticks between samples to avoid 30 Hz stutter in the roll.
        let age=|a:u8,b:u8|if a>=b&&a-b<=4{
            (a as f32*(1.-t)+b as f32*t).round()as u8
        }else if t<0.5{a}else{b};
        c.act=Default::default();
        let a=&mut c.act;
        a.hop=v.flags&1!=0;a.thrust=v.flags&2!=0;c.arc.held=v.flags&4!=0;
        a.spin=age(self.spin,b.spin);a.guard=age(self.guard,b.guard);a.flash=age(self.flash,b.flash);
        a.clash=v.clash();a.combo=v.combo;
        a.arm=v.arm;a.slide=v.slide;
        a.evade.count=v.evades;a.evade.burst=age(self.burst,b.burst);
        a.stomps=v.stomps;a.uppers=v.uppers;a.taken=v.taken;a.hops=v.hops;
        c.drift.exits=v.exits;c.arc.rings=v.rings;
    }
}
