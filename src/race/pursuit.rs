//! A driver out in space can commit to a much riskier line than one in
//! traffic. Keep the same tyres, servo, fuel, boost and gravity. In attack
//! mode these drivers use only the five digital commands from the pacer.
use super::*;
use crate::car::action::pacer::Pacer;

#[derive(Clone,Copy,Default)]
struct Driver{
    line:Pacer,attacking:bool,commit:i32,
}

#[derive(Clone,Copy,Default)]
pub(super) struct Group([Driver;3]);

impl Field{
    pub(super) fn challengers(&mut self,t:&Track,s:&Setup)->[Option<Input>;GRID]{
        let mut out=[None;GRID];
        if self.count!=GRID||!matches!(s.mode,Mode::Race|Mode::Cup)||s.difficulty==0{return out;}
        let lead=self.cars[self.order[0]].s;
        let mut team=self.chase;
        for (slot,id) in [6,4,2].into_iter().enumerate().take((s.difficulty+1).min(3)){
            let reserve=slot>=s.difficulty;
            if self.finished(id){continue;}
            let c=self.cars[id];
            let gap=lead-c.s;
            let r=&mut team.0[slot];
            let threshold=if reserve{61.}else{[50.,36.,25.,12.][s.difficulty]};
            let attack_for=if s.difficulty>=3{600}else{480};
            let regroup=if reserve{29.}else if s.difficulty==1{13.}else{7.};
            let clear=!c.flying()&&!c.act.drifting()&&c.act.spin==0;
            if clear&&self.tick>=r.commit{
                if !r.attacking&&gap>threshold{
                    r.attacking=true;r.commit=self.tick+attack_for;
                }else if r.attacking&&gap<regroup{
                    r.attacking=false;r.commit=self.tick+if s.difficulty==3{120}else{240};
                    r.line=Default::default();
                }
            }
            if r.attacking{
                let salt=((t.id*13+id*7+s.weather)%10)as i32;
                out[id]=Some(r.line.at(t,self,s,id,4,salt));
            }
        }
        self.chase=team;
        out
    }
}
