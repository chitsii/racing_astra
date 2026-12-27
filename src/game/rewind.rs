use super::*;
use std::collections::VecDeque;

const CAP:usize=600;
#[derive(Default)]
pub struct Rewind{
    history:VecDeque<(Field,f32)>,
    amount:f32,
    pub active:bool,pub used:f32,pub hint_until:f32,
}
impl Rewind{
    pub(super) fn push(&mut self,f:Field,high:f32){
        if self.history.back().is_some_and(|(p,_)|p.clock[0].laps!=f.clock[0].laps||p.clock[0].start<0.&&f.clock[0].start>=0.){
            self.history.clear();
        }
        // A stomp is part of the battle. Only offer a rewind on a hard wall hit.
        let c=&f.cars[0];
        if c.act.guard>0||c.act.flash>0{
            self.hint_until=0.;
        }else if c.rail&&c.contact_age<0.1&&c.impact>0.58&&(self.hint_until==0.||self.hint_until<f.time()-16.){
            self.hint_until=f.time()+3.5;
        }
        if self.history.len()==CAP{self.history.pop_front();}
        self.history.push_back((f,high));
    }
    pub fn available(&self)->f32{self.history.len()as f32/60.}
}
impl Game{
    pub(super) fn scrub(&mut self,held:bool,dt:f32)->bool{
        if self.event.mode==Mode::Duel||self.finish_age>0.{return false}
        let w=&mut self.rewind;
        if !held||!self.focused{
            if w.active{
                self.snap=true;w.active=false;w.amount=0.;w.used=0.;
                self.up=false;self.down=false;self.reset=false;self.last_bonus=self.field.skill[0].total;
                self.last_event=self.field.special.at.max(self.field.special.charges[0].at).max(self.field.cuts.at)
                    .max(self.field.special.lines.as_ref().map_or(0,|l|l.racers[0].at));
                self.last_rank=self.field.rank(0);self.last_pass=self.field.time();
                self.replay.truncate(self.field.time());
                self.run=Ghost::default();
                self.field.clock[0].clean=false;
            }
            return false
        }
        let lap=self.field.clock[0];
        if !w.active{
            if lap.start<0.||!w.history.back().is_some_and(|(p,_)|p.clock[0].laps==lap.laps&&p.clock[0].start>=0.){return false}
            w.active=true;w.hint_until=0.;self.cues.push(Cue::Rewind);
            self.pass_age=0.;self.lookback=false;self.step=0.;
            w.amount=1.;
        }
        w.amount+=dt*60.*(1.33+w.used*0.67).min(3.08);
        for _ in 0..w.amount as usize{
            let Some((restore,high))=w.history.pop_back()else{break};
            w.used+=(self.field.tick-restore.tick)as f32*DT;
            self.field=restore;
            self.best_speed=high;
        }
        w.amount=w.amount.fract();
        self.field.clock[0].clean=false;
        self.rig=Default::default();self.filtered_turn=self.field.cars[0].omega;
        self.zoom=self.field.cars[0].nitro();
        self.hit=0.;
        self.time=self.field.time()+crate::race::COUNTDOWN as f32*DT;
        self.snap=true;
        true
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn only_recommend_rewind_for_crashes(){
        let mut f=Game::new(Profile::default(),false).field;
        let mut w=Rewind::default();
        f.tick=120;
        f.cars[0].impact=1.;
        f.cars[0].contact_age=0.;
        w.push(f,0.);
        assert_eq!(w.hint_until,0.);
        f.cars[0].rail=true;
        w.push(f,0.);
        assert!(w.hint_until>f.time());
        f.cars[0].act.flash=137;
        w.push(f,0.);
        assert_eq!(w.hint_until,0.);
        f.cars[0].act.flash=0;
        f.cars[0].act.guard=20;
        w.push(f,0.);
        assert_eq!(w.hint_until,0.);
    }
    #[test]
    fn branching_history(){
        for mode in [Mode::Race,Mode::Cup,Mode::Trial]{
            let mut g=Game::new(Profile::default(),false);g.mode=mode;
            g.go_grid(g.preview(),0);g.ready();
            let mut reference=Vec::new();
            for _ in 0..2691{
                reference.push(g.field);
                let v=crate::probe::autopilot(&g);
                g.tick(DT,v,Default::default(),Instant::now());
            }
            let head=g.field.tick;
            let mut count=0;
            for _ in 0..115{
                g.tick(DT,Input::default(),CameraInput{rewind:true,..Default::default()},Instant::now());
                if g.rewind.active{count+=1;}
            }
            assert!(count>100&&head-g.field.tick>135);
            let prev=reference[(g.field.tick+crate::race::COUNTDOWN)as usize];
            for (a,b) in g.field.cars.iter().zip(prev.cars){
                assert_eq!(a.s,b.s);
                assert_eq!(a.vel,b.vel);
                assert_eq!(a.energy,b.energy);
            }
            let branch=g.field.tick;
            g.tick(0.,Input::default(),Default::default(),Instant::now());
            assert!(!g.rewind.active&&!g.field.clock[0].clean);
            assert!((g.replay.start+g.replay.len()-g.field.time()).abs()<0.04);
            for _ in 0..106{g.tick(DT,Input{stop:1.,..Default::default()},Default::default(),Instant::now());}
            assert_eq!(g.field.tick,branch+106);
            assert!(!g.field.clock[0].clean);
        }
        let mut g=Game::new(Profile::default(),false);g.mode=Mode::Duel;
        g.go_grid(g.preview(),0);g.ready();
        for _ in 0..660{
            let v=Input{gas:1.,..Default::default()};
            g.tick(DT,v,CameraInput{rewind:true,..Default::default()},Instant::now());
        }
        assert_eq!(g.field.tick,240);
        assert_eq!(g.rewind.available(),0.);
    }
}
