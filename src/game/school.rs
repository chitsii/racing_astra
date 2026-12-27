//! Short rolling starts with the actual two-player physics. No private
//! collision tests, bonus fuel or scripted results. One move per restart.
use super::*;

pub const LESSONS:u8=6;
pub const HOME_ROW:usize=5;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Step{Ready,Play,Won,Miss}
#[derive(Clone,Copy,Debug)]
pub struct School{
    pub lesson:u8,pub stage:Step,pub ticks:usize,pub after:usize,
    pub notes:u8,pub active:bool,pub waiting_release:bool,pub burn:usize,pub retries:u16,
}
impl School{
    fn new(lesson:u8)->Self{
        Self{lesson,stage:Step::Ready,ticks:0,after:0,notes:0,active:false,waiting_release:false,burn:0,retries:0}
    }
    pub fn moving(self)->bool{
        self.stage==Step::Play||self.stage==Step::Won&&self.after<=79
    }
    pub fn rate(self)->f32{
        if self.stage==Step::Play&&self.lesson==4&&self.ticks<114{0.56}
        else if self.stage==Step::Play&&self.lesson==1&&self.ticks<105{0.68}else{1.}
    }
    fn start_key(self,v:Input)->bool{
        if self.lesson==1||self.lesson>=3{v.gas>0.55}else{v.slide}
    }
    fn evaluate(&mut self,f:&Field)->Option<bool>{
        let c=&f.cars[0];
        if self.lesson==5{
            use crate::race::breakline::Outcome;
            let r=f.special.lines.as_ref()?.racers[0];
            if matches!(r.outcome,Outcome::Vault|Outcome::Charge){return Some(true)}
            if r.next>0||self.ticks>399{self.notes=7;return Some(false)}
            return None
        }
        let a=c.act;
        let success=match self.lesson{
            0=>a.stomps>0,1=>a.uppers>0,2=>c.drift.exits>0,4=>a.evade.count>0,
            _=>{
                if c.boost>0.76&&c.arc.held{self.burn+=1;}
                self.burn>=46&&c.speed()*3.6>=316.
            }
        };
        if success{return Some(true);}
        if a.taken>0||self.ticks>=[162,166,386,552,158][self.lesson as usize]{
            self.notes=match self.lesson{
                0 if c.arc.held||c.s>136.=>1,
                1 if a.hops!=0&&a.taken==0=>2,
                1=>3,
                2 if a.slide_age>0=>4,
                3 if self.burn==0=>5,
                4=>6,
                _=>0
            };
            return Some(false);
        }
        None
    }
}

impl Game{
    pub(crate) fn practice(&mut self,lesson:u8){
        self.mode=Mode::Race;
        let mut s=Setup{track:0,laps:1,..Default::default()};
        s.players[0].paint=self.profile.setup.players[0].paint;
        s.players[1].paint=if s.players[0].paint==2{5}else{2};
        s.players[1].livery=6;
        self.go_grid(s,0);
        self.setup_lesson(School::new(lesson%LESSONS));
    }
    fn setup_lesson(&mut self,school:School){
        let t=&self.track;
        self.event.rule=if school.lesson==5{crate::race::Rule::Breakline}else{crate::race::Rule::Circuit};
        let mut f=Field::grid(t,Setup{mode:Mode::Duel,..self.event});
        if let Some(l)=&mut f.special.lines{l.armed=1;l.right=1;l.raised=336;}
        f.count=if school.lesson<2||school.lesson==4{2}else{1};
        f.tick=480;
        let positions=[[(12.,0.,62.),(21.,0.,62.)],
            [(21.,0.,62.),(12.,0.,62.)],[(1595.,2.46,101.),(0.,0.,0.)],[(10.,0.,62.),(0.,0.,0.)],
            [(21.,0.,62.),(12.,0.,62.)],[(t.gates()[0]as f32-94.,3.23,68.),(0.,0.,0.)]];
        for (i,&(s,y,v)) in positions[school.lesson as usize].iter().enumerate(){
            let c=&mut f.cars[i];
            c.set_pose(t,s,y,v);c.energy=if i==0&&school.lesson==4{0.036}else{0.795};
        }
        f.sort();
        self.field=f;
        self.time=f.time()+crate::race::COUNTDOWN as f32*DT;
        self.school=Some(school);
        self.input_edges=Default::default();
        self.step=0.;self.filtered_turn=0.;self.hit=0.;self.zoom=0.;
        self.up=false;self.down=false;self.reset=false;self.rig=Default::default();self.snap=true;
    }
    pub(super) fn school_nav(&mut self,nav:Nav)->bool{
        let Some(d)=self.school else{return false};
        if self.screen!=Screen::Run{return false;}
        match nav{
            Nav::Back|Nav::Pause=>{
                self.cues.push(Cue::Back);self.home();self.select(HOME_ROW);
            }
            Nav::Help=>self.push(Screen::Controls),
            Nav::Next|Nav::Prev=>{
                let next=if nav==Nav::Next{d.lesson+1}else{d.lesson+LESSONS-1};
                self.cues.push(Cue::Move);self.setup_lesson(School::new(next%LESSONS));
            }
            Nav::Camera=>return false,
            _=>{}
        }
        true
    }
    pub(super) fn practice_step(&mut self,mut v:Input)->bool{
        let Some(mut d)=self.school else{return false};
        if v.reset{
            self.setup_lesson(School::new(d.lesson));
            return false
        }
        match d.stage{
            Step::Ready=>{
                if !d.start_key(v){d.active=true;}
                d.waiting_release=!d.active;
                if !d.active||!d.start_key(v){self.school=Some(d);return true}
                d.stage=Step::Play;
                self.cues.push(Cue::Go);
            }
            Step::Miss|Step::Won=>{
                d.after+=1;
                let won=d.stage==Step::Won;
                if d.after>=if won{145}else{93}{
                    if won{
                        if d.lesson+1==LESSONS{
                            self.home();self.notify("バトル練習クリア！");return false
                        }
                        self.setup_lesson(School::new(d.lesson+1));
                    }else{
                        let mut reset=School::new(d.lesson);
                        reset.retries=d.retries.saturating_add(1);
                        reset.notes=d.notes;
                        self.setup_lesson(reset);
                    }
                    return false;
                }
                if !won||d.after>79{self.school=Some(d);return true}
                v=Input{gas:1.,..Default::default()};
            }
            Step::Play=>{}
        }
        let other=Input{gas:1.,slide:matches!(d.lesson,1|4)&&d.ticks==0,..Default::default()};
        self.field.advance(&self.track,&Setup{mode:Mode::Duel,..self.event},[v,other]);
        d.ticks+=1;
        if d.stage==Step::Play&&let Some(won)=d.evaluate(&self.field){
            d.stage=if won{Step::Won}else{Step::Miss};
            self.cues.push(if won{Cue::Clear}else{Cue::Back});
        }
        self.school=Some(d);
        true
    }
}

