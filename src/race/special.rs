//! Optional competition formats. Only sampled input travels on the hot path.
//! Gate winners, streaks and grants are deterministic parts of the rollback state.
use super::*;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Serialize,Deserialize,Hash)]
pub enum Rule{
    #[default] Circuit,
    Rush,
    Battle,
    Knockout,
    Breakline,
}
impl Rule{
    pub fn label(self)->&'static str{match self{Self::Circuit=>"スタンダード",Self::Rush=>"ニトロラッシュ",Self::Battle=>"ゲートバトル",Self::Knockout=>"ノックアウト",Self::Breakline=>"ブレイクライン"}}
    pub fn heading(self)->&'static str{match self{Self::Circuit=>"CIRCUIT",Self::Rush=>"NITRO RUSH",Self::Battle=>"GATE BATTLE",Self::Knockout=>"KNOCKOUT",Self::Breakline=>"BREAKLINE"}}
    pub fn next(self,delta:i32)->Self{
        [Self::Circuit,Self::Rush,Self::Battle,Self::Knockout,Self::Breakline][(self as i32+delta).rem_euclid(5)as usize]
    }
    pub fn online(self)->Self{if self==Self::Knockout{Self::Circuit}else{self}}
    pub fn next_duel(self,delta:i32)->Self{
        let i=match self.online(){Self::Breakline=>3,r=>r as i32};
        [Self::Circuit,Self::Rush,Self::Battle,Self::Breakline][(i+delta).rem_euclid(4)as usize]
    }
}
pub const GATES:u8=7;
/// Each car has its own set of charge cells. Reversing through an earlier
/// cell does not grant another charge.
#[derive(Clone,Copy,Debug,Default,Serialize,Deserialize,PartialEq,Eq,Hash)]
pub struct Charge{
    pub next:u16,pub hits:u16,pub chain:u8,pub best:u8,pub at:i32,pub gain:i8,
}
#[derive(Clone,Copy,Debug,Default,Serialize,Deserialize,PartialEq,Eq,Hash)]
pub struct Special{
    pub rule:Rule,
    pub passed:u8,pub points:[u8;2],pub flags:u64,pub at:i32,
    pub charges:[Charge;GRID],
    pub lines:Option<breakline::Lines>,
}
#[derive(Clone,Copy,Debug)]
pub struct Cell{pub s:f32,pub side:f32,pub radius:f32,pub twin:bool}
impl Cell{
    pub fn hit(&self,lane:f32)->bool{
        (lane-self.side).abs()<=self.radius||(self.twin&&(lane+self.side).abs()<=self.radius)
    }
    pub fn target(self,lane:f32)->f32{
        if self.twin&&lane<0.{-self.side}else{self.side}
    }
}
impl Track{
    pub fn battle_gate(&self,id:u8)->f32{
        let gate=id%GATES;
        if gate==GATES-1{return self.len*(1+id/GATES)as f32}
        let s=if self.wings()||!self.forks.is_empty(){
            let mut s=self.len*(gate+1)as f32/GATES as f32;
            for j in &self.features.jumps{
                if s>j.at-30.&&s<j.exit()+133.{
                    s=if s<j.at+0.51*j.span{j.at-64.}else{j.exit()+149.};
                }
            }
            s
        }else if self.id==crate::track::CALDERA{
            let mut s=self.len*(gate+1)as f32/GATES as f32;
            for j in &self.features.jumps{
                if s>j.at-17.&&s<j.exit()+90.{s=j.at-41.;}
            }
            s
        }else if self.aerial(){
            if self.reverse{[430.,1300.,1860.,2720.,3190.,3870.][gate as usize]}
            else{[375.,1320.,2010.,2440.,3200.,3840.][gate as usize]}
        }else{self.len*(gate+1)as f32/GATES as f32};
        s+self.len*(id/GATES)as f32
    }
    pub fn cells(&self)->u16{(self.len/201.).round().clamp(10.,39.)as u16}
    pub fn next_cell(&self,from:u16,laps:usize)->Option<Cell>{
        (from..self.cells()*laps as u16).find_map(|idx|self.cell(idx))
    }
    pub fn cell(&self,index:u16)->Option<Cell>{
        let n=self.cells();
        let j=index%n;
        let s=self.len*((j as f32+0.56)/n as f32);
        for jump in &self.features.jumps{
            let d=self.delta(s,jump.at);
            if (-48.0..jump.span+if jump.across{221.}else{93.}).contains(&d){return None}
        }
        if self.features.pads.iter().any(|p|self.delta(s,p.at).abs()<52.){return None}
        let direction=[1.,-1.,-1.,1.,-1.,1.,1.,-1.,1.][(j as usize+self.id*3+index as usize/n as usize)%9];
        let twin=j%4==2||self.fork_at(s).is_some();
        let half=self.half;
        let side=if twin{0.51*half}else{
            let ideal=self.at(s).line;
            (ideal*0.53+direction*(half*0.36)).clamp(2.52-half,half-2.52)
        };
        Some(Cell{s:s+(index/n)as f32*self.len,side,radius:if twin{1.92}else{2.18},twin})
    }
}
impl Special{
    pub fn valid(&self,s:&Setup,t:&Track)->bool{
        if s.rule==Rule::Breakline{
            let expected=Self{rule:s.rule,lines:self.lines,..Self::default()};
            return *self==expected&&self.lines.as_ref().is_some_and(|l|l.valid(t.gates().len()*s.laps,s.count()));
        }
        if self.lines.is_some(){return false}
        let score=self.points.iter().map(|&n|n as u32).sum::<u32>();
        self.rule==s.rule&&self.passed<=GATES*s.laps as u8&&
            score==u32::from(self.passed+self.passed/GATES)&&self.flags>>self.passed==0&&
            self.at>=0&&self.at<1_000_000&&self.charges.iter().all(|b|b.next<=t.cells()*s.laps as u16&&b.chain<=b.best&&
                b.best<=3&&b.hits<=b.next&&b.at>=0&&b.at<=1_000_000&&(-1..=100).contains(&b.gain))
    }
    pub fn owner(&self,gate:u8)->usize{((self.flags>>gate)&1)as usize}
    pub fn collect(&mut self,t:&Track,car:&mut Car,id:usize,old:f32,tick:i32,laps:usize){
        let a=&mut self.charges[id];
        while a.next<t.cells()*laps as u16{
            let Some(cell)=t.cell(a.next)else{a.next+=1;continue};
            if car.s<cell.s{break}
            a.next+=1;
            if car.s<=old||old>=cell.s{continue}
            a.at=tick;
            if cell.hit(car.lane)&&car.recovery<=0.&&!car.flying(){
                a.hits+=1;a.chain+=1;a.best=a.best.max(a.chain);
                let triple=a.chain==3;
                let bonus=if triple{1.}else{0.275};
                let energy=(car.energy+bonus).min(1.);
                a.gain=((energy-car.energy)*100.).round()as i8;
                car.energy=energy;car.boost_empty=false;
                car.arc.pad=if triple{1.92}else{1.27};
                car.arc.pads=car.arc.pads.saturating_add(1);
                if triple{
                    a.chain=0;
                    if car.arc.held{car.arc.overdrive=true;}
                }
            }else{a.chain=0;a.gain=-1;}
        }
    }
}
impl Field{
    fn score_gate(&mut self,t:&Track,laps:usize,old:&[Peer;GRID]){
        let b=&mut self.special;
        if b.passed>=GATES*laps as u8{return}
        let goal=t.battle_gate(b.passed);
        let mut winner=None;
        let mut best=2.;
        for (i,peer) in old.iter().enumerate().take(2){
            let c=&self.cars[i];
            if c.s>=goal&&c.s>peer.s{
                let crossing=((goal-peer.s)/(c.s-peer.s)).max(0.);
                if crossing<best{winner=Some(i);best=crossing;}
            }
        }
        let Some(first)=winner else{return};
        b.at=self.tick;
        b.flags|=(first as u64)<<b.passed;
        b.passed+=1;
        b.points[first]+=if b.passed.is_multiple_of(GATES){2}else{1};
        if b.passed<GATES*laps as u8{
            for (i,c) in self.cars[..2].iter_mut().enumerate(){
                let extra=if i==first{0.071}else{0.31};
                c.energy=(c.energy+extra).min(1.);c.boost_empty=false;
            }
        }
    }
    pub fn score_special(&mut self,t:&Track,laps:usize,old:&[Peer;GRID]){
        match self.special.rule{
            Rule::Circuit=>(),
            Rule::Rush=>{
                for (i,c) in self.cars.iter_mut().enumerate().take(self.count){
                    self.special.collect(t,c,i,old[i].s,self.tick,laps);
                }
            }
            Rule::Battle=>self.score_gate(t,laps,old),
            Rule::Knockout=>self.cut_gate(t,laps,old),
            Rule::Breakline=>self.score_lines(t,laps,old),
        }
    }
}
#[cfg(test)]
mod tests;
