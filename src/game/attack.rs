//! A flying start, a reference drive and medals for each layout and surface.
use super::*;
use crate::{race::{Choice,COUNTDOWN},car::Assist};

pub const RIVALS:[&str;7]=["次のメダル","自己ベスト","BRONZE","SILVER","GOLD","PLATINUM","OFF"];
pub const NAMES:[&str;5]=["PERSONAL BEST","BRONZE","SILVER","GOLD","PLATINUM"];

// Base pace, platinum and digital reference input cadence. Each pair of
// rows is run forward and backwards on dry, damp and wet roads.
const PAR:[[(f32,f32,i32);3];crate::track::TRACK_COUNT*2]=[
    [(36.5,36.0,8),(37.0,36.5,10),(38.5,37.5,7)],
    [(36.5,34.5,8),(36.5,35.0,7),(37.5,36.0,9)],
    [(54.0,52.0,7),(54.5,52.5,9),(56.5,54.0,10)],
    [(53.5,52.0,7),(54.0,52.5,7),(56.0,54.5,8)],
    [(49.0,47.5,8),(50.0,48.0,8),(51.5,49.5,10)],
    [(49.5,48.5,10),(50.0,49.0,9),(52.0,51.0,7)],
    [(28.0,27.0,7),(28.5,27.5,8),(29.5,28.0,9)],
    [(28.5,26.0,9),(28.5,26.5,9),(29.5,27.5,7)],
    [(53.0,51.5,9),(53.5,52.0,7),(55.5,53.5,7)],
    [(53.5,51.0,7),(54.0,51.0,7),(56.0,53.5,10)],
    [(55.0,54.0,9),(55.5,54.0,8),(58.0,56.0,8)],
    [(54.5,53.0,9),(55.0,53.0,8),(57.0,54.5,10)],
    [(36.0,35.5,8),(36.0,36.0,8),(37.0,36.5,10)],
    [(35.5,35.0,7),(36.0,35.0,10),(37.0,36.0,10)],
    [(46.0,44.5,9),(46.5,45.5,10),(48.0,47.0,10)],
    [(48.0,43.0,9),(48.0,45.0,9),(49.5,45.0,9)],
    [(48.0,49.0,10),(48.5,48.5,10),(50.0,50.0,8)],
    [(46.5,47.0,9),(46.5,48.0,9),(48.0,47.0,10)],
    [(64.0,61.0,9),(64.5,61.0,9),(66.5,63.0,9)],
    [(61.5,60.0,9),(62.5,60.5,10),(65.0,63.0,7)],
    [(69.0,67.0,8),(69.5,68.0,10),(71.5,70.5,10)],
    [(70.0,66.0,7),(70.5,66.5,8),(72.5,70.5,9)],
    [(64.0,61.0,10),(65.0,62.0,8),(66.5,64.0,10)],
    [(63.0,64.5,9),(65.0,65.0,9),(67.0,67.5,7)],
    [(77.5,75.5,10),(78.0,75.0,9),(79.5,77.5,7)],
    [(72.0,70.0,9),(72.5,70.0,9),(74.5,71.0,7)],
    [(72.0,70.5,9),(72.5,70.5,9),(75.0,73.0,7)],
    [(71.0,69.0,9),(71.5,70.5,7),(74.0,72.5,9)],
    [(86.0,87.5,8),(86.5,87.5,8),(89.5,90.5,10)],
    [(81.0,80.0,9),(82.0,81.0,8),(85.0,83.5,9)],
];
fn reference(track:usize,rev:bool,weather:usize)->(f32,f32,i32){
    PAR[track*2+usize::from(rev)][match weather{2|5=>2,3=>1,_=>0}]
}
pub fn goals(track:usize,rev:bool,weather:usize)->[f32;4]{
    let (par,top,_)=reference(track,rev,weather);
    let [bronze,silver,gold]=[1.25_f32,1.13,1.055].map(|r|(par*r*2.).ceil()*0.5);
    [bronze,silver,gold,top]
}
pub fn medal(goals:[f32;4],time:f32)->usize{
    if time<=0.{return 0;}
    goals.iter().filter(|&&v|(time*1000.).round()<=v*1000.).count()
}
pub fn tier(selected:usize,goals:[f32;4],best:f32)->Option<usize>{
    match selected {
        0=>Some((medal(goals,best)+1)%5),
        1=>Some(0),
        2..=5=>Some(selected-1),
        _=>None,
    }
}
pub struct Target<'a>{
    pub tier:usize,
    pub goal:f32,
    lap:&'a Ghost,
}
impl Target<'_>{
    pub fn show(&self,time:f32)->Option<Car>{
        let rate=self.lap.length/self.goal;
        let mut car=self.lap.show(time*rate)?;
        car.vel*=rate;car.omega*=rate;
        Some(car)
    }
    pub fn delta(&self,time:f32,s:f32)->Option<f32>{
        let rate=self.lap.length/self.goal;
        self.lap.delta(time*rate,s).map(|d|d/rate)
    }
}
impl Game{
    pub fn goals(&self)->[f32;4]{goals(self.event.track,self.event.reverse,self.event.weather)}
    pub fn target(&self)->Option<Target<'_>>{
        let targets=self.goals();
        let tier=tier(self.profile.target,targets,self.ghost.length)?;
        let (lap,goal)=match tier{
            0=>(&self.ghost,self.ghost.length),
            3|4 if self.attack.expert.length>0.=>(&self.attack.expert,targets[tier-1]),
            _=>(&self.attack.reference,targets[tier-1])
        };
        (goal>0.&&lap.length>0.).then_some(Target{tier,goal,lap})
    }
    pub(super) fn compare_split(&mut self,timer:crate::race::Timer){
        let finish=timer.sector==0;
        let distance=if finish{self.track.len}else{self.track.len*(timer.sector as f32/3.)};
        let elapsed=if finish{timer.last_lap}else{timer.split_at-timer.lap_start};
        self.attack.earned=if finish&&timer.last_clean{medal(self.goals(),timer.last_lap)}else{0};
        let delta=self.target().and_then(|r|r.delta(elapsed,distance).map(|v|(r.tier,v)));
        self.attack.split_tier=delta.map_or(0,|v|v.0);
        self.attack.sector_delta=delta.map(|v|v.1);
    }
}

