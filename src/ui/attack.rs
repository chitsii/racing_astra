use super::*;
use crate::game::attack::{self,NAMES,medal};
pub(super) const TINT:[u32;5]=[MINT,0xf3a370,0xd9e4f0,0xffd25a,0x81ebff];

impl Canvas{
    /// A chamfered metal badge with the two diagonal strokes of the Astra mark.
    pub(super) fn medal(&mut self,p:Vec2,r:f32,tier:usize){
        let col=TINT[tier];
        if tier==0{
            self.arc(p,r*0.76,0.,std::f32::consts::TAU,r*0.26,col);
            self.dot(p,r*0.23,col);
            return
        }
        let low=[0,0x8c472f,0x758595,0xbe6416,0x4277c6][tier];
        let outline=|i:i32|Vec2::from_angle((i as f32*0.33333333-0.5)*std::f32::consts::PI)*r;
        for i in 0..6{
            let v=outline(i);let w=outline(i+1);
            self.tri(p,p+v,p+w,if i==0||i==5{LIGHT}else if i<3{low}else{col});
            self.quad([p+v*0.83,p+w*0.83,p+w*0.69,p+v*0.69],[INK,INK,low,low]);
            self.tri(p,p+v*0.69,p+w*0.69,if i<3{col}else{low});
        }
        if r>11.{
            self.skew(p.x-0.28*r,p.y-0.27*r,0.17*r,0.54*r,0.156*r,INK);
            self.skew(p.x-0.012*r,p.y-0.27*r,0.17*r,0.54*r,0.156*r,INK);
            self.tri(p+vec2(0.113,0.27)*r,p+vec2(0.284,-0.066)*r,p+vec2(0.419,0.27)*r,INK);
        }
    }

    pub(super) fn trial_course(&mut self,g:&Game,x:f32,y:f32,w:f32){
        let s=g.preview();
        let best=g.profile.ghost[Profile::key(&s)];
        let t=&g.tracks[s.track];
        let goals=attack::goals(s.track,s.reverse,s.weather);
        let met=medal(goals,best);
        let mark=attack::tier(g.profile.target,goals,best);
        self.route(t,vec2(x+w*0.5,y+252.),w-160.,165.,5.,LIGHT);
        self.text(Bold,&format!("{:0.3} km",t.len*0.001),x+w-36.,y+48.,21.,SILVER,1.,0.6);
        for tier in (0..=4).rev(){
            let k=y+379.+(4-tier)as f32*49.;
            let active=Some(tier)==mark;
            let col=if active{TINT[tier]}else{SILVER};
            if active{
                self.skew(x+31.,k-22.,w-62.,44.,3.,a(col,0.163));
                self.skew(x+29.,k-22.,5.,44.,3.,col);
            }else if tier==0{self.rect(x+33.,k-25.,w-66.,1.,a(LIGHT,0.23));}
            self.medal(vec2(x+63.,k),18.,tier);
            self.text(Bold,NAMES[tier],x+96.,k,22.,col,0.,1.);
            if tier>0&&tier<=met{
                self.path(&[vec2(x+312.,k),vec2(x+319.,k+7.),vec2(x+334.,k-8.)],3.,MINT);
            }
            let time=if tier==0{best}else{goals[tier-1]};
            self.text(Bold,&stamp(time),x+w-51.,k,26.,col,1.,1.);
        }
    }

