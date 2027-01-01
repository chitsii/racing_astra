use super::*;
use bindings::{Action::*,Layout};
use crate::profile::Profile;
fn sample(p:&mut Pad,g:&mut Game,buttons:u16,lx:i16,gas:u8,brake:u8)->(Input,CameraInput){
    p.apply(g,PadState{buttons,lx,right_trigger:gas,left_trigger:brake,..Default::default()},1./60.)
}

#[test]
fn trackpad_steps_rows_without_dropping_small_photo_changes(){
    let mut g=Game::new(Profile::default(),false);
    let mut c=Controls::default();
    let start=g.selected;
    c.scroll_pixels(&mut g,-25.,true);
    c.scroll_pixels(&mut g,-8.,true);
    c.scroll_pixels(&mut g,-23.,false);
    assert_eq!(g.selected,start);
    c.scroll_pixels(&mut g,-1.,false);
    assert_eq!(g.selected,start+1);
    c.scroll_pixels(&mut g,0.,false);
    c.scroll_pixels(&mut g,18.,false);
    c.scroll_pixels(&mut g,-10.,false);
    c.scroll_pixels(&mut g,14.,false);
    assert_eq!(g.selected,start+1);
    c.scroll_pixels(&mut g,18.,false);
    assert_eq!(g.selected,start);
    g.screen=Screen::Photo;
    g.photo.dist=10.;
    c.scroll_pixels(&mut g,2.,true);
    assert!(g.photo.dist<10.&&g.photo.dist>9.9);
}

#[test]
fn disconnect_stops_solo_but_keeps_an_online_race_live(){
    for online in [false,true]{
        let mut g=Game::new(Profile::default(),false);
        g.go_grid(g.preview(),0);g.ready();
        if online{g.event.mode=crate::race::Mode::Duel;}
        let mut p=Pad::default();
        p.last=pad::START;p.direction=Some(Nav::Up);
        g.pad=true;
        p.disconnected(&mut g);
        assert!(!g.pad);
        assert_eq!(p.last,0);
        assert_eq!(p.direction,None);
        assert_eq!(g.screen,if online{Screen::Run}else{Screen::Pause});
    }
}

#[test]
fn remap_persistence(){
    let mut g=Game::new(Profile::default(),false);
    g.act(Nav::Help);
    assert_eq!(g.screen,Screen::Controls);g.act(Nav::Accept);
    assert_eq!(g.screen,Screen::Bindings);
    g.select(0);g.act(Nav::Accept);g.capture_key(K::KeyS);
    assert_eq!(g.key_name(Gas),"S");assert_eq!(g.key_name(Brake),"W");
    g.select(1);g.act(Nav::Accept);g.capture_key(K::F11);assert_eq!(g.bindings.waiting,Some(1));
    g.capture_key(K::Escape);assert_eq!(g.bindings.waiting,None);
    g.select(5);g.act(Nav::Accept);g.capture_key(K::KeyG);
    let mut p=Pad::default();
    g.act(Nav::Next);g.act(Nav::Accept);
    sample(&mut p,&mut g,pad::A,0,0,0);
    assert_eq!(g.bindings.waiting,None);assert_eq!(g.key_name(Jump),"A");
    assert_eq!(g.key_name(Boost),"B");
    g.act(Nav::Next);g.select(3);g.act(Nav::Right);assert!(g.profile.input.reverse);
    let restored:Profile=serde_json::from_slice(&serde_json::to_vec(&g.profile).unwrap()).unwrap();
    let mut g=Game::new(restored,false);g.go_grid(g.preview(),0);g.ready();
    let mut held=Controls::default();held.pad.search=1.;
    held.held.extend([K::KeyS,K::KeyG,K::KeyA,K::Backspace]);
    let (v,cam)=held.poll(&mut g,0.01);
    assert_eq!((v.gas,v.stop,v.turn),(1.,0.,-1.));assert!(v.boost&&cam.rewind);
    held.release();
    assert_eq!(held.poll(&mut g,0.01).0.gas,0.);
    let (v,_)=sample(&mut p,&mut g,pad::B|pad::RIGHT_SHOULDER,i16::MAX,0,255);
    assert!(v.boost&&!v.slide&&g.up);assert_eq!(v.turn,1.);assert_eq!((v.gas,v.stop),(1.,0.));
    let (v,cam)=sample(&mut p,&mut g,pad::A|pad::DPAD_LEFT,i16::MIN,255,0);
    assert!(v.slide&&!v.boost&&cam.rewind);assert_eq!(v.turn,-1.);assert_eq!((v.gas,v.stop),(0.,1.));
    sample(&mut p,&mut g,pad::Y,0,0,0);
    assert_eq!(g.profile.camera,1);
    sample(&mut p,&mut g,pad::Y,0,0,0);
    assert_eq!(g.profile.camera,1);
    sample(&mut p,&mut g,pad::START,0,0,0);
    assert_eq!(g.screen,Screen::Pause);
    sample(&mut p,&mut g,pad::B,0,0,0);
    assert_eq!(g.screen,Screen::Run);
}
#[test]
fn analog_ranges_and_swaps(){
    let mut l=Layout::default();
    for v in [0,1,5111,-5111]{assert_eq!(l.axis(v),0.);}
    for i in [0,4,7,10]{
        l.curve=i;l.steering=i;l.trigger=i;
        let mut old=-1.;
        for v in i16::MIN..=i16::MAX{
            let actual=l.axis(v);assert!(actual>=old&&actual<=1.);old=actual;
        }
        assert_eq!(l.pedal(0),0.);assert_eq!(l.pedal(255),1.);
    }
    for _ in 0..2{
        for i in 0..bindings::ACTIONS.len(){let key=l.key(bindings::ACTIONS[(i+1)%bindings::ACTIONS.len()]);assert!(l.capture(i,key));}
        for i in 0..bindings::BUTTONS.len(){l.cycle(i,1);let a=bindings::BUTTONS[i];assert!(l.bit(a)!=0);}
    }
    let mut codes=std::collections::HashSet::new();
    for a in bindings::BUTTONS{assert!(codes.insert(l.bit(a)));}
}

