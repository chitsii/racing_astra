//! One contact is audible once, from the listener's side of the exchange.
//! The right to play a hit comes from confirmed action counters. Position,
//! engine, camera and the player's own launch need no such delay.
use super::*;
use crate::car::action::{Action,Clash};

const JET:usize=35;
const SLAM:usize=36;
const RAM:usize=37;
const FLARE:usize=38;
const SPARKS:usize=39;

fn new_hit(now:Action,prev:Action)->bool{
    now.flash>0&&(now.stomps>prev.stomps||now.uppers>prev.uppers||now.taken>prev.taken)
}
impl Mixer{
    pub(super) fn battle(&mut self,scene:&Scene,stable:bool)->[bool;GRID]{
        let last=self.state.cars;
        let events=std::array::from_fn(|i|stable&&new_hit(scene.cars[i].action,last[i].action));
        let own=scene.cars.iter().enumerate().any(|(i,c)|c.close&&events[i]);
        for (i,c) in scene.cars.iter().enumerate(){
            if !scene.live||c.gain<0.048{continue}
            let a=c.action;
            let b=last[i].action;
            let practice=!self.state.live&&b.hops==0&&a.hops==1&&a.hop&&scene.surface.time-self.state.surface.time<=0.1;
            if (stable||practice)&&a.hops>b.hops{
                let pitch=1.07+self.noise()*0.052;
                let gain=if c.close{1.}else{c.gain*scene.rivals};
                self.one_shot(JET,0.213*gain,c.pan,pitch);
                if c.close{
                    self.tone(102.,47.,0.185,0.155,0.27);
                    self.one_shot(20,0.114,0.,1.53);
                    self.duck=self.duck.max(0.147);
                }
            }
            if stable&&a.evade.count>b.evade.count&&a.evade.burst>0{
                if c.close{
                    self.one_shot(FLARE,0.293,-0.29,1.51);
                    self.one_shot(JET,0.166,0.32,1.39);
                    self.tone(64.,184.,0.246,0.143,0.27);
                    self.duck=self.duck.max(0.173);
                }else{
                    self.one_shot(FLARE,0.246*c.gain*scene.rivals,c.pan,1.37);
                }
            }
            if !events[i]{continue}
            if !c.close{
                if !own&&a.clash.scored(){
                    self.one_shot(SLAM,0.63*c.gain*scene.rivals,c.pan,0.93);
                    self.one_shot(SPARKS,0.38*c.gain*scene.rivals,c.pan,1.15);
                }
                continue
            }
            let pan=c.pan*0.54;
            let variation=0.042*self.noise();
            match a.clash{
                Clash::Stomp=>{
                    self.one_shot(SLAM,0.83,pan,0.86+variation);
                    self.one_shot(12,0.354,-pan,1.17);
                    self.tone(108.,31.,0.322,0.23,0.25);
                    self.one_shot(FLARE,0.16,0.26,1.28);
                }
                Clash::Upper=>{
                    self.one_shot(RAM,0.79,pan,1.17+variation);
                    self.one_shot(13,0.43,-pan,1.33);
                    self.one_shot(25,0.345,0.,1.51);
                    self.tone(84.,299.,0.23,0.189,0.31);
                }
                Clash::Crushed|Clash::Launched=>{
                    self.one_shot(SLAM,0.826,pan,0.795+variation);
                    self.one_shot(10,0.35,-pan,0.922);
                    self.tone(179.,39.,0.41,0.16,0.35);
                }
                _=>continue
            }
            self.one_shot(SPARKS,0.42,-0.55,1.24+variation);
            self.one_shot(SPARKS,0.318,0.61,0.931-variation);
            self.duck=self.duck.max(0.752);
        }
        events
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::{car::Input,race::{Mode,Setup},profile::Profile};
    #[test]
    fn a_clash_is_an_edge_even_when_audio_updates_repeat(){
        let fresh=Action::default();
        let mut a=fresh;a.uppers=1;a.flash=137;a.clash=Clash::Upper;
        assert!(new_hit(a,fresh));
        assert!(!new_hit(fresh,a)&&!new_hit(a,a));
        let mut b=a;b.flash=0;
        assert!(!new_hit(b,fresh));
    }
    #[test] #[ignore]
    fn action_mix(){
        std::fs::create_dir_all("shots").unwrap();
        let mut audio=Mixer::new(48000,false).unwrap();
        let mut samples=Vec::new();
        let mut g=Game::new(Profile::default(),false);
        let mut stats=[0_u32;40];
        for music in [false,true]{
            g.profile.music=if music{Profile::default().music}else{0};
            for shot in 0..6{
                let front=shot==1||shot==2;
                let counter=shot==1||shot==3;
                let mut setup=Setup{mode:Mode::Duel,..Default::default()};
                setup.players[1].paint=2;
                g.go_grid(setup,0);g.ready();
                g.field.tick=590;
                g.field.cars[0].set_pose(&g.track,if shot==4{1595.}else if front{21.}else{12.},if shot==4{2.46}else{0.},if shot==4{101.}else{62.});
                g.field.cars[1].set_pose(&g.track,if front{12.}else{21.},0.,62.);
                if shot>=4{g.field.count=1;}
                g.cues.clear();
                for tick in 0..if shot==4{408}else{318}{
                    if tick>=46{
                        let n=tick-46;
                        let leap=Input{gas:1.,slide:n<8,
                            turn:if shot==4&&((61..72).contains(&n)||(101..219).contains(&n)){-1.}else{0.},..Default::default()};
                        let blocked=Input{gas:1.,slide:counter&&(76..85).contains(&n),..Default::default()};
                        let pair=if front{[blocked,leap]}else{[leap,blocked]};
                        g.field.advance(&g.track,&setup,pair);
                    }
                    if tick%2!=0{continue;}
                    let idx=audio.current;
                    audio.fill(&g,800,&mut samples);
                    let mut p=idx;
                    while p!=audio.current{
                        let k=audio.voices[p].index;
                        if k<stats.len(){stats[k]+=1;}
                        p=(p+1)%audio.voices.len();
                    }
                }
                println!("shot {shot} stomps {} uppers {} taken {} drift {}",g.car().act.stomps,g.car().act.uppers,g.car().act.taken,g.car().drift.exits);
            }
        }
        std::fs::write("shots/action.pcm",bytemuck::cast_slice(&samples)).unwrap();
        println!("sound triggers {stats:?}");
        assert_eq!(stats[SLAM]+stats[RAM],8);
        assert!(samples.iter().all(|x|x.abs()<29200));
    }
}