#[cfg(test)]mod tests{
    use super::*;
    fn step(g:&mut Game,v:Input){g.tick(DT,v,Default::default(),Instant::now());}
    #[test]
    fn rolling_lessons_only_use_driving_inputs(){
        let mut g=Game::new(Profile::default(),false);
        g.select(HOME_ROW);g.act(Nav::Accept);assert_eq!(g.screen,Screen::Loading);
        g.ready();
        let w=Input{gas:1.,..Default::default()};
        let idle=Input::default();
        for n in 0..LESSONS{
            assert_eq!(g.school.unwrap().lesson,n);
            for _ in 0..45{step(&mut g,idle);}
            assert_eq!(g.school.unwrap().stage,Step::Ready);
            for _ in 0..970{
                let d=g.school.unwrap();let i=d.ticks;
                let v=match n{
                    0=>Input{slide:i<8,..w},
                    1=>Input{slide:(88..97).contains(&i),..w},
                    2=>Input{slide:i<=6,turn:if (61..72).contains(&i)||(101..219).contains(&i){-1.}else{0.},..w},
                    4=>Input{stop:if (39..72).contains(&i){1.}else{0.},..w},
                    5=>Input{slide:(96..106).contains(&i),..w},
                    _=>if (10..23).contains(&i){idle}else{w}
                };
                step(&mut g,v);
                if g.school.unwrap().stage!=Step::Play{break}
            }
            let d=g.school.unwrap();
            assert_eq!(d.stage,Step::Won,"{n} {d:?} {:?}",g.car().act);
            for _ in 0..171{step(&mut g,idle);}
        }
        assert_eq!(g.screen,Screen::Home);assert_eq!(g.profile.races,0);
        assert!(g.school.is_none()&&!g.in_race&&!g.dirty);
    }
    #[test]
    fn missed_jump_restarts_in_place_and_exit_preserves_settings(){
        let mut g=Game::new(Profile::default(),false);
        g.profile.setup.track=12;g.profile.setup.weather=4;
        g.practice(0);g.ready();
        let v=Input::default();step(&mut g,v);
        let start=g.car().s;
        step(&mut g,Input{slide:true,..v});
        for _ in 0..320{step(&mut g,v);}
        let d=g.school.unwrap();
        assert_eq!((d.lesson,d.stage,d.retries),(0,Step::Ready,1));
        assert_eq!(g.car().s,start);
        g.act(Nav::Prev);assert_eq!(g.school.unwrap().lesson,LESSONS-1);
        g.act(Nav::Next);assert_eq!(g.school.unwrap().lesson,0);
        g.act(Nav::Back);
        assert_eq!((g.screen,g.selected,g.profile.setup.track,g.profile.setup.weather),(Screen::Home,HOME_ROW,12,4));
    }
}