#[test]
fn extend_audio_controls(){
    let mut p=Profile::default();
    p.input.capture(0,K::KeyM);
    p.input.button(0,12);
    let mut v=serde_json::to_value(&p).unwrap();
    for f in ["keys","buttons"]{v["input"][f].as_array_mut().unwrap().pop();}
    let old:Profile=serde_json::from_value(v).unwrap();
    assert_eq!(old.input.key(Gas),K::KeyM);
    assert_eq!(old.input.bit(Jump),pad::DPAD_RIGHT);
    assert_ne!(old.input.key(Radio),K::KeyM);
    assert_ne!(old.input.bit(Radio),pad::DPAD_RIGHT);
    let mut g=Game::new(Profile::default(),false);
    g.go_grid(g.preview(),0);g.ready();
    let mut pad=Pad::default();
    let count=crate::audio::PLAYLIST.len()-1;
    for id in 0..count{
        sample(&mut pad,&mut g,pad::DPAD_RIGHT,0,0,0);
        sample(&mut pad,&mut g,pad::DPAD_RIGHT,0,0,0);
        assert_eq!(crate::audio::music_index(&g),(id+2)%count);
        sample(&mut pad,&mut g,0,0,0,0);
    }
    assert_eq!(g.profile.radio,0);
}

// Exercise the physical key mappings, including Windows repeat messages
// and key transitions arriving at a different rate from the simulation.
fn key(controls:&mut Controls,g:&mut Game,k:K,pressed:bool){
    if controls.held.contains(&k)==pressed{return;}
    controls.key_input(g,k,if pressed{ElementState::Pressed}else{ElementState::Released},false,None);
}
fn drive(g:&mut Game,controls:&mut Controls,v:Input,dt:f32){
    for (k,on) in [(K::KeyW,v.gas>0.),(K::KeyS,v.stop>0.),(K::KeyA,v.turn<0.),
        (K::KeyD,v.turn>0.),(K::Space,v.slide)]{
        key(controls,g,k,on);
    }
    // Never touch a real controller during a scripted keyboard run.
    controls.pad.search=10.;
    let (input,cam)=controls.poll(g,dt);
    assert_eq!((input.gas,input.stop,input.turn,input.slide),(v.gas,v.stop,v.turn,v.slide));
    assert!(!input.analog&&!input.boost&&!input.ai);
    g.tick(dt,input,cam,std::time::Instant::now());
    g.cues.clear();
}

#[test]
fn lessons_with_space_and_wasd_from_30_to_240_hz(){
    use crate::game::school::{HOME_ROW,Step};
    for fps in [30,60,144,240]{
        let dt=1./fps as f32;
        let mut g=Game::new(Profile::default(),false);
        let mut keys=Controls::default();
        g.select(HOME_ROW);key(&mut keys,&mut g,K::Enter,true);key(&mut keys,&mut g,K::Enter,false);
        g.ready();
        let idle=Input::default();
        let mut won=0;
        for _ in 0..fps*27{
            let Some(d)=g.school else{break};
            assert_ne!(d.stage,Step::Miss,"{fps} Hz, lesson {}",d.lesson);
            if d.stage==Step::Won{won|=1<<d.lesson;}
            let i=d.ticks;
            let mut v=idle;
            if d.active&&matches!(d.stage,Step::Play|Step::Ready){
                v.gas=1.;
                match d.lesson{
                    0=>v.slide=i<8,
                    1=>v.slide=(88..97).contains(&i),
                    2=>{
                        v.slide=i<8;
                        if (61..72).contains(&i)||(101..219).contains(&i){v.turn=-1.;}
                    }
                    4=>if (39..72).contains(&i){v.stop=1.},
                    5=>v.slide=(96..106).contains(&i),
                    _=>if (10..23).contains(&i){v.gas=0.},
                }
            }
            drive(&mut g,&mut keys,v,dt);
        }
        assert_eq!((g.screen,won,g.profile.races),(Screen::Home,(1<<crate::game::school::LESSONS)-1,0),"{fps}");
    }
}

