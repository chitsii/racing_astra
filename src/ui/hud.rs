use super::*;
use crate::controls::bindings::Action;
use crate::{race::DRIVERS,track::SECTORS};
use std::f32::consts::PI;
impl Canvas{
    pub(super) fn hud(&mut self,g:&Game){
        let t=g.field.time();let c=g.car();
        let m=self.margin()*0.85;
        if let Some(d)=g.school{
            self.speed(g,m);self.roof_view(g);
            if !self.line_result(g)&&!self.air_message(g){self.drift_hud(g);}
            self.lesson(g,d);
            return;
        }
        let f=&g.field;let clock=f.clock[g.me];
        let duel=g.event.mode==Mode::Duel;
        let trial=g.event.mode==Mode::Trial;
        let simple=g.profile.hud!=0;
        let cx=self.w*0.5;
        if g.finish_age>0.{
            self.finish(g);return
        }
        if g.profile.hud!=2{
            if g.show_mirror(){
                self.fade(0.,0.,self.w,162.,a(INK,0.21),a(INK,0.));
                self.glow(vec2(m+153.,67.),374.,a(INK,0.92),a(INK,0.));
                self.glow(vec2(self.w-m-114.,67.),360.,a(INK,0.91),a(INK,0.));
            }else{self.fade(0.,0.,self.w,209.,a(INK,0.78),a(INK,0.));}
            self.glow(vec2(m+122.,73.),290.,a(INK,0.55),a(INK,0.));
            self.glow(vec2(self.w-m-85.,79.),264.,a(INK,0.58),a(INK,0.));
            self.speed(g,m);
            self.roof_view(g);
            if simple&&!g.rewind.active&&!self.line_result(g){self.air_message(g);}
            if g.event.mission().is_some(){
                self.challenge_hud(g,m);
            }else{
            let rank=f.rank(g.me);
            self.rule_hud(g,m,simple);
            if !simple{
                self.map(g,m);
                self.timing(g,m);
                if g.profile.guide && t>3.&&!self.line_sign(g){self.note(g);}
                if !trial{
                    let n=f.remaining();
                    let start=rank.saturating_sub(1).min(n.saturating_sub(3));
                    for j in start..(start+3).min(n){
                        let id=f.order[j];
                        let y=166.+(j-start)as f32*37.;
                        let name=if duel{if id==g.me{"YOU"}else{"RIVAL"}}else{DRIVERS[id]};
                        let cl=if id==g.me{LIGHT}else{SILVER};
                        self.skew(m,y-17.,275.,34.,2.,if id==g.me{a(FIRE,0.95)}else{a(INK,0.67)});
                        self.text(Bold,&format!("{:02}",j+1),m+12.,y,20.,cl,0.,0.);
                        self.text(Bold,name,m+54.,y,20.,cl,0.,1.);
                        if id!=g.me&&t>1.{
                            let d=c.s-f.cars[id].s;
                            self.text(Bold,&format!("{:+0.0} m",d),m+259.,y,18.,cl,1.,0.);
                        }
                    }
                }
                self.alerts(g);
            }
            let mut x=m;
            if !trial{
                self.text(Bold,"POS",x+2.,58.,19.,LIGHT,0.,2.);
                let k=self.text(Speed,&format!("{:02}",rank+1),x-2.,108.,76.,LIGHT,0.,0.);
                self.text(Bold,&format!("/ {:02}",f.remaining()),k+13.,122.,28.,SILVER,0.,0.);
                x+=174.;
            }
            self.text(Bold,"LAP",x+2.,58.,19.,LIGHT,0.,2.);
            let k=self.text(Speed,&format!("{:02}",(clock.laps+1).min(g.event.laps)),x-2.,108.,76.,LIGHT,0.,0.);
            self.text(Bold,&format!("/ {:02}",g.event.laps),k+13.,122.,28.,SILVER,0.,0.);
            if trial{
                let v=if clock.clean{MINT}else{SUN};
                self.text(Bold,if clock.clean{"TIME ATTACK"}else{"INVALID LAP"},x+166.,89.,24.,v,0.,1.);
                self.trial_hud(g,m);
            }
            if duel{
                let d=&g.duel;
                let color=if d.ping>180{SUN}else{MINT};
                let x=m+16.;let y=253.;
                self.shade(m,y-19.,266.,38.,a(INK,0.78),a(INK,0.));
                for i in 0..4{let x=x+6.*i as f32;let h=5.+i as f32*4.;self.rect(x,y+9.-h,3.65,h,color);}
                self.text(Bold,&format!("{}    {} ms",if d.direct{"P2P"}else{"RELAY"},d.ping),x+38.,y,20.,LIGHT,0.,1.);
            }
            }
        }
        if g.rewind.active{
            self.fade(0.,0.,self.w,self.h*0.3,a(0x0668a1,0.42),a(INK,0.));
            self.fade(0.,self.h*0.61,self.w,self.h*0.39,a(INK,0.),a(0x004c70,0.58));
            let y=self.h*0.809;
            self.skew(cx-254.,y-58.,508.,116.,12.,a(INK,0.91));
            for i in [0.,1.]{
                let v=vec2(cx-154.+i*22.,y-15.);
                self.tri(v-Vec2::X*20.,v-Vec2::Y*14.,v+Vec2::Y*14.,ICE);
            }
            self.text(Speed,"REWIND",cx-109.,y-17.,46.,ICE,0.,1.1);
            self.text(Bold,&format!("- {:.2} s",g.rewind.used),cx+177.,y-14.,29.,LIGHT,1.,0.);
            self.text(Jp,"ボタンを離すと走行を再開します",cx,y+26.,20.,SILVER,0.5,0.7);
            self.skew(cx-260.,y+58.,508.,5.,1.,a(INK,0.7));
            self.skew(cx-260.,y+58.,508.*(g.rewind.available()/10.),5.,1.,MINT);
            return
        }
        if !duel&&g.profile.guide&&c.act.flash==0&&c.act.guard==0&&g.profile.hud==0&&t>0.&&t<g.rewind.hint_until&&g.rewind.available()>0.{
            let key=g.key_name(Action::Rewind);
            let text=format!("{key} 長押しで巻き戻し");
            self.skew(cx-218.,self.h-112.,436.,46.,3.,a(INK,0.86));
            self.text(Jp,&text,cx,self.h-89.,22.,LIGHT,0.5,0.);
        }
        if duel&&g.duel.wait>0.06{
            self.skew(cx-203.,144.,406.,55.,5.,a(INK,0.84));
            self.text(Jp,"対戦相手の入力を待っています",cx,172.,23.,SUN,0.5,0.);
        }
        if duel&&f.finished(1-g.me){
            let cx=if g.show_mirror(){cx-406.}else{cx};
            let remain=(f.clock[1-g.me].finish+30.-t).max(0.);
            self.skew(cx-134.,68.,268.,48.,4.,a(INK,0.85));
            self.text(Bold,&format!("FINISH    {:0.1} s",remain),cx,92.,22.,SUN,0.5,1.3);
        }
        if (-3.10..1.05).contains(&t){
            let start=t>0.;
            let s=if start{"GO".into()}else{(((-t).ceil()as i32).clamp(1,3)).to_string()};
            let k=if t<0.{t.rem_euclid(1.)}else{t};
            let sz=179.+54.*(1.-ease(k/0.31));
            let y=self.h*0.308-36.*ease(((k-0.68)*3.1).max(0.));
            self.opacity=if start{1.-ease((t-0.68)/0.37)}else{1.};
            self.glow(vec2(cx,y),152.,a(INK,0.48),a(INK,0.));
            self.text(Speed,&s,cx+3.,y+7.,sz,a(INK,0.33),0.5,0.);
            self.text(Speed,&s,cx,y,sz,if start{MINT}else{LIGHT},0.5,0.);
            self.opacity=1.;
        }
        if (-3.2..0.).contains(&t)&&g.profile.hud==0{
            let y=self.h-163.;
            let full=t>= -0.235;
            let color=if full{MINT}else{LIGHT};
            let w=336.;
            self.skew(cx-w*0.5,y-24.,w,49.,4.,a(INK,0.79));
            let action=if trial{"GO で運転開始".to_owned()}else{format!("GO で {} を押して急加速",g.key_name(Action::Gas))};
            self.text(Jp,&action,cx,y,21.,color,0.5,0.5);
            self.skew(cx-w*0.5-4.,y+25.,w,4.,1.,a(INK,0.78));
            self.skew(cx-w*0.5-4.,y+25.,w*(1.+t/3.).clamp(0.,1.),4.,1.,color);
        }
        if t<0.0&&g.profile.first_run&&g.profile.hud!=2{
            let y=self.h-95.;
            let handle=if g.pad{"LS".to_owned()}else{format!("{}  {}",g.key_name(Action::Left),g.key_name(Action::Right))};
                let tags=format!("{}   アクセル      {}   ブレーキ      {}   ハンドル      {}   ジャンプ・迎撃",
                g.key_name(Action::Gas),g.key_name(Action::Brake),handle,g.key_name(Action::Jump));
            let w=self.width(Jp,&tags,21.,0.)+54.;
            self.skew(cx-w*0.5,y-25.,w,49.,4.,a(INK,0.78));self.text(Jp,&tags,cx,y,21.,LIGHT,0.5,0.);
        }
        if t>2.&&c.vel.dot(g.track.road(c.s,c.lane).dir())< -2.3{
            self.skew(cx-146.,239.,292.,61.,4.,FIRE);self.text(Bold,"WRONG WAY",cx,269.,29.,LIGHT,0.5,2.);
        }
    }
    fn timing(&mut self,g:&Game,m:f32){
        let f=&g.field;let t=f.clock[g.me];
        let best=if g.event.mode==Mode::Trial{g.ghost.length}else{g.profile.best[Profile::key(&g.event)]};
        let x=self.w-m;

        let lap=f.lap_time(g.me);
        self.text(Speed,&stamp(lap),x,73.,58.,LIGHT,1.,1.);
        let k=x-214.;
        self.text(Bold,"BEST",k,126.,19.,SILVER,0.,2.);
        self.text(Bold,&stamp(best),x,126.,26.,SILVER,1.,1.);
        for i in 0..3{
            let col=if i<t.sector{
                if t.times[i]<=t.best_split[i]+0.001{MINT}else{SUN}
            }else if i==t.sector{LIGHT}else{a(LIGHT,0.35)};
            self.skew(k+73.*i as f32,157.,67.,5.,1.,col);
        }
        if t.split_at>0.&&f.time()-t.split_at<2.9{
            let s=(t.sector+2)%3;
            let lap=t.sector==0;
            let label=if lap{if t.last_clean{if t.last_lap<=t.best+0.001{"BEST LAP".into()}else{"LAP".into()}}else{"INVALID".into()}}else{format!("SECTOR   0{}",s+1)};
            let value=if lap{t.last_lap}else{t.last_split};
            let cl=if lap&&!t.last_clean{SUN}else if value<=if lap{t.best+0.001}else{t.best_split[s]+0.001}{MINT}else{LIGHT};
            self.skew(x-272.,187.,273.,44.,4.,a(INK,0.88));
            self.text(Bold,&label,x-256.,208.,18.,cl,0.,1.);
            self.text(Bold,&stamp(value),x-12.,208.,22.,cl,1.,0.8);
            if g.event.mode==Mode::Trial&&(!lap||t.last_clean){self.trial_split(g,x);}
        }
    }
    pub(super) fn map(&mut self,g:&Game,m:f32){
        let p=vec2(m+136.,self.h-190.);
        self.glow(p,253.,a(INK,0.79),a(INK,0.));
        let (off,k)=self.route(&g.track,p,261.,203.,4.6,a(LIGHT,0.96));
        if g.track.extreme(){
            for jump in &g.track.features.jumps{
                let pt=g.track.at(jump.at).p.xz()*k+off;
                self.dot(pt,6.8,INK);self.dot(pt,4.8,SUN);
            }
            for zone in &g.track.features.zones{
                let pt=g.track.at(0.5*(zone.a+zone.b)).p.xz()*k+off;
                self.dot(pt,6.8,INK);self.dot(pt,4.8,if g.track.gravel(){ICE}else{MINT});
            }
        }
        if g.event.mode==Mode::Trial&&g.field.clock[0].start>=0.{
            if let Some(other)=g.target().and_then(|v|v.show(g.field.time()-g.field.clock[0].lap_start)){
                let u=other.pos(&g.track)*k+off;
                self.dot(u,10.,INK);
                self.dot(u,7.5,ICE);
                self.dot(u,3.,INK);
            }
        }
        for i in (0..g.field.count).filter(|&i|i!=g.me&&g.field.cars[i].out_tick==0){
            let u=g.field.cars[i].pos(&g.track)*k+off;
            self.dot(u,8.,INK);
            self.dot(u,6.,if g.event.mode==Mode::Duel{ICE}else{SILVER});
        }
        let c=g.car();
        let u=c.pos(&g.track)*k+off;
        let f=Vec2::from_angle(c.yaw);
        for (size,color) in [(17.,INK),(13.,FIRE)]{
            self.tri(u+f*size*1.35,u-f*size*0.83+f.perp()*size*0.87,u-f*size*0.83-f.perp()*size*0.87,color);
        }
        let name=SECTORS[g.track.id][g.track.sector(c.s)].to_uppercase();
        self.text(Bold,&name,p.x,self.h-50.,18.,LIGHT,0.5,2.1);
    }