    pub(super) fn trial_hud(&mut self,g:&Game,m:f32){
        let Some(target)=g.target()else{return};
        let time=g.field.time();
        let c=g.field.clock[0];
        let tint=TINT[target.tier];
        let y=173.;
        self.skew(m+5.,y-24.,331.,48.,3.,a(INK,0.78));
        self.medal(vec2(m+31.,y),18.,target.tier);
        self.text(Bold,if target.tier==0{"BEST"}else{NAMES[target.tier]},m+59.,y,20.,tint,0.,1.);
        self.text(Bold,&stamp(target.goal),m+317.,y,23.,LIGHT,1.,1.);
        if c.start<0.{return}
        let s=g.car().s-c.laps as f32*g.track.len;
        if let Some(d)=target.delta(time-c.lap_start,s){
            let col=if !c.clean{GREY}else if d<=0.{MINT}else{0xff795a};
            self.skew(m+2.,y+28.,158.,45.,3.,a(INK,0.85));
            self.text(Bold,&format!("{d:+0.3}"),m+81.,y+50.,28.,col,0.5,0.);
            let len=79.*(d.abs()/1.5).min(1.);
            self.rect(m+2.,y+74.,158.,4.,a(INK,0.68));
            self.rect(if d<0.{m+81.-len}else{m+81.},y+74.,len,4.,col);
        }
    }
    pub(super) fn trial_split(&mut self,g:&Game,x:f32){
        let Some(d)=g.attack.sector_delta else{return};
        let k=g.attack.split_tier;
        let y=258.;
        self.skew(x-275.,y-21.,272.,42.,4.,a(INK,0.82));
        self.text(Bold,if k==0{"BEST"}else{NAMES[k]},x-260.,y,18.,TINT[k],0.,1.);
        self.text(Bold,&format!("{d:+0.3}"),x-18.,y,23.,if d<=0.{MINT}else{0xff795a},1.,1.);
    }

    pub(super) fn trial_finish(&mut self,g:&Game){
        let best=g.field.clock[0].best;
        let tier=medal(g.goals(),best);
        if tier==0{return}
        let age=g.finish_age;
        self.opacity=ease((age-0.23)/0.37);
        let x=self.w*0.5;
        let y=self.h-62.;
        self.medal(vec2(x-222.,y),44.*(0.67+0.33*self.opacity),tier);
        self.text(Speed,NAMES[tier],x-163.,y,53.,TINT[tier],0.,1.);
        self.text(Bold,&stamp(best),x+248.,y,34.,LIGHT,1.,1.);
    }

    pub(super) fn trial_report(&mut self,g:&Game,x:f32,y:f32){
        let t=g.field.clock[0];
        let goals=g.goals();
        let tier=medal(goals,t.best);
        let prev=g.attack.previous;
        if tier>0{
            self.glow(vec2(x+89.,y+419.),137.,a(TINT[tier],0.24),a(INK,0.));
            self.medal(vec2(x+89.,y+419.),79.,tier);
            self.text(Speed,NAMES[tier],x+204.,y+398.,82.,TINT[tier],0.,2.);
            self.text(Bold,&format!("TARGET     {}",stamp(goals[tier-1])),x+205.,y+460.,22.,SILVER,0.,1.);
        }else{
            self.text(Jp,if t.best<=0.{"有効なラップがありません"}else{"次の目標"},x+14.,y+393.,31.,LIGHT,0.,1.);
            self.text(Bold,&format!("BRONZE     {}",stamp(goals[0])),x+14.,y+456.,24.,TINT[1],0.,1.);
        }
        for (i,(caption,v)) in [("BEST LAP",stamp(t.best)),("PERSONAL BEST",stamp(g.ghost.length)),
            ("TOP SPEED",format!("{:0.0} km/h",g.best_speed))].iter().enumerate(){
            let k=y+548.+i as f32*72.;
            self.rect(x,k-35.,741.,1.,a(LIGHT,0.2));
            self.text(Bold,caption,x+16.,k,22.,SILVER,0.,2.);
            if i==0&&prev>0.&&t.best>0.{
                let d=t.best-prev;
                self.text(Bold,&format!("{d:+0.3}"),x+441.,k,25.,if d<0.{MINT}else{SUN},1.,1.);
            }
            self.text(Speed,v,x+723.,k,48.,if i==0{MINT}else{LIGHT},1.,1.);
        }
        self.text(Bold,"BEST SECTORS",x+16.,y+767.,18.,GREY,0.,1.5);
        for (i,v) in t.best_split.iter().enumerate(){
            self.text(Bold,&stamp(*v),x+397.+i as f32*162.,y+767.,24.,SILVER,1.,0.4);
        }
        if t.best>0.&&tier<4{
            self.text(Bold,&format!("{}    -{:0.3} s",NAMES[tier+1],t.best-goals[tier]),x+16.,y+831.,23.,TINT[tier+1],0.,1.);
        }
    }
}
