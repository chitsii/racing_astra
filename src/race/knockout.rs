//! Elimination is ordered by crossing the line. Front runners cannot
//! eliminate the rest of the pack by running away with an early lead.
use super::*;

#[derive(Clone,Copy,Default)]
pub struct Cuts{
    pub round:usize,pub safe:u8,pub at:i32,pub last:usize
}
impl Cuts{
    pub const ROUNDS:usize=GRID-2;
    pub fn final_pair(&self)->bool{self.round==Self::ROUNDS}
    pub fn through(&self,id:usize)->bool{self.safe&(1u8<<id)!=0}
}
impl Track{
    pub fn cut_at(&self,round:usize,laps:usize)->f32{
        let length=self.len*laps as f32;
        if round>=Cuts::ROUNDS{return length}
        let target=length*(0.219+round as f32*0.131);
        let local=target.rem_euclid(self.len);
        // Keep a decision line clear of a launch and its landing by moving
        // it to the nearest accessible side of the gap.
        for j in &self.features.jumps{
            if local>j.at-64.&&local<j.exit()+84.{
                let d=if local<(j.at+j.exit())*0.5{j.at-64.}else{j.exit()+84.};
                return target+(d-local);
            }
        }
        target
    }
}
impl Field{
    pub fn remaining(&self)->usize{self.count-self.cuts.round}

    pub(super) fn cut_gate(&mut self,t:&Track,laps:usize,old:&[Peer;GRID]){
        if self.cuts.final_pair()||self.cars[0].out_tick>0{return}
        let at=t.cut_at(self.cuts.round,laps);
        let mut candidate=None;
        let mut fraction=-1.;
        // Those who have crossed remain safe even if they turn back.
        for (id,prev) in old.iter().enumerate().take(self.count){
            if self.cars[id].out_tick>0||self.cuts.through(id){continue}
            let s=self.cars[id].s;
            if s<at{continue}
            let part=((at-prev.s)/(s-prev.s).max(0.0001)).clamp(0.,1.);
            if part>=fraction{candidate=Some(id);fraction=part;}
            self.cuts.safe|=1<<id;
        }
        let missing=self.remaining()-self.cuts.safe.count_ones()as usize;
        if missing>1{return}
        let id=if missing==0{
            candidate.expect("one crossing ends the heat")
        }else{
            (0..self.count).find(|&i|self.cars[i].out_tick==0&&!self.cuts.through(i)).unwrap()
        };
        self.cars[id].out_tick=self.tick;
        self.cars[id].invuln=1.5;
        self.cuts.round+=1;
        self.cuts.at=self.tick;
        self.cuts.last=id;
        self.cuts.safe=0;
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn gate_schedule_avoids_all_jumps(){
        for id in 0..crate::track::TRACK_COUNT{
            for rev in [false,true]{
                let t=Track::new(id,rev);
                for laps in 1..=9{
                    let mut previous=0.;
                    for round in 0..=Cuts::ROUNDS{
                        let gate=t.cut_at(round,laps);
                        assert!(gate>previous+86.,"{id} {rev}, {laps} laps: {previous} {gate}");
                        assert!(t.jump(gate).is_none());
                        assert!(t.jump(gate-43.).is_none());
                        assert!(t.jump(gate+43.).is_none());
                        previous=gate;
                    }
                    assert_eq!(previous,t.len*laps as f32);
                }
            }
        }
    }
    #[test]
    fn simultaneous_crossings_and_rewinds(){
        let t=Track::new(2,true);
        let s=Setup{rule:Rule::Knockout,..Setup::default()};
        assert!(s.valid());
        assert!(!Setup{mode:Mode::Duel,..s}.valid());
        let mut f=Field::grid(&t,s);
        f.tick=1800;
        for round in 0..6{
            let prev=f;
            let mark=t.cut_at(round,s.laps);
            let n=f.remaining();
            for i in 0..n{f.cars[i].s=mark-0.4;}
            let old=std::array::from_fn(|k|f.cars[k].peer(&t));
            for c in &mut f.cars[..n-2]{c.s=mark+0.52;}
            f.cut_gate(&t,s.laps,&old);f.sort();
            assert_eq!(f.remaining(),n);
            f.cars[1].s=mark-8.;
            f.cars[n-2].s=mark+0.19;
            f.cars[n-1].s=mark+0.11;
            f.cut_gate(&t,s.laps,&old);f.sort();
            assert_eq!(f.remaining(),n-1);
            assert_eq!(f.cuts.round,round+1);
            assert!(f.finished(n-1)&&!prev.finished(n-1));
            assert_eq!(f.rank(n-1),n-1);
            f.tick+=120;
        }
        assert!(f.cuts.final_pair());
        for i in 2..GRID{f.cars[i].s=t.len*10.;}
        f.clock[1].finish=43.;
        f.sort();
        assert_eq!(f.order,[1,0,2,3,4,5,6,7]);
    }
    #[test]
    fn eliminated_driver_can_return_to_menu_and_replay(){
        use crate::game::{Screen,Game};
        let mut g=Game::new(Default::default(),false);
        let s=Setup{track:3,rule:Rule::Knockout,laps:1,..Default::default()};
        g.go_grid(s,0);g.ready();
        for _ in 0..18000{
            g.tick(DT,Input::default(),Default::default(),std::time::Instant::now());
            if g.screen==Screen::Results{break}
        }
        assert_eq!(g.screen,Screen::Results);
        assert_eq!((g.field.rank(0),g.field.cuts.round,g.profile.races,g.profile.wins),(7,1,1,0));
        let tick=g.car().out_tick;assert!(tick>0);
        let mut sample=Field::grid(&g.track,s);
        g.replay.show(tick as f32*DT+0.25-g.replay.start,&mut sample);
        assert_eq!(sample.cars[0].out_tick,tick);
        g.replay.show(0.,&mut sample);
        assert_eq!(sample.cars[0].out_tick,0);
        g.act(crate::game::Nav::Accept);
        assert_eq!(g.screen,Screen::Loading);
        assert!(g.field.order.iter().all(|&k|!g.field.finished(k)));
    }
}
