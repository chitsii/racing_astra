//! The first hull across a switch raises a breakaway wall on its own
//! half of the road. Every subsequent choice is resolved at the same plane.
use super::*;
use glam::Vec3Swizzles;

pub const LEAD:f32=232.;
mod driver;
#[cfg(test)]mod plan;
#[cfg(test)]mod tests;
#[cfg(test)]mod trial;

pub const HEIGHT:f32=1.06;
pub const REFILL:f32=0.376;

#[derive(Clone,Copy,Debug,Default,Serialize,Deserialize,PartialEq,Eq,Hash)]
pub enum Outcome{#[default] None,Vault,Charge,Smash}
#[derive(Clone,Copy,Debug,Default,Serialize,Deserialize,PartialEq,Eq,Hash)]
pub struct Run{
    pub next:u8,pub vaults:u8,pub charges:u8,pub smashes:u8,
    pub outcome:Outcome,pub at:i32,pub offset:i8,
}
#[derive(Clone,Copy,Debug,Default,Serialize,Deserialize,PartialEq,Eq,Hash)]
pub struct Lines{
    pub armed:u8, pub right:u64, pub broken:u64, pub raised:i32,
    pub racers:[Run;GRID],
}
#[derive(Clone,Copy,Debug)]
pub struct Gate{
    pub at:f32,pub side:f32,pub broken:bool,
}
impl Gate{
    pub fn armed(self)->bool{self.side!=0.}
    pub fn switch(self)->f32{self.at-LEAD}
    pub fn obstacle(self,lane:f32)->bool{self.armed()&&!self.broken&&lane*self.side>=0.}
}
impl Lines{
    pub fn gate(&self,t:&Track,n:u8,laps:usize)->Option<Gate>{
        let route=t.gates();
        let lap=n as usize/route.len();
        if lap>=laps||n>=63{return None}
        let at=route[n as usize%route.len()]as f32+lap as f32*t.len;
        let side=if n>=self.armed{0.}else if self.right&(1<<n)!=0{1.}else{-1.};
        Some(Gate{at,side,broken:self.broken&(1<<n)!=0})
    }
    pub fn valid(&self,max:usize,count:usize)->bool{
        if !(1..=GRID).contains(&count)||!(0..=1_000_000).contains(&self.raised)||
            self.armed>63||self.armed as usize>max||self.right>>self.armed!=0||self.broken>>self.armed!=0{
            return false
        }
        let mut impacts=0u32;
        for (i,r) in self.racers.iter().enumerate(){
            let total=u16::from(r.vaults)+u16::from(r.charges)+u16::from(r.smashes);
            if (i>=count&&*r!=Run::default())||r.next>self.armed||total>r.next as u16||
                !(0..=1_000_000).contains(&r.at)||(r.at==0)!=(r.outcome==Outcome::None){return false}
            let mask=(1u64<<r.next)-1;
            if u32::from(r.smashes)>(self.broken&mask).count_ones(){return false}
            impacts+=u32::from(r.smashes);
            match r.outcome{
                Outcome::Vault if r.vaults==0=>return false,
                Outcome::Charge if r.charges==0=>return false,
                Outcome::Smash if r.smashes==0||self.broken&(1<<(r.next-1))==0=>return false,
                _=>{}
            }
        }
        // A single wall may absorb multiple impacts at precisely the same instant.
        impacts>=self.broken.count_ones()
    }
}

// Metres along each direction, independent of the current car or weather.
const SITES:[[&[u16];2];crate::track::TRACK_COUNT]=[
    [&[550,1286,2078,2718], &[630,1606,2366,3182]],
    [&[582,1526,2278,3190,4358], &[822,1726,2686,3670,4734]],
    [&[590,1654,2558,3806,4726], &[638,1590,2766,3686,4798]],
    [&[534,1294,2094,2718], &[758,1334,1942,2526]],
    [&[526,1470,2758,3518,4470], &[766,1702,2822,3766,4774]],
    [&[590,1590,2622,3646,4702,5702], &[1038,2062,3134,4198,5150,6190]],
    [&[1366,2462,3294,3854,4558], &[590,1422,1942,3078,4118]],
    [&[1342,2702,3334,4510], &[446,1606,2710,4182]],
    [&[590,1630,2870,3798,4966,6182], &[542,1798,3014,4094,5254,6406]],
    [&[1230,2198,3238,3910,4958,6006,7126], &[822,2054,3094,4150,4822,5926,6830]],
    [&[774,2062,2982,3718,4550,5606,6742], &[830,1782,2662,3534,4222,5182,6438]],
    [&[582,1590,3070,4238,5894,7422,8894], &[438,1950,3518,5166,6310,7814,8958]],
    [&[1934,3366,4310,5374,6262,6782,8190], &[966,2598,3118,3966,5134,5886,7454]],
    [&[1510,2446,4118,5710,6294,8134,9798], &[1222,3150,4566,5542,7014,8382,9358]],
    [&[1846,4014,5198,7198,9158,11110,12590], &[654,2230,4222,5950,7558,9318,11494]],
];

impl Track{
    pub fn gates(&self)->&'static [u16]{SITES[self.id][self.reverse as usize]}
}

fn cross(before:Peer,c:&Car,z:f32)->(f32,f32){
    let t=((z-before.s)/(c.s-before.s).max(0.0001)).clamp(0.,1.);
    (t,before.lane+(c.lane-before.lane)*t)
}

impl Field{
    /// Resolve the first switch with a fractional crossing time. An exact
    /// dead heat alternates sides by gate, independent of car array order.
    pub(super) fn score_lines(&mut self,t:&Track,laps:usize,old:&[Peer;GRID]){
        let Some(lines)=&mut self.special.lines else{return};
        let active=&mut self.cars[..self.count];
        while let Some(g)=lines.gate(t,lines.armed,laps){
            let mut best=f32::INFINITY;
            let mut right=false;
            for (i,c) in active.iter().enumerate(){
                if c.s<g.switch(){continue}
                let (time,lane)=cross(old[i],c,g.switch());
                let tie=lines.armed%2==1;
                let side=lane>0.||lane==0.&&tie;
                if time<best{
                    best=time;right=side;
                }else if time==best&&right!=side{right=tie;}
            }
            if !best.is_finite(){break}
            if right{lines.right|=1<<lines.armed;}
            lines.armed+=1;
            lines.raised=self.tick;
        }

        // Exactly one physical barrier. A following nose in this same
        // tick sees the shattered lane. Never use array order for a pass.
        let mut hits=[(0f32,0usize);GRID];
        let mut n=0;
        for (i,c) in active.iter().enumerate(){
            let id=lines.racers[i].next;
            let Some(g)=lines.gate(t,id,laps)else{continue};
            if c.s<g.at{continue}
            if old[i].s>=g.at{
                lines.racers[i].next+=1;continue;
            }
            let f=cross(old[i],c,g.at).0;
            hits[n]=(f,i);
            n+=1;
        }
        hits[..n].sort_unstable_by(|a,b|a.0.total_cmp(&b.0));
        // Resolve exact ties against the same pre-impact wall state. Only a
        // strictly later crossing sees the opening, even within this tick.
        let mut instant=-1.;
        let mut broken=lines.broken;
        for &(part,i) in &hits[..n]{
            if part!=instant{instant=part;broken=lines.broken;}
            let id=lines.racers[i].next;
            let Some(mut g)=lines.gate(t,id,laps)else{continue};
            g.broken=broken&(1<<id)!=0;
            let c=&mut active[i];
            let line=&mut lines.racers[i];
            line.next+=1;
            line.at=0;
            line.outcome=Outcome::None;
            if c.recovery>0.||c.invuln>0.||c.out_tick!=0||!g.armed(){continue}
            let (_,lane)=cross(old[i],c,g.at);
            let h=old[i].height+(c.road_height(t)-old[i].height)*part;
            let axis=t.road(c.s,c.lane).dir();
            let v=c.vel.dot(axis);
            let racing=v>7.&&c.act.spin==0;
            if g.obstacle(lane){
                if h>=HEIGHT{
                    if !racing||!c.act.hop{continue}
                    // The red half costs a jump. Reward speed and room to
                    // attack, never a refill that would pay for every jump.
                    let gain=(15.-v*0.036).clamp(5.,15.).min((210.-v).max(0.)*0.67);
                    c.vel+=axis*gain;
                    c.arc.pad=c.arc.pad.max(1.34);
                    c.arc.tap=0.36;
                    line.outcome=Outcome::Vault;
                    line.vaults+=1;
                }else{
                    lines.broken|=1<<id;
                    line.outcome=Outcome::Smash;
                    line.offset=(lane*8.).round()as i8;
                    line.smashes+=1;
                    // At high speed a flat penalty is cheaper than steering.
                    // Keep the cost proportional but leave enough momentum
                    // for a following car to be challenged in the next turn.
                    c.vel-=axis*(v.max(0.)*0.254).min(43.);
                    c.arc.chain=0;c.arc.overdrive=false;
                    c.arc.pad=0.;c.arc.tap=0.;c.arc.slingshot=0.;
                    c.act.evade.interrupt();
                    c.touch=t.road(g.at,lane).pos(lane,0.).xz();
                    c.rail=false;c.scrape=1.;c.impact=0.94;c.contact_age=0.;
                    c.hits=c.hits.saturating_add(1);
                    self.clock[i].clean=false;
                }
            }else if lane*g.side<0.&&racing&&h<0.19&&!c.flying(){
                line.outcome=Outcome::Charge;
                line.charges+=1;
                c.energy=(c.energy+REFILL).min(1.);
                c.boost_empty=false;c.act.dry=0;
                c.arc.pad=c.arc.pad.max(0.43);
                c.arc.tap=0.245;
            }
            if line.outcome!=Outcome::None{line.at=self.tick;}
        }
    }
}