    fn speed(&mut self,g:&Game,m:f32){
        let c=g.car();
        let p=vec2(self.w-m-145.,self.h-195.);
        let top=PI*2.16;let b=PI*0.84;
        let rev=(c.rpm/c.spec().redline).clamp(0.,1.05);
        let e=|q:f32|b+(top-b)*q;
        let hot=rev>0.91;
        self.glow(p,253.,a(INK,0.88),a(INK,0.));
        self.dot(p,134.,a(INK,0.36));
        self.arc(p,133.,b,top+0.12,10.,a(INK,0.72));
        self.arc(p,133.,b,top+0.12,5.,a(LIGHT,0.54));
        self.arc(p,133.,e(0.91),top+0.12,7.,FIRE);
        self.arc(p,133.,b,e(rev),8.,if hot{FIRE}else{LIGHT});
        for j in 0..=40{
            let q=j as f32/40.;
            let f=Vec2::from_angle(e(q));
            let large=j%5==0;
            self.line(p+f*123.,p+f*if large{110.}else{117.},if large{2.5}else{1.7},if q>0.91{FIRE}else{a(LIGHT,0.82)});
        }
        let f=Vec2::from_angle(e(rev));
        self.line(p+f*110.,p+f*148.,4.,FIRE);
        self.glow(p+f*132.,17.,a(FIRE,0.94),a(FIRE,0.));
        self.line(p+f*125.,p+f*145.,2.,LIGHT);
        let (x,y)=(p.x,p.y);
        let gear=if c.gear<0{"R".to_owned()}else{c.gear.to_string()};
        self.skew(x-22.,y-91.,44.,38.,4.,if hot{FIRE}else{a(LIGHT,0.92)});
        self.text(Speed,&gear,x,y-72.,45.,if hot{LIGHT}else{INK},0.5,0.);
        self.text(Speed,&format!("{:0.0}",c.speed()*3.6),x-4.,y+3.,127.,LIGHT,0.5,0.);
        self.text(Bold,"KM/H",x,y+70.,21.,LIGHT,0.5,2.);
        self.tank(g,x,y);
        if g.profile.hud==0{
            for (k,(v,col)) in [(c.brake,FIRE),(c.gas,MINT)].into_iter().enumerate(){
                let x=x+154.+k as f32*13.;
                self.rect(x,y-54.,8.,111.,a(INK,0.65));
                self.rect(x,y+57.-111.*v,8.,111.*v,col);
            }
        }
    }
    pub(super) fn alerts(&mut self,g:&Game){
        if g.rewind.active{return}
        let c=g.car();
        let (x,y)=(self.w*0.5,self.h*0.80);
        let bonus=g.field.skill[g.me];
        let special=self.line_result(g)||self.air_message(g)||self.drift_hud(g)||self.stunt_hud(g);
        let banner=if special{None}else if c.recovery>0.{Some(("RECOVERY".to_owned(),SUN))}
            else if c.launch>0.31{Some(("PERFECT  START".to_owned(),MINT))}
            else if c.arc.flux_drive(&g.track)>0.21{Some(("FLUX  DRIVE   x3".to_owned(),SUN))}
            else if c.arc.slingshot>0.584{Some(("SLINGSHOT".to_owned(),MINT))}
            else if c.arc.draft_clock>=1.{Some(("SLIPSTREAM   /   READY".to_owned(),MINT))}
            else if c.arc.draft_clock>0.15{Some(("SLIPSTREAM".to_owned(),MINT))}
            else if g.field.time()-bonus.at<1.41&&bonus.count>0{
                let mut text=if bonus.count>1{format!("CLEAN  PASS   x{}",bonus.count)}else{"CLEAN  PASS".into()};
                if bonus.gain>0{text.push_str(&format!("    +{}%",bonus.gain));}
                Some((text,MINT))
            }
            else if g.pass_age>0.{Some((if g.gained>1{format!("OVERTAKE   x{}",g.gained)}else{"OVERTAKE".to_owned()},MINT))}
            else if g.track.magnetic()&&c.arc.pad>0.63&&c.arc.chain>0{Some((format!("FLUX     {} / 3",c.arc.chain),ICE))}
            else if c.arc.pad>0.14&&c.arc.land<0.05{Some(("NITRO  PAD".to_owned(),ICE))}
            else if c.arc.overdrive&&c.boost>0.28{Some(("OVERDRIVE".to_owned(),SUN))}
            else if c.boost>0.4{Some(("NITRO".to_owned(),ICE))}
            else if c.draft>0.46{Some(("SLIPSTREAM".to_owned(),MINT))}
            else{None};
        if let Some((text,col))=banner{
            let y=y+45.;
            let w=self.width(Speed,&text,34.,1.6)+65.;
            self.skew(x-w*0.5,y-21.,w,42.,5.,a(INK,0.78));
            self.skew(x-w*0.5-7.,y-21.,4.,42.,5.,col);
            self.text(Speed,&text,x,y,34.,col,0.5,1.6);
            if c.arc.draft_clock>0.15&&text.starts_with("SLIPSTREAM"){
                let width=w-4.;
                self.skew(x-w*0.5-3.,y+23.,width,6.,1.,a(INK,0.82));
                self.skew(x-w*0.5-3.,y+23.,width*c.arc.draft_clock,6.,1.,MINT);
                if c.arc.draft_clock>=1.&&g.profile.guide&&g.profile.hud!=1{
                    self.skew(x-133.,y+32.,266.,36.,3.,a(INK,0.78));
                    self.text(Bold,"横に抜けて追加加速",x,y+49.,20.,LIGHT,0.5,1.);
                }
            }
        }
        let mut near=[0.;2];
        for i in 0..g.field.count{
            if i==g.me{continue}
            let other=g.field.cars[i];if other.out_tick>0{continue}let d=other.lane-c.lane;
            let gap=g.track.delta(other.s,c.s);
            if (-8.2..1.5).contains(&gap)&&d.abs()>0.7&&other.invuln<=0.{
                near[usize::from(d>0.)]=if gap.abs()<4.8{1.}else{0.5};
            }
        }
        for (i,v) in near.into_iter().enumerate(){
            if v>0.{
                let s=i as f32*2.-1.;let u=vec2(x+s*self.w*0.255,self.h*0.672);
                let r=Vec2::X*s*15.;let h=Vec2::Y*19.;
                self.path(&[u-h,u+r,u+h],9.,a(INK,0.56));
                self.path(&[u-h,u+r,u+h],5.,a(SUN,v));
            }
        }
    }
    pub(super) fn note(&mut self,g:&Game){
        let c=g.car();
        let pace=c.speed();
        let stunt=self.stunt_advice(g);
        if pace<10.||c.gear<=0||c.flying()&&!c.act.hop&&!g.track.gravel(){return}
        let t=&g.track;
        let lane=c.split_target(t,8.+pace*0.54,Some(c.steer_cmd)).map_or(c.lane,|p|p.0);
        let range=(pace*3.27).clamp(93.,428.);
        let scale=(c.spec().mu/1.318*(1.-0.134*g.event.rain())).sqrt();
        let mut limit=c.safe(t,g.event.rain());
        let mut curve=0f32;let mut best=0.;
        let mut target=limit;
        // Follow one bend to its apex. If another bend immediately follows,
        // keep the speed from the nearer one so the arrow and speed agree.
        for i in 1..=40{
            let d=i as f32*range/40.;
            let q=t.turn(c.s+d,lane);
            let v=t.approach(c.s+d,lane)*scale;
            if curve!=0.&&((curve*q<0.&&q.abs()>0.0015)||d-best>range*0.62){break}
            if d<pace*0.22{limit=limit.min(v+2.9);}
            target=target.min(v);
            if d<pace*0.33{continue}
            if q.abs()>if t.magnetic(){0.00373}else{0.0064}||q.abs()*pace*pace>55.{
                if curve==0.{curve=q;best=d;}
                else if q.abs()>curve.abs(){curve=q;}
            }
        }
        let braking=pace>limit*if c.act.drifting(){1.11}else{0.965};
        let cue=braking||pace>target*1.13&&pace>limit*0.78;
        let x=self.w*0.5+if g.show_mirror(){387.}else{0.};
        let y=78.;
        if !stunt&&curve!=0.{
            let sign=curve.signum();
            let col=if braking{FIRE}else if cue||curve.abs()>0.014{SUN}else{LIGHT};
            self.skew(x-88.,y-29.,176.,58.,5.,a(INK,0.83));
            let p=vec2(x-51.,y)+vec2(-7.*sign,2.);
            let angle:f32=if curve.abs()>0.011{1.52}else{0.995};
            let v=vec2(angle.sin()*sign,-angle.cos());
            let q=p+v*22.;
            self.path(&[p+Vec2::Y*15.,p,q],5.,col);
            self.tri(q+v*5.,q-v*7.+v.perp()*9.,q-v*7.-v.perp()*9.,col);
            self.text(Bold,&format!("{} m",(best/10.).round()as i32*10),x+28.,y,23.,LIGHT,0.5,0.4);
        }
        if cue&&pace>26.&&target<pace&&target<150.&&(!stunt||t.gravel()){
            let sy=y+if curve!=0.&&!stunt||stunt&&!c.flying(){32.}else{-18.};
            let label=(target*3.6/10.).round()as i32*10;
            self.skew(x-93.,sy,176.,40.,4.,if braking{a(FIRE,0.95)}else{SUN});
            self.text(Jp,&format!("目安  {label} km/h"),x-5.,sy+20.,20.,if braking{LIGHT}else{INK},0.5,0.2);
        }
    }
    fn finish(&mut self,g:&Game){
        if let Some(m)=g.event.mission(){self.challenge_flag(g,m);return}
        let x=self.w*0.5;let age=g.finish_age;
        let trial=g.event.mode==Mode::Trial;
        let pending=g.event.rule==Rule::Battle&&g.event.mode==Mode::Duel&&!g.field.finished(1-g.me)&&g.field.rank(g.me)>0;
        let win=g.field.rank(g.me)==0&&!trial&&!pending;
        let height=ease(age/0.28)*120.;
        self.rect(0.,0.,self.w,height,INK);
        self.rect(0.,self.h-height,self.w,height,INK);
        self.opacity=ease(age/0.26);
        let txt=if g.car().out_tick>0{"KNOCKED OUT"}else if win{"VICTORY"}else if g.record&&trial{"NEW RECORD"}else{"FINISH"};
        let y=self.h*0.235;
        let w=self.width(Speed,txt,138.,1.)+78.;
        self.skew(x-w*0.5,y-62.,w,124.,11.,if win{FIRE}else{a(INK,0.86)});
        self.text(Speed,txt,x,y,138.,LIGHT,0.5,1.);
        if trial&&crate::game::attack::medal(g.goals(),g.field.clock[0].best)>0{self.trial_finish(g);}
        else if g.car().out_tick>0{self.text(Bold,&format!("P{:02}     /     GATE  {:02}",g.field.rank(g.me)+1,g.field.cuts.round),x,self.h-56.,34.,LIGHT,0.5,2.);}
        else if g.event.rule==Rule::Battle{
            let [a,b]=g.field.special.points;
            let text=if g.me==0{format!("YOU    {a}     /     {b}    RIVAL")}else{format!("YOU    {b}     /     {a}    RIVAL")};
            self.text(Bold,&text,x,self.h-56.,34.,LIGHT,0.5,2.);
        }
        else{self.text(Bold,&stamp(g.field.clock[g.me].finish),x,self.h-56.,34.,LIGHT,0.5,2.);}
        if g.event.mode==Mode::Duel&&!g.field.finished(1-g.me){
            let v=(g.field.clock[g.me].finish+30.-g.field.time()).clamp(0.,30.);
            self.text(Jp,&format!("対戦相手を待っています    {:0.0} 秒",v.ceil()),x,60.,23.,SILVER,0.5,0.);
        }
        self.opacity=1.;
    }
}