#[derive(Default)]
pub struct Attack {
    pub formation:Vec<Car>,
    pub reference:Ghost,
    expert:Ghost,
    pub previous:f32,
    pub sector_delta:Option<f32>,
    pub split_tier:usize,
    pub earned:usize,
}
impl Attack {
    fn expert_lap(t:&Track,setup:&Setup,initial:Car,coach:Choice)->Ghost{
        use crate::car::action::pacer::Pacer;
        let s=Setup{laps:1,players:[Choice{assist:Choice::default().assist,..coach},Choice::default()],..*setup};
        let cadence=reference(t.id,t.reverse,s.weather).2;
        let mut keys=Pacer::default();
        let mut f=Field::grid(t,s);f.tick=0;f.cars[0]=initial;
        let mut ghost=Ghost::default();
        for _ in 0..120*300{
            let v=keys.at(t,&f,&s,0,4,cadence);
            f.advance(t,&s,[v,Input::default()]);
            let clock=f.clock[0];let mut car=f.cars[0];
            if f.finished(0){
                if !clock.last_clean{return Ghost::default()}
                car.s=t.len;
                ghost.capture(&car,clock.last_lap,0.,coach);
                return ghost;
            }
            if clock.start>=0.&&(f.tick%4==0||ghost.length==0.){
                ghost.capture(&car,f.time()-clock.lap_start,0.,coach);
            }
        }
        Ghost::default()
    }
    pub fn new(t:&Track,setup:&Setup,previous:f32)->Self{
        let mut result=Self{previous,..Default::default()};
        let choice=setup.players[0];
        let rain=setup.rain();
        let mut c=Car::new(choice.model,choice.paint);
        c.livery=choice.livery;c.mods=choice.mods;
        let coach=Choice{paint:if choice.paint==5{1}else{5},livery:2,..choice};
        // Run in from the preceding corner. Use the exact state of this car on
        // handoff so grip, gear and engine speed remain continuous at GO.
        let begin=-560.;
        c.set_pose(t,begin,t.at(begin).line*0.68,32.);
        let mut rolling=std::collections::VecDeque::new();
        let mut start=None;
        for tick in 1..=360*120{
            let time=tick as f32*DT;
            let old=c.s;
            let mut v=c.driver(t,&[],0,0.994,rain,time+4.);
            if c.s< -42.{v.boost=false;c.energy=0.75;}
            c.tick(t,v,Assist::default(),rain);
            if result.formation.is_empty(){
                rolling.push_back(c);
                if rolling.len()>COUNTDOWN as usize+1{rolling.pop_front();}
                if c.s>= -43.{result.formation=rolling.drain(..).collect();}
            }
            if c.s<0.{continue}
            let at=|mark:f32|time-DT*((c.s-mark)/(c.s-old).max(0.001)).clamp(0.,1.);
            let lap_start=*start.get_or_insert_with(||at(0.));
            if c.s>=t.len{
                let duration=at(t.len)-lap_start;
                c.s=t.len;
                result.reference.capture(&c,duration,0.,coach);
                break
            }
            if tick%4==0||result.reference.length==0.{
                result.reference.capture(&c,time-lap_start,0.,coach);
            }
        }
        if let Some(&go)=result.formation.last(){
            result.expert=Self::expert_lap(t,setup,go,coach);
        }
        result
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn goals_and_live_splits(){
        let mut g=Game::new(Profile::default(),false);
        g.mode=Mode::Trial;
        g.go_grid(g.preview(),0);
        let goals=g.goals();
        assert_eq!(medal(goals,0.),0);
        for (i,time) in goals.into_iter().enumerate(){
            assert_eq!(medal(goals,time+0.001),i);
            assert_eq!(medal(goals,time+0.0003),i+1);
            assert_eq!(tier(0,goals,time),Some((i+2)%5));
            g.profile.target=i+2;
            let rival=g.target().unwrap();
            assert_eq!(rival.tier,i+1);
            let t=0.597*time;
            let pacer=rival.show(t).unwrap();
            assert!(rival.delta(t,pacer.s).unwrap().abs()<0.001);
            assert!((rival.delta(t+0.57,pacer.s).unwrap()-0.57).abs()<0.001);
            assert!(rival.show(time+0.001).is_none());
        }
        g.profile.target=1;
        assert!(g.target().is_none());
        g.profile.target=0;
        g.ready();
        for _ in 0..16000{
            let guide=crate::probe::autopilot(&g);
            g.tick(DT,guide,CameraInput::default(),Instant::now());
            if g.field.clock[0].laps==1{break}
        }
        assert!(g.ghost.length>0.);
        assert!(g.attack.sector_delta.unwrap()<0.);
        assert!(g.attack.earned>=1);
        assert_eq!(g.attack.split_tier,1);
        g.profile.target=1;
        assert_eq!(g.target().unwrap().goal,g.ghost.length);
        g.profile.target=6;
        assert!(g.target().is_none());
    }
    #[test]
    fn flying_starts(){measure(true)}
    #[test]
    #[ignore="prints medal calibration from scratch"]
    fn recalibrate(){measure(false)}
    fn measure(check:bool){
        for track in 0..crate::track::TRACK_COUNT{
            for reverse in [false,true] {
                let t=Track::new(track,reverse);
                for weather in [0,3,2]{
                    let mut setup=Setup{mode:Mode::Trial,track,reverse,weather,..Default::default()};
                    let mut times=Vec::new();
                    let targets=goals(track,reverse,weather);
                    assert!(targets.windows(2).all(|w|w[0]>w[1]));
                    let mut top=0_f32;
                    for model in 0..crate::car::CAR_COUNT{
                        setup.players[0].model=model;
                        let a=Attack::new(&t,&setup,0.);
                        assert_eq!(a.formation.len(),421);
                        let go=a.formation.last().unwrap();
                        assert!(go.s>= -43.&&go.s< -43.+go.speed()*DT*1.22+0.05&&go.hits==0,"{track} {reverse} {weather} {model} s={} hits={}",go.s,go.hits);
                        top=top.max(go.speed()*3.6);
                        let length=a.reference.length;
                        assert!((43.0..196.0).contains(&(t.len/length)),"speed out of range {track} {reverse} {weather} {model}, lap {length} s");
                        if check{assert!(length<=targets[2],"gold out of reach for {track} {reverse} {weather} {model}");}
                        if check&&model==0{
                            let lap=a.expert.length;
                            assert!(lap>0.&&lap<=targets[3],"platinum {track} {reverse} {weather} {lap} / {}",targets[3]);
                            assert!(a.expert.delta(lap,t.len).unwrap().abs()<0.0001);
                        }
                        assert!(a.reference.delta(length,t.len).unwrap().abs()<0.0001);
                        times.push((length*100.).round()as i32);
                    }
                    assert_eq!(times.len(),crate::car::CAR_COUNT);
                    println!("flying {track} {} {weather} {times:?} GO {:0.0}",reverse as u8,top);
                }
            }
        }
    }
}
