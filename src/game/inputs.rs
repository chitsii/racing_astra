//! Don't lose a key release and second press between two renders or two
//! simulation steps. Independent channels let a chord land on the same tick.
//! The result is a normal held-input sample, also for remote prediction.
use super::Input;

#[derive(Clone,Copy,Default)]
pub(crate) struct Channel{ recent:i8, pending:[i8;8], len:usize }
impl Channel{
    pub(crate) fn note(&mut self,level:i8){
        if self.recent==level{return}
        self.recent=level;
        if self.len==self.pending.len(){self.accept();}
        self.pending[self.len]=level;
        self.len+=1;
    }
    fn front(&self,current:f32)->f32{
        if self.len>1{self.pending[0]as f32}else{current}
    }
    fn accept(&mut self){
        if self.len>1{self.pending.copy_within(1..self.len,0);}
        self.len=self.len.saturating_sub(1);
    }
}
#[derive(Default,Clone,Copy)]
pub(crate) struct DriveKeys{
    pub gas:Channel, pub brake:Channel, pub jump:Channel, pub boost:Channel, pub axis:Channel,
}
impl DriveKeys{
    pub fn sample(&mut self,v:Input){
        self.gas.note((v.gas>0.53)as i8);
        self.brake.note((v.stop>0.12)as i8);
        self.jump.note(v.slide as i8);
        self.boost.note(v.boost as i8);
        self.axis.note((v.turn>0.42)as i8-(v.turn< -0.42)as i8);
    }
    pub fn peek(&self,v:Input)->Input{
        Input{
            gas:self.gas.front(v.gas),stop:self.brake.front(v.stop),
            turn:self.axis.front(v.turn),slide:self.jump.front(v.slide as u8 as f32)>0.,
            boost:self.boost.front(v.boost as u8 as f32)>0.,
            ..v
        }
    }
    pub fn accept(&mut self){
        self.gas.accept();self.brake.accept();self.axis.accept();self.jump.accept();self.boost.accept();
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::car::{Car,Assist};
    use crate::track::Track;
    #[test]
    fn press_release_before_the_next_frame(){
        let mut q=DriveKeys::default();
        let t=Track::new(0,false);
        let mut c=Car::new(0,0);c.set_pose(&t,0.,0.,48.);
        let w=Input{gas:1.,..Default::default()};
        q.sample(w);
        c.tick(&t,q.peek(w),Assist::default(),0.);
        q.accept();
        q.jump.note(1);q.jump.note(0);
        q.gas.note(0);q.gas.note(1);
        for x in [-1,0,-1,0]{q.axis.note(x);}
        for i in 0..17{
            q.sample(w);
            let v=q.peek(w);
            if i==0{assert!(v.slide&&q.peek(w).slide&&v.gas==0.);}
            c.tick(&t,v,Assist::default(),0.);
            q.accept();
        }
        assert_eq!(c.act.arm,-1);
        assert!(c.act.hop&&c.arc.held&&c.boost>0.77&&c.act.hops==1);
        assert_eq!(q.peek(w).turn,0.);
        assert!(!q.peek(w).slide);
    }
    #[test]
    fn held_jump_is_not_retriggered_or_stuck_on_overflow(){
        let mut q=DriveKeys::default();
        let v=Input{turn:0.617,gas:0.681,slide:true,analog:true,..Default::default()};
        for _ in 0..20{q.sample(v);}
        for _ in 0..8{
            let p=q.peek(v);q.accept();
            assert_eq!((p.turn,p.gas,p.slide),(v.turn,v.gas,true));
        }
        for i in 0..65{q.jump.note(i%2);}
        let up=Input::default();q.sample(up);
        for _ in 0..10{q.accept();}
        assert!(!q.peek(up).slide);
    }
}
