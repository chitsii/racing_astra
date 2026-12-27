//! Headless windows still exercise both native swap chains, the renderer,
//! UI, sound, race loop and QUIC, using the same readiness path as real players.
use super::*;
use crate::link::Network;

const CAPTURE_AT:[[f32;3];crate::probe::TEST_ROUNDS]=[
    [4.85,5.21,19.],[5.14,20.,35.],[4.82,5.56,16.],[5.1,36.,62.],[5.2,31.,49.],
    [7.,19.,52.],[4.86,5.55,12.],[5.4,10.9,34.],[10.22,13.11,40.86],[5.12,33.28,71.],
];

pub(super) struct DuelRun {
    role:usize, network:Network, target:usize, current:usize, leaving:bool, voted:bool, captures:usize,
    screens:Screen, wall:Instant, largest_ping:u32, reviewed:bool, captured_review:bool,
    rehearsal:Option<(usize,String)>,
}
impl DuelRun{
    pub fn from_args(args:&[String])->Result<Option<Self>>{
        if !args.first().is_some_and(|v|v=="verify-window"){return Ok(None)}
        let role=usize::from(args.get(1).ok_or("expected host or guest")?=="guest");
        let target=args.get(2).ok_or("expected rounds")?.parse::<usize>()?.clamp(1,crate::probe::TEST_ROUNDS);
        let network=match args.get(3).map(String::as_str){
            Some("relay")=>Network::Relay,Some("lan")=>Network::Lan,_=>Network::Auto,
        };
        Ok(Some(Self{role,network,target,current:0,leaving:false,voted:false,captures:0,screens:Screen::Home,
            wall:Instant::now(),largest_ping:0,reviewed:false,captured_review:false,rehearsal:None}))
    }
    pub fn practice_input(&self,g:&Game,frame:usize)->crate::car::Input{
        let elapsed=g.attempt().map_or(0.,|p|p.elapsed);
        let start=self.rehearsal.as_ref().is_some_and(|(n,_)|frame>*n+4);
        crate::car::Input{gas:start as u8 as f32,slide:(0.81..0.96).contains(&elapsed),..Default::default()}
    }
    pub fn step(&mut self,g:&mut Game,d:&mut Display,frame:usize)->Result<()>{
        let guest=self.role==1;
        if self.screens!=g.screen{
            println!("{:.3} s  {:?}",self.wall.elapsed().as_secs_f64(),g.screen);
            self.screens=g.screen;
        }
        if self.wall.elapsed().as_secs()>(self.target as u64*270+120){return Err("duel integration timed out".into())}
        if frame==8{
            if g.screen!=Screen::Home{return Err("expected home".into())}
            g.profile.setup.laps=1;
            let (t,w,rev)=crate::probe::route(0);
            g.profile.setup.weather=if guest{2}else{w};
            g.profile.setup.reverse=rev;
            g.profile.setup.track=if guest{1}else{t};
            g.profile.setup.players[0].model=self.role;
            g.profile.setup.players[0].paint=if guest{4}else{0};
            g.profile.setup.players[0].mods=crate::car::Mods{
                tune:crate::car::tune::PRESETS[3+self.role].1,finish:self.role as u8+1,rim:4,number:67+self.role as u8,
            };
            g.profile.camera=if guest{2}else{0};
            g.select(3);g.act(Nav::Accept);
            g.select(4);for _ in 0..2{if g.profile.network!=self.network{g.act(Nav::Right);}}
            if g.profile.network!=self.network{return Err("network selection".into())}
            g.select(self.role);g.act(Nav::Accept);
            if !guest{g.select(6);g.act(Nav::Right);g.select(0);g.act(Nav::Accept);}
            if !g.entering(){return Err("room menu".into())}
            let code=std::env::var("ASTRA_VALIDATION_ROOM")?.to_ascii_uppercase();
            if guest{
                g.act(Nav::Down);g.act(Nav::Accept);
                if g.screen!=Screen::Keypad{return Err("keypad".into())}
                for key in code.chars(){
                    g.select(Game::KEYS.find(key).ok_or("unsupported test key")?);
                    g.act(Nav::Accept);
                }
                g.act(Nav::Next);
            }else{g.type_code(&code);}
            g.act(Nav::Help);
            if !g.duel.masked||g.duel.code!=code{return Err("room code".into())}
            g.act(Nav::Accept);
            if g.screen!=Screen::Wait{return Err("expected wait".into())}
        }
        if frame>8&&matches!(g.screen,Screen::Home|Screen::Code){return Err(format!("lost connection {}",g.toast.0).into())}
        if g.screen==Screen::Run{
            crate::probe::validate_round(g,self.current)?;
            if g.field.count!=2||g.me!=self.role{
                return Err("settings did not agree".into())
            }
            self.voted=false;
            self.largest_ping=self.largest_ping.max(g.duel.ping);
            let captured=self.captures%3;
            let route=crate::probe::route_index(self.current);
            // For the coastal duel catch the debris after the peers agree
            // on the impact. The time threshold remains a fallback.
            let shattered=route==6&&captured==2&&g.lines().is_some_and(|(l,t)|
                l.racers[..2].iter().any(|r|r.outcome==crate::race::breakline::Outcome::Smash&&t-r.at>=8));
            if self.captures/3==self.current&&(shattered||g.field.time()>CAPTURE_AT[route][captured]){
                d.gpu.save(&d.frame,&format!("shots/duel-{}-{}.png",self.role,self.captures))?;
                self.captures+=1;
            }
            if guest&&g.field.time()>21.&&!self.leaving{
                g.act(Nav::Back);self.leaving=true;
                if g.screen!=Screen::Leave{return Err("expected leave confirmation".into())}
            }
        }
        if g.screen==Screen::Leave&&g.age>0.28{
            g.act(Nav::Accept);
            if !g.live(){return Err("failed to return to duel".into())}
        }
        if g.screen==Screen::Results{
            if g.age>24.{return Err("missing finish or rematch acknowledgement".into())}
            if guest&&!self.reviewed&&self.current+1<self.target&&g.age>0.26&&g.duel.peer_done&&g.exchange().is_some(){
                g.act(Nav::Moment(true));
                if g.screen!=Screen::Replay||g.review.is_none(){return Err("could not open battle camera".into())}
                self.reviewed=true;
                return Ok(())
            }
            if !self.voted&&g.age>0.66&&g.duel.peer_done{
                crate::probe::check_stunts(g)?;
                let f=&g.field;
                self.current+=1;
                if !f.finished(0)||!f.finished(1){return Err("DNF".into())}
                println!("RESULT {}: {:.6} {:.6} P{} winner ({} hits, {} hits) {}",self.current,
                    f.clock[0].finish,f.clock[1].finish,f.order[0]+1,f.cars[0].hits,f.cars[1].hits,crate::probe::result_format(g));
                println!("Application payload {:.1} B/s  P2P {}  peak RTT {} ms  max rewind {} ticks  {} presents",
                    g.duel.bytes as f32/g.time,g.duel.direct,self.largest_ping,g.duel.sync.max_rewind,frame);
                if self.network==Network::Relay&&g.duel.direct||self.network==Network::Lan&&!g.duel.direct{
                    return Err("wrong route".into())
                }
                d.gpu.save(&d.frame,&format!("shots/duel-results-{}-{}.png",self.role,self.current))?;
                self.voted=true;
                if self.current==self.target&&guest{
                    if g.replay.len()<g.field.time()-0.25{return Err("duel replay shortened".into())}
                    g.select(2);g.act(Nav::Accept);
                    g.act(Nav::Next);g.act(Nav::Camera);g.act(Nav::Moment(true));
                    if g.screen!=Screen::Replay||g.focus!=0||g.playhead==0.{return Err("duel replay controls".into())}
                    return Ok(())
                }
            }
            if self.voted&&self.current<self.target{crate::probe::rematch_scenario(g,self.current)?;}
            if guest&&self.current==self.target{return Err("guest playback interrupted".into())}
            if self.current==self.target&&g.age>3.{
                println!("VALIDATED {} rounds",self.target);g.quit=true;
            }
        }
        if guest&&g.screen==Screen::Replay&&let Some(e)=g.review{
            if g.age>13.{return Err("battle replay did not return".into())}
            if let Some((start,ref status))=self.rehearsal&&let Some(a)=g.attempt(){
                if *status!=crate::probe::result_format(g){return Err("exercise changed result".into())}
                if frame==start+3{d.gpu.save(&d.frame,"shots/duel-ready.png")?;}
                if a.stage==crate::game::retry::Stage::Done{
                    d.gpu.save(&d.frame,"shots/duel-retry.png")?;
                    println!("PRACTICE {:?} delta {:.1} m, original standings preserved",a.outcome,a.difference);
                    g.act(Nav::Back);
                    if g.screen!=Screen::Results||g.attempt().is_some(){return Err("retry exit".into())}
                }
                return Ok(())
            }
            if !self.captured_review&&g.playhead>=e.at+0.016{
                self.captured_review=true;
                d.gpu.save(&d.frame,"shots/duel-review.png")?;
                println!("BATTLE CAM {:?} before impact {:.1}% rival P{}",e.result,e.fuel*100.,e.rival+1);
                if !g.begin_retry(){return Err("confirmed battle missing from rehearsal".into())}
                self.rehearsal=Some((frame,crate::probe::result_format(g)));
            }
            return Ok(())
        }
        if guest&&g.screen==Screen::Replay&&g.age>0.34{
            d.gpu.save(&d.frame,"shots/duel-playback.png")?;
            g.act(Nav::Photo);
        }
        if guest&&g.screen==Screen::Photo{
            if g.age>38.{return Err("room did not close".into())}
            if g.duel.closed{
                g.act(Nav::Back);
                if g.screen!=Screen::Replay{return Err("lost replay after disconnect".into())}
                g.act(Nav::Back);
                if g.screen!=Screen::Results||g.selected!=0{return Err("results after disconnect".into())}
                println!("VALIDATED {} rounds, replay survived partner disconnect",self.target);
                g.quit=true;
            }
        }
        Ok(())
    }
}
