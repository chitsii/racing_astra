//! Application state, independent of the OS, renderer and audio device.
mod menu;
pub mod attack;
mod duel;
mod view;
mod inputs;
pub mod school;
pub mod retry;
mod showroom;
mod rewind;
#[cfg(test)]mod tests;
pub use menu::{Nav,Row,WEATHERS,LEVELS,weather_name};
pub use view::{CameraInput,View};
use crate::{
    car::{Car,Input,GRID,DT},race::{Field,Setup,Mode,POINTS},track::Track,
    profile::{Profile,Replay,Ghost},link::{Link,Update},rollback::Sync,
};
use std::time::Instant;

#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum Screen{
    Home,Event,Garage,Design,Tune,Duel,Code,Keypad,Wait,Loading,Run,Pause,Results,Replay,Photo,
    Options,Audio,Driving,Optics,Bindings,Controls,FlightGuide,Stats,Confirm,Leave,Match,Library,Missions,
}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum Cue{Move,Accept,Back,Beep,Go,Launch,Split,Lap,Pass,Clear,Win,Finish,Ready,PB,Shutter,Rewind,Shatter}
#[derive(Default)]
pub struct Photo{
    pub az:f32,pub height:f32,pub dist:f32,pub fov:f32,pub roll:f32,pub exposure:f32,pub focus:f32,pub aperture:f32,
}
pub struct Duel{
    pub masked:bool,
    pub link:Option<Link>,pub sync:Sync,pub code:String,pub fresh:bool,pub status:&'static str,
    pub ping:u32,pub direct:bool,pub launch:Option<Instant>,pub since:f32,pub wait:f32,
    pub bytes:u64,pub correction:[(f32,f32,f32,f32);2],pub idle:f32,pub peer_done:bool,pub completed:bool,
    pub score:[u32;2],pub lobby:crate::link::Lobby,pub closed:bool,pub next_sample:u32,
}
impl Default for Duel{
    fn default()->Self{Self{link:None,masked:false,bytes:0,sync:Sync::new(0),code:String::new(),fresh:false,status:"",ping:0,direct:false,
        launch:None,since:0.,wait:0.,correction:[(0.,0.,0.,0.);2],idle:0.,peer_done:false,completed:false,score:[0,0],lobby:Default::default(),closed:false,next_sample:0}}
}
pub struct Game{
    pub school:Option<school::School>,
    retry:retry::Recorder,
    pub(crate) input_edges:inputs::DriveKeys,
    pub bench:showroom::Bench,pub radio:Option<usize>,pub listening:Option<crate::audio::NowPlaying>,
    pub bindings:crate::controls::bindings::Editor,pub screen:Screen,pub selected:usize,pub prev:Vec<(Screen,usize)>,
    pub metrics:[crate::car::tune::Metrics;2],pub profile:Profile,pub event:Setup,pub tracks:[Track;crate::track::TRACK_COUNT],pub track:Track,pub field:Field,
    pub me:usize,pub duel:Duel,pub rewind:rewind::Rewind,
    pub preview_age:f32,pub preview_round:usize,pub record_page:usize,pub stage:usize,pub points:[i32;GRID],pub cup_order:[usize;GRID],
    pub clock:f32,pub time:f32,pub age:f32,pub cursor_age:f32,pub step:f64,
    pub quit:bool,pub pad:bool,pub focused:bool,pub cues:Vec<Cue>,pub toast:(String,f32),
    pub save:bool,pub dirty:bool,pub mode:Mode,pub record:bool,
    pub attack:attack::Attack,pub ghost:Ghost,pub run:Ghost,pub replay:Replay,pub review:Option<crate::profile::Exchange>,pub playhead:f32,pub rate:usize,pub playing:bool,
    pub library:crate::profile::Library,
    pub replay_cam:usize,pub focus:usize,pub hidden:bool,pub lookback:bool,pub snap:bool,pub photo:Photo,
    pub rise:f32,pub rotate:f32,pub finish_age:f32,pub pass_age:f32,pub gained:usize,pub last_rank:usize,pub best_speed:f32,
    last_event:i32,last_bonus:u16,last_pass:f32,pub hud_flash:f32,pub first_load:bool,pub load_frame:bool,pub shot:bool,pub reset:bool,pub up:bool,pub down:bool,
    pub rig:crate::camera::Rig,pub zoom:f32,pub filtered_turn:f32,pub hit:f32,pub in_race:bool,
}
impl Game{
    pub fn new(profile:Profile,save:bool)->Self{
        let event=profile.setup;
        let track=Track::new(0,false);
        let field=Field::grid(&track,event);
        Self{
            retry:Default::default(),school:None,input_edges:Default::default(),bench:Default::default(),radio:None,listening:None,bindings:Default::default(),metrics:Default::default(),screen:Screen::Home,selected:0,prev:vec![],profile,event,tracks:std::array::from_fn(|i|Track::new(i,false)),
            track,field,me:0,rewind:Default::default(),duel:Default::default(),preview_age:0.,preview_round:0,record_page:0,stage:0,points:[0;GRID],cup_order:std::array::from_fn(|i|i),
            clock:0.,time:0.,age:0.,cursor_age:0.,step:0.,quit:false,pad:false,focused:true,cues:vec![],toast:(String::new(),0.),
            save,dirty:false,mode:Mode::Race,record:false,
            library:if save{crate::profile::Library::open(crate::profile::folder().join("Replays"))}else{Default::default()},
            attack:attack::Attack::default(),ghost:Ghost::default(),run:Ghost::default(),replay:Default::default(),review:None,playhead:0.,rate:2,playing:true,
            replay_cam:0,focus:0,hidden:false,lookback:false,snap:true,photo:Photo::default(),
            rise:0.,rotate:0.,finish_age:0.,pass_age:0.,gained:0,last_rank:0,best_speed:0.,last_event:0,last_bonus:0,last_pass:-12.,hud_flash:0.,
            first_load:true,load_frame:false,shot:false,reset:false,up:false,down:false,rig:Default::default(),zoom:0.,filtered_turn:0.,hit:0.,in_race:false,
        }
    }
    pub fn car(&self)->&Car{&self.field.cars[self.me]}
    pub fn notify(&mut self,s:impl Into<String>){self.toast=(s.into(),2.75);}
    pub fn flush(&mut self){
        if self.save&&self.dirty{
            if self.profile.save().is_err(){self.notify("ドライバーデータを保存できません");}
            else{self.dirty=false;}
        }
    }
    pub fn rounds(&self)->&'static [crate::race::Round]{crate::race::SERIES[self.profile.series].1}
    pub fn last_round(&self)->bool{self.stage+1==self.rounds().len()}
    pub fn preview_drive(&self)->bool{
        !self.in_race&&(matches!(self.screen,Screen::Event|Screen::Missions)||self.prev.iter().any(|p|matches!(p.0,Screen::Event|Screen::Missions)))
    }
    pub fn scenery(&self)->Setup{
        if self.in_race{return self.event}
        let mut s=self.preview();
        if !self.preview_drive(){s.track=0;s.reverse=false;s.weather=1;}
        else if self.mode==Mode::Cup{
            (s.track,s.weather,s.reverse)=self.rounds()[self.preview_round%self.rounds().len()];
        }
        s
    }
    pub fn displayed_track(&self)->(usize,bool){
        let s=self.scenery();
        (s.track,s.reverse)
    }
    pub fn preview(&self)->Setup{
        if let Mode::Mission(i)=self.mode{return crate::challenge::configure(i as usize,&self.profile)}
        let mut s=self.profile.setup;s.mode=self.mode;
        if s.mode==Mode::Duel{s.rule=s.rule.online();}
        if !matches!(s.mode,Mode::Race|Mode::Duel){s.rule=crate::race::Rule::Circuit;}
        if self.mode==Mode::Cup{(s.track,s.weather,s.reverse)=self.rounds()[self.stage];}
        s
    }
    pub fn go_grid(&mut self,setup:Setup,me:usize){
        self.retry=Default::default();self.school=None;self.input_edges=Default::default();self.radio=None;self.event=setup;self.me=me;
        if self.track.id!=setup.track||self.track.reverse!=setup.reverse{self.track=Track::new(setup.track,setup.reverse);}
        let standings=(setup.mode==Mode::Cup&&self.stage>0).then_some(self.cup_order);
        self.field=Field::event_grid(&self.track,setup,self.profile.races,standings);
        // Both drivers know the session score at the next countdown.
        // Local career race counts may differ and must never set the side.
        if setup.mode==Mode::Duel&&self.opposite_grid(){
            self.field.reverse_sides(&self.track);
        }
        self.last_rank=self.field.rank(me);
        self.last_event=0;self.last_bonus=0;self.last_pass=-12.;self.record=false;self.best_speed=0.;self.step=0.;self.finish_age=0.;self.pass_age=0.;
        self.ghost=if setup.mode==Mode::Trial && self.save{Ghost::load(Profile::key(&setup)).unwrap_or_default()}else{Ghost::default()};
        self.attack=if setup.mode==Mode::Trial{
            let a=attack::Attack::new(&self.track,&setup,self.ghost.length);
            if let Some(c)=a.formation.first(){self.field.cars[0]=*c;}
            a
        }else{attack::Attack::default()};
        self.run=Ghost::default();self.replay=Replay::default();self.rewind=Default::default();
        self.load_frame=false;self.time=0.;self.zoom=0.;self.rig=Default::default();self.filtered_turn=0.;self.hit=0.;
        self.focus=me;self.reset=false;self.up=false;self.down=false;
        self.in_race=true;self.prev.clear();self.change(Screen::Loading,0);self.flush();
    }
    pub fn ready(&mut self){
        self.load_frame=true;self.first_load=false;
        if self.prev.last().is_some_and(|s|s.0==Screen::Library){
            self.change(Screen::Replay,0);return
        }
        if let Some(link)=self.duel.link.as_ref(){link.loaded();}else{self.change(Screen::Run,0);}
    }
    pub fn live(&self)->bool{self.screen==Screen::Run || self.screen==Screen::Leave}
    // An exercise uses the normal driving cues while the official clock
    // (including the peer's session) stays on the result screen.
    pub fn driving_cues(&self)->bool{self.attempt().is_some()||self.live()&&self.finish_age==0.}
    pub fn battle_cues(&self)->bool{!self.hidden&&(self.driving_cues()||self.review.is_some())}
    pub fn tick(&mut self,dt:f32,input:Input,cam:CameraInput,now:Instant){
        let dt=dt.clamp(0.,0.33);
        self.clock+=dt;self.age+=dt;self.cursor_age+=dt;self.preview_age+=dt;
        self.toast.1=(self.toast.1-dt).max(0.);
        if !self.library.poll(){self.notify("リプレイを保存できませんでした");}
        self.hud_flash=(self.hud_flash-dt).max(0.);
        if self.duel.link.is_some(){self.poll_duel(dt,now);}
        if self.attempt().is_some(){
            self.retry_step(dt,input,cam);
        }else if self.live(){
            if self.school.is_none()&&self.scrub(cam.rewind,dt){self.input_edges=Default::default();return}
            let rate=if let Some(d)=self.school{d.rate()}else{self.duel_rate()};self.step+=(dt*rate)as f64;
            let mut v=if self.screen==Screen::Leave||!self.focused{
                Input{stop:if self.car().speed()>1.5{0.46}else{0.},..Default::default()}
            }else{input};
            self.lookback=cam.back;
            if !self.focused||self.screen==Screen::Leave{self.input_edges=Default::default();}
            self.input_edges.sample(v);
            while self.step>=DT as f64{
                v.up=self.up;v.down=self.down;v.reset=self.reset;
                if !self.physics(self.input_edges.peek(v)){self.step=0.;break}
                self.input_edges.accept();
                self.up=false;self.down=false;self.reset=false;
                self.step-=DT as f64;
                if !self.live(){self.step=0.;break}
            }
            self.follow_action(dt,cam.spin);
        }else if self.screen==Screen::Replay {
            if self.playing{self.playhead+=dt*Self::RATES[self.rate];}
            if self.review.is_some_and(|e|self.playhead>=(e.at+1.32).min(self.replay.len())){
                self.pop();
            }else if self.playhead>=self.replay.len(){self.playhead=self.replay.len();self.playing=false;}
        }else if self.screen==Screen::Photo{self.photo.move_camera(cam,dt);}
        else if self.on_stand(){
            if self.inspecting(){self.rotate+=cam.spin*dt*1.18;self.rise=(self.rise+cam.zoom*dt*2.4).clamp(-1.01,3.48);}
            self.time+=dt;
            self.rev(dt,if self.inspecting(){input.gas}else{0.});
        }
        else if !self.in_race{self.time+=dt;}
        if !self.focused&&self.screen==Screen::Run&&self.duel.link.is_none(){self.act(Nav::Back);}
    }
    pub(crate) fn follow_action(&mut self,dt:f32,look:f32){
            if self.attempt().is_none(){self.time=self.field.time()+crate::race::COUNTDOWN as f32*DT;}
            let car=self.driving_field().cars[self.me];
            self.rig.update(&car,self.profile.optics,look,dt);
            let mut overhead=0f32;
            let mut above=0f32;
            let field=self.driving_field();
            for (n,other) in field.cars[..field.count].iter().enumerate(){
                if n==self.me||other.invuln>0.||self.track.apart(car.s,car.lane,other.s,other.lane){continue;}
                let d=self.track.delta(other.s,car.s);
                let dz=(other.lane-car.lane).abs();
                let w=((18.-(d+3.).abs())/8.).clamp(0.,1.)*((6.1-dz)/3.6).clamp(0.,1.);
                if other.act.hop{overhead=overhead.max(w*(other.arc.height/1.82).clamp(0.,1.));}
                if car.act.hop&&car.act.spin==0{
                    let aim=((21.-(d-4.).abs())/9.).clamp(0.,1.)*((6.6-dz)/3.8).clamp(0.,1.);
                    above=above.max(aim*(car.arc.height/2.25).clamp(0.,1.));
                }
            }
            let rate=if overhead>self.rig.danger{8.9}else{3.91};
            self.rig.danger+=(overhead-self.rig.danger)*(1.-(-dt*rate).exp());
            let amount=if self.profile.optics.fixed{0.}else{above};
            self.rig.attack+=(amount-self.rig.attack)*(1.-(-dt*6.45).exp());
            self.filtered_turn+=(car.omega-self.filtered_turn)*(1.-(-dt*7.9).exp());
            self.zoom+=(car.nitro()-self.zoom)*(1.-(-dt*4.4).exp());
            self.hit=self.feedback_car().impact.max((self.hit-dt*1.9).max(0.));
    }
    fn physics(&mut self,v:Input)->bool{
        if self.school.is_some(){return self.practice_step(v);}
        let s=self.event;
        if s.mode!=Mode::Duel&&self.finish_age==0.&&self.field.tick>0&&self.field.tick%2==0{
            self.rewind.push(self.field,self.best_speed);
        }
        let old_split=self.field.clock[self.me].split_at;
        let launch=self.field.skill[self.me].perfect;
        if self.duel.link.is_some(){
            if !self.duel.sync.advance(&mut self.field,&self.track,&s,v){return false}
            if self.duel.sync.packet_due(){self.packet();}
        }else if s.mode==Mode::Trial&&self.field.tick<0&&!self.attack.formation.is_empty(){
            self.field.tick+=1;
            let i=(self.field.tick+crate::race::COUNTDOWN) as usize;
            if let Some(c)=self.attack.formation.get(i){self.field.cars[0]=*c;}
        }else{self.field.advance(&self.track,&s,[v,Input::default()]);}
        let f=&self.field;
        match f.tick {
            -360|-240|-120=>self.cues.push(Cue::Beep),
            0=>self.cues.push(Cue::Go),_=>()
        }
        if s.mode!=Mode::Duel{
            self.replay.record(f);
            if matches!(s.mode,Mode::Race|Mode::Cup){self.retry.capture(f,[v,Input::default()],self.me);}
        }else{
            self.duel.sync.record_into(f,&mut self.duel.next_sample,&mut self.replay);
            self.retry.receive(&self.duel.sync,f);
        }
        if f.tick<=0{return true}
        if !launch&&f.skill[self.me].perfect{self.cues.push(Cue::Launch);}
        let now=f.time();let id=self.me;
        let c=f.cars[id];let timer=f.clock[id];
        if timer.finish<=0.{self.best_speed=self.best_speed.max(c.speed()*3.6);}
        self.pass_age=(self.pass_age-DT).max(0.);
        let rank=f.rank(id);
        if rank<self.last_rank&&now>1.&&self.finish_age==0.{
            self.gained=if self.pass_age>0.3{self.gained+1}else{1};
            self.pass_age=1.35;
            if now-self.last_pass>0.34{self.cues.push(Cue::Pass);self.last_pass=now;}
        }
        if self.last_rank<rank{self.pass_age=0.;}
        self.last_rank=rank;
        if let Some(m)=s.mission(){
            let a=f.challenge;
            if a.feedback>0.885&&matches!(m.kind,crate::challenge::Kind::Slalom|crate::challenge::Kind::Flux){
                self.cues.push(if a.latest>0{Cue::Clear}else{Cue::Back});
            }
        }else if timer.start>=0.&&self.finish_age==0.&&s.mode!=Mode::Duel{
            self.check_lap(timer,now,timer.split_at!=old_split);
        }
        let settled=if s.mode==Mode::Duel{self.duel.sync.settled(&self.field)}else{self.field};
        let special=&settled.special;
        let charge=&special.charges[id];
        let line=special.lines.as_ref().map(|l|l.racers[id]);
        let arrived=special.at.max(charge.at).max(settled.cuts.at).max(line.map_or(0,|r|r.at));
        if arrived>self.last_event{
            self.last_event=arrived;
            let cue=if let Some(r)=line{
                use crate::race::breakline::Outcome;
                match r.outcome{Outcome::Smash=>Cue::Shatter,Outcome::Vault=>Cue::Launch,_=>Cue::Clear}
            }else if settled.cuts.at>0{if settled.cuts.final_pair(){Cue::Launch}else{Cue::Clear}}else if special.passed>0{
                if special.owner(special.passed-1)==id{Cue::Clear}else{Cue::Split}
            }else if charge.gain<0{Cue::Back}else if charge.chain==0{Cue::Launch}else{Cue::Clear};
            if !settled.finished(id){self.cues.push(cue);}
        }
        if settled.skill[id].total>self.last_bonus{
            self.last_bonus=settled.skill[id].total;
            self.cues.push(Cue::Clear);
        }
        if settled.finished(id){
            if self.finish_age==0.{
                let win=if let Some(m)=s.mission(){m.stars(m.value(&settled))>0}else{settled.rank(id)==0&&s.mode!=Mode::Trial};
                self.cues.push(if win{Cue::Win}else{Cue::Finish});
                self.snap=true;self.prev.clear();self.screen=Screen::Run;
            }
            self.finish_age+=DT;
        }
        let terminal=if s.mode==Mode::Duel {
            id==0&&settled.duel_finished()
        }else{self.finish_age>=if s.mission().is_some(){2.16}else{3.4}};
        if terminal{self.finish(settled);}
        true
    }
    fn check_lap(&mut self,timer:crate::race::Timer,now:f32,split:bool){
        let key=Profile::key(&self.event);
        if self.event.mode==Mode::Trial&&split{self.compare_split(timer);}
        if split&&timer.sector==0{
            if timer.last_clean&&self.event.rule==crate::race::Rule::Circuit{
                let old=self.profile.best[key];
                let trial=self.event.mode==Mode::Trial;
                let overall=old==0.||timer.last_lap<old;
                let best=if trial{self.ghost.length<=0.||timer.last_lap<self.ghost.length}else{overall};
                if overall{self.profile.best[key]=timer.last_lap;self.dirty=true;}
                if best{self.record=true;}
                self.cues.push(if best{Cue::PB}else{Cue::Lap});
                if trial&&best&&timer.last_lap<899.{
                    let mut at_line=self.field.cars[0];
                    at_line.s=timer.laps as f32*self.track.len;
                    self.run.capture(&at_line,timer.last_lap,(timer.laps-1)as f32*self.track.len,self.event.players[0]);
                    self.ghost=std::mem::take(&mut self.run);
                    self.profile.ghost[key]=timer.last_lap;self.dirty=true;
                    if self.save&&self.ghost.save(key).is_err(){self.notify("ゴーストを保存できません");}
                }
            }
            self.run=Ghost::default();self.flush();
        }else if split{self.cues.push(Cue::Split);}
        if self.event.mode==Mode::Trial&&timer.finish<=0.&&(self.field.tick%4==0||self.run.length==0.){
            self.run.capture(&self.field.cars[0],now-timer.lap_start,timer.laps as f32*self.track.len,self.event.players[0]);
        }
    }
    fn finish(&mut self,settled:Field){
        if self.event.mode==Mode::Duel{
            self.duel.sync.record_into(&self.field,&mut self.duel.next_sample,&mut self.replay);
            self.retry.receive(&self.duel.sync,&self.field);
            self.replay.truncate(settled.time());
        }
        self.field=settled;
        let end=if settled.cars[self.me].out_tick>0{settled.cars[self.me].out_tick as f32*DT}else{settled.clock[self.me].finish};
        self.replay.index(self.me,settled.count,end);
        let rank=settled.rank(self.me);
        if self.event.mode==Mode::Duel{
            self.duel.completed=true;
            self.duel.score[settled.order[0]]+=1;
            self.packet();
        }
        if self.event.mode==Mode::Cup{
            for (pos,&id) in settled.order.iter().enumerate(){self.points[id]+=POINTS[pos];}
            self.cup_order.sort_by_key(|&id|(-self.points[id],settled.rank(id)));
            if self.last_round(){
                let slot=&mut self.profile.cup[self.profile.series*LEVELS.len()+self.event.difficulty];
                *slot=(*slot).max(self.points[0]);
            }
        }
        if let Mode::Mission(i)=self.event.mode{
            let m=crate::challenge::MISSIONS[i as usize];
            let score=m.value(&settled);
            let best=&mut self.profile.challenges[i as usize];
            if m.kind.beats(score,*best){*best=score;self.record=true;}
            self.profile.km+=m.length as f64/1000.;
        }else{
            if self.event.mode!=Mode::Trial{self.profile.races+=1;if rank==0{self.profile.wins+=1;}}
            self.profile.km+=settled.cars[self.me].s.max(0.)as f64/1000.;
        }
        self.profile.best_kph=self.profile.best_kph.max(self.best_speed);
        self.profile.first_run=false;self.dirty=true;self.flush();
        self.prev.clear();self.change(Screen::Results,0);
        if self.save&&!self.library.add(self.event,self.me,&settled,&self.replay){
            self.notify("リプレイを保存できませんでした");
        }
    }
}