#[test]
fn race_to_review_and_practice_use_separate_controls(){
    use crate::car::{DT,action::pacer::Pacer};
    let mut g=Game::new(Profile::default(),false);
    let mut keys=Controls::default();
    g.profile.setup.laps=1;g.go_grid(g.preview(),0);g.ready();
    let mut line=Pacer::default();
    for _ in 0..120*150{
        let v=if g.finish_age>0.{Input{gas:1.,..Default::default()}}else{
            line.at(&g.track,&g.field,&g.event,0,4,0)
        };
        drive(&mut g,&mut keys,v,DT);
        if g.screen==Screen::Results{break;}
    }
    assert_eq!((g.screen,g.selected,g.profile.races),(Screen::Results,0,1));
    assert!(g.exchange().is_some());
    // The same W must not move the highlight off Retry.
    assert!(keys.held.contains(&K::KeyW));
    for _ in 0..8{keys.key_input(&mut g,K::KeyW,ElementState::Pressed,true,None);}
    assert_eq!(g.selected,0);
    key(&mut keys,&mut g,K::KeyW,false);
    for k in [K::Tab,K::Space]{
        key(&mut keys,&mut g,k,true);
        key(&mut keys,&mut g,k,false);
    }
    assert!(g.attempt().is_some());
    drive(&mut g,&mut keys,Input::default(),DT);
    for i in 0..475{
        let v=Input{gas:1.,slide:(67..75).contains(&i),turn:if (113..124).contains(&i){1.}else{0.},..Default::default()};
        drive(&mut g,&mut keys,v,DT);
    }
    assert_eq!(g.attempt().unwrap().stage,crate::game::retry::Stage::Done);
    key(&mut keys,&mut g,K::Escape,true);
    assert_eq!((g.screen,g.selected,g.profile.races),(Screen::Results,0,1));
    key(&mut keys,&mut g,K::KeyW,false);
    key(&mut keys,&mut g,K::KeyW,true);
    assert_eq!(g.selected,g.rows().len()-1);
}

#[test]
fn rolling_lessons_use_the_players_trigger_and_jump_bindings(){
    use crate::game::school::Step;
    for swap in [false,true]{
        let mut g=Game::new(Profile::default(),false);
        let mut p=Pad::default();
        g.profile.input.reverse=swap;
        if swap {g.profile.input.button(0,1);}
        g.profile.rumble=false;
        let hop=g.profile.input.bit(Jump);
        let nitro=g.profile.input.bit(Boost);
        assert_ne!(hop,nitro);
        g.practice(0);g.ready();
        let mut wins=0;
        let mut hold=0;
        for _ in 0..60*30{
            let Some(d)=g.school else{break};
            if d.stage==Step::Won{wins|=1<<d.lesson;}
            assert_ne!(d.stage,Step::Miss,"swap={swap} {d:?}");
            let mut buttons=0;
            let mut stick=0;
            let mut gas=0;
            let t=d.ticks;
            if d.lesson==1&&d.stage==Step::Ready&&hold<17{
                if hold>0{assert!(d.waiting_release);}
                hold+=1;gas=255;
            }else if d.active&&matches!(d.stage,Step::Ready|Step::Play){
                gas=255;
                match d.lesson{
                    0=>if t<8{buttons=hop;},
                    1=>if (88..97).contains(&t){buttons=hop;},
                    2=>{
                        if t<8{buttons=hop;}
                        if (61..72).contains(&t)||(101..219).contains(&t){stick=i16::MIN;}
                    }
                    4=>if (32..78).contains(&t){stick=i16::MAX;},
                    5=>if (28..89).contains(&t){stick=i16::MIN;},
                    _=>buttons=nitro,
                }
            }
            let (rt,lt)=if swap{(0,gas)}else{(gas,0)};
            let (input,cam)=sample(&mut p,&mut g,buttons,stick,rt,lt);
            g.tick(1./60.,input,cam,std::time::Instant::now());
            g.cues.clear();
        }
        assert_eq!((g.screen,wins,g.profile.races),(Screen::Home,(1<<crate::game::school::LESSONS)-1,0));
    }
}

