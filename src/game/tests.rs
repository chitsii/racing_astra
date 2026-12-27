use super::*;
use crate::car::{Assist,SPECS};
use crate::track::COURSES;

#[test]
fn mission_round_trip(){
    let mut g=Game::new(Profile::default(),false);
    g.profile.setup.players[0].model=5;
    g.select(4);g.act(Nav::Accept);
    assert_eq!(g.screen,Screen::Missions);
    assert_eq!(g.preview().players[0].model,0);
    g.act(Nav::Prev);
    assert_eq!(g.profile.selected_mission,crate::challenge::COUNT-crate::challenge::PER_PAGE);
    g.act(Nav::Down);g.act(Nav::Down);g.act(Nav::Next);
    assert_eq!(g.profile.selected_mission,2);
    g.select(0);g.act(Nav::Accept);g.ready();
    let mut input=Input{gas:1.,boost:true,..Default::default()};
    for _ in 0..120*30{
        input.gas=if g.field.tick< -4{0.}else{1.};
        g.tick(DT,input,Default::default(),Instant::now());
        if g.screen==Screen::Results{break}
    }
    assert_eq!(g.screen,Screen::Results);
    assert!(g.profile.challenges[0]>220.);
    assert!(g.record&&g.profile.best.iter().all(|b|*b==0.));
    assert_eq!(g.profile.races,0);
    assert!((g.profile.km-0.574).abs()<0.001);
    g.act(Nav::Right);g.act(Nav::Accept);
    assert_eq!(g.event.mode,Mode::Mission(1));g.ready();
    for _ in 0..120*12{g.tick(DT,input,Default::default(),Instant::now());}
    let progress=g.field.challenge;assert!(progress.gate>1);
    for _ in 0..70{g.tick(1./30.,Input::default(),CameraInput{rewind:true,..Default::default()},Instant::now());}
    assert!(g.rewind.active);assert!(g.field.challenge.gate<progress.gate);
    assert!(g.field.challenge.points<=progress.points);
    g.home();
    assert_eq!(g.selected,4);
    assert_eq!(g.preview().players[0].model,5);
    g.act(Nav::Accept);assert_eq!(g.selected,1);
    g.act(Nav::Back);assert!(!g.in_race);
    assert_eq!(g.preview().players[0].model,5);
}

#[test]
fn garage_builds_follow_the_vehicle(){
    use crate::car::tune::PRESETS;
    let mut g=Game::new(Profile::default(),false);
    g.select(6);g.act(Nav::Accept);
    assert_eq!(g.screen,Screen::Garage);
    g.select(3);g.act(Nav::Accept);
    assert_eq!(g.screen,Screen::Design);
    for _ in 0..3{g.act(Nav::Next);}
    for row in 0..7{g.select(row);g.act(Nav::Left);}
    g.act(Nav::Back);
    g.select(4);g.act(Nav::Accept);
    assert_eq!(g.screen,Screen::Tune);
    g.act(Nav::Right);g.act(Nav::Right);
    assert_eq!(g.preview().players[0].mods.tune,PRESETS[2].1);
    assert!(g.metrics[1].lateral>g.metrics[0].lateral);
    g.select(1);g.act(Nav::Right);g.act(Nav::Right);
    let active=g.preview().players[0];
    assert_eq!(active.mods.tune.final_drive,5);
    assert_eq!(active.mods.number,29);
    assert_eq!(active.mods.rim,251);assert_eq!(active.mods.finish,3);
    assert_eq!(active.livery,7);assert_eq!(active.paint,19);
    g.act(Nav::Back);g.act(Nav::Next);
    assert_eq!(g.preview().players[0].mods,Default::default());
    let bytes=serde_json::to_vec(&g.profile).unwrap();
    let mut restored=Game::new(serde_json::from_slice(&bytes).unwrap(),false);
    restored.select(6);restored.act(Nav::Accept);restored.act(Nav::Prev);
    restored.act(Nav::Back);
    let spec=restored.preview();
    assert!(spec.valid());assert_eq!(spec.players[0].mods,active.mods);
    restored.go_grid(spec,0);
    assert_eq!(restored.car().mods,active.mods);
    restored.mode=Mode::Trial;restored.go_grid(restored.preview(),0);
    assert_eq!(restored.car().mods,active.mods);
}

#[test]
fn replay_library_and_navigation(){
    use crate::profile::Library;
    let dir=std::env::temp_dir().join(format!("AstraReplayTest_{}_{:016x}",std::process::id(),rand::random::<u64>()));
    std::fs::create_dir(&dir).unwrap();
    let mut g=Game::new(Profile::default(),false);
    let mut bank=Library::open(dir.clone());
    let mut settings=Setup{mode:Mode::Duel,track:2,reverse:true,..Default::default()};
    settings.players[1].model=5;
    settings.players[1].mods.tune=crate::car::tune::PRESETS[1].1;
    settings.players[1].mods.number=89;
    let track=Track::new(2,true);
    let mut f=Field::grid(&track,settings);f.tick=0;
    let mut run=Replay::default();
    for i in 0..960{
        f.advance(&track,&settings,[Input{gas:1.,..Default::default()};2]);
        if i==468{f.cars[1].impact=0.78;f.cars[1].hits=1;}
        run.record(&f);
    }
    for i in 0..10{
        settings.players[1].paint=i;
        assert!(bank.add(settings,1,&f,&run));
    }
    drop(bank);
    g.library=Library::open(dir.clone());assert_eq!(g.library.items.len(),8);
    for (i,item) in g.library.items.iter().enumerate(){assert_eq!(item.setup.players[1].paint,9-i);}
    g.select(8);g.act(Nav::Accept);assert_eq!(g.screen,Screen::Library);
    g.act(Nav::Accept);assert_eq!(g.screen,Screen::Loading);g.ready();
    assert_eq!(g.screen,Screen::Replay);
    assert!(g.event.reverse&&g.track.id==2&&g.focus==1);
    assert_eq!(g.car().model,5);
    assert_eq!(g.car().mods,settings.players[1].mods);
    assert!(g.replay.moments.iter().any(|m|m.1==crate::profile::Highlight::Impact));
    g.act(Nav::Moment(true));assert!(g.playhead>1.);
    g.act(Nav::Photo);assert!(g.is_replay());g.act(Nav::Back);
    g.act(Nav::Prev);assert_eq!(g.focus,0);
    g.playhead=g.replay.len();
    assert!((g.view(1.77).cars[1].s-f.cars[1].s).abs()<0.001);
    g.act(Nav::Back);assert_eq!(g.screen,Screen::Library);assert!(!g.in_race);
    g.act(Nav::Back);assert_eq!(g.screen,Screen::Home);assert_eq!(g.me,0);
    for i in 0..8{
        let path=dir.join(format!("race_{i}.arp"));
        // A valid header with a damaged body must not enter the renderer.
        let mut bytes=std::fs::read(&path).unwrap();let end=bytes.len()-1;
        bytes[end]^=128;std::fs::write(&path,&bytes).unwrap();
    }
    assert!(g.library.read(0).is_none());
    for i in 0..8{std::fs::remove_file(dir.join(format!("race_{i}.arp"))).unwrap();}
    std::fs::remove_dir(dir).unwrap();
}

#[test]
#[ignore="writes an isolated set of full-length race recordings for visual QA"]
fn library_fixture(){
    use crate::profile::Library;
    let mut bank=Library::open("shots/test-library".into());
    for (i,track) in [0,3,2,4,5,1,5,0].into_iter().enumerate(){
        let mut setup=Setup{track,mode:[Mode::Race,Mode::Cup,Mode::Trial,Mode::Duel][i%4],
            reverse:i%3==0,weather:(i*5+2)%6,laps:1,..Default::default()};
        setup.players[0].model=i%6;setup.players[0].paint=i+1;
        setup.players[1].model=4;
        let t=Track::new(track,setup.reverse);
        let mut f=Field::grid(&t,setup);let mut run=Replay::default();
        for _ in 0..34000{
            let now=f.time();
            let inputs=std::array::from_fn(|k|f.cars[k].driver(&t,&[],k,0.956-0.012*k as f32,setup.rain(),now));
            f.advance(&t,&setup,inputs);
            run.record(&f);
            if f.finished(0)&&now>f.clock[0].finish+3.2{break}
        }
        assert!(f.finished(0));
        assert!(bank.add(setup,0,&f,&run));
    }
    for i in 0..8{
        let (info,v)=bank.read(i).unwrap();
        println!("clip {i} {:?} len {} marks {}",info.setup.mode,v.len(),v.moments.len());
        // Short courses can finish in well under 50 s. Check the recorded
        // time span against the actual finish of this run.
        assert!(info.finish>0.&&v.start+v.len()>=info.finish);
        assert!((info.duration()-v.len()).abs()<0.001);
    }
}
#[test]
fn round_trip(){
    let mut g=Game::new(Profile::default(),false);
    g.act(Nav::Accept);g.act(Nav::Down);g.act(Nav::Accept);
    assert_eq!(g.screen,Screen::Garage);
    g.act(Nav::Right);g.act(Nav::Down);g.act(Nav::Left);g.act(Nav::Accept);
    assert_eq!(g.screen,Screen::Event);assert_eq!(g.selected,1);g.act(Nav::Up);g.act(Nav::Accept);
    assert_eq!(g.car().model,1);assert_eq!(g.car().paint,crate::car::PAINTS.len()-1);g.ready();
    let v=Input{gas:1.,..Input::default()};
    for _ in 0..462{g.tick(1./60.,v,Default::default(),Instant::now());}
    assert!(g.car().speed()>20.);
    let s=g.car().s;
    g.act(Nav::Back);
    for _ in 0..25{g.tick(1./60.,v,Default::default(),Instant::now());}
    assert_eq!(g.car().s,s);
    g.act(Nav::Accept);g.act(Nav::Photo);g.act(Nav::Accept);
    assert!(g.shot);g.act(Nav::Back);assert_eq!(g.screen,Screen::Run);
    g.act(Nav::Back);g.act(Nav::Down);g.act(Nav::Accept);g.ready();
    assert_eq!(g.car().speed(),0.);g.home();assert_eq!(g.screen,Screen::Home);
}
#[test]
fn timed_lap_and_ghost(){
    let mut g=Game::new(Profile::default(),false);g.mode=Mode::Trial;g.profile.setup.laps=2;
    g.go_grid(g.preview(),0);g.ready();
    for _ in 0..35000{
        let v=crate::probe::autopilot(&g);
        g.tick(DT,v,Default::default(),Instant::now());
        if g.field.clock[0].laps==1&&g.field.clock[0].sector==1{
            assert!(g.ghost.show(18.).is_some());
        }
        if g.screen==Screen::Results{break}
    }
    println!("Trial @ {}: {:0.3} s ghost, {} contacts",g.field.time(),g.ghost.length,g.car().hits);
    assert_eq!(g.screen,Screen::Results);assert_eq!(g.field.clock[0].laps,2);
    assert!((65.0..155.0).contains(&(g.track.len/g.ghost.length)));
    assert!((g.ghost.length-g.profile.best[0]).abs()<0.01);
    g.act(Nav::Right);g.act(Nav::Accept);assert_eq!(g.screen,Screen::Replay);
    assert!(g.replay.len()>=g.field.clock[0].finish);
    assert!((g.replay.start+g.replay.len()-g.field.time()).abs()<0.05);
    for _ in 0..35{
        g.act(Nav::Right);
        let v=g.view(1.78);
        assert!(v.cars[0].s.is_finite()&&v.p.eye.is_finite());
        g.act(Nav::Camera);
    }
}
#[test]
fn grand_tour(){
  for series in 0..crate::race::SERIES.len(){
    let mut g=Game::new(Profile::default(),false);g.profile.setup.laps=1;
    g.act(Nav::Down);g.act(Nav::Accept);
    g.act(Nav::Down);g.act(Nav::Down);
    for _ in 0..series{g.act(Nav::Right);}
    assert_eq!(series,g.profile.series);
    g.act(Nav::Up);g.act(Nav::Up);g.act(Nav::Accept);
    for (k,&(id,weather,reverse)) in g.rounds().iter().enumerate(){
        assert_eq!(k,g.stage);assert_eq!((id,weather,reverse),(g.track.id,g.event.weather,g.track.reverse));
        g.ready();
        for _ in 0..38000{
            let v=crate::probe::autopilot(&g);
            g.tick(DT,v,Default::default(),Instant::now());
            if g.screen==Screen::Results{break}
        }
        println!("Tour: {} {:0.2} s, {} contacts, P{}, {} pts",COURSES[id],g.field.time(),g.car().hits,g.field.rank(0)+1,g.points[0]);
        assert_eq!(g.screen,Screen::Results);
        assert_eq!(g.points.iter().sum::<i32>(),POINTS.iter().sum::<i32>()*(k+1)as i32);
        g.act(Nav::Accept);
    }
    assert!(g.profile.cup[1+4*series]>0&&g.profile.races==g.rounds().len() as u32);
    assert_eq!(g.screen,Screen::Home);
  }
}
#[test]
fn time_trial_slot_is_unique_and_stable(){
    let mut used=std::collections::HashSet::new();
    let mut g=Game::new(Profile::default(),false);
    for track in 0..COURSES.len(){for reverse in [false,true]{for weather in 0..WEATHERS.len(){
        let s=Setup{track,reverse,weather,..Default::default()};
        g.profile.setup=s;
        assert!(g.preview().valid());
        let key=Profile::key(&s);
        if track<3&&weather<4{assert_eq!(key,track*8+4*usize::from(reverse)+weather);}
        assert!(key<g.profile.ghost.len()&&used.insert(key));
    }}}
    assert_eq!(used.len(),g.profile.best.len());
}

#[test]
fn event_preview_is_not_a_race(){
    let mut g=Game::new(Profile::default(),false);
    g.act(Nav::Down);g.act(Nav::Accept);g.act(Nav::Next);
    assert_eq!(g.displayed_track(),(1,false));
    assert_eq!(g.preview().track,0);
    g.act(Nav::Toggle);
    g.act(Nav::Accept);
    assert!(!g.hidden&&!g.in_race);
    g.act(Nav::Next);
    assert_eq!(g.displayed_track(),(2,false));
    g.act(Nav::Accept);
    assert_eq!(g.displayed_track(),(0,false));
    g.ready();
    assert_eq!(g.event.track,0);
    assert_eq!(g.event.weather,1);
    g.home();g.select(0);g.act(Nav::Accept);g.act(Nav::Prev);
    assert_eq!(g.displayed_track(),(COURSES.len()-1,false));
    g.act(Nav::Back);
    assert_eq!(g.displayed_track(),(0,false));
}
#[test]
fn assist_telemetry(){
    for (k,name) in COURSES.iter().enumerate(){
        let track=Track::new(k,false);
        for (i,s) in SPECS.iter().enumerate(){
            let mut car=Car::new(i,0);car.set_pose(&track,0.,0.,0.);
            let mut elapsed=0.;let mut off=0;let mut brakes=0;
            let mut top:f32=0.;
            for _ in 0..120*360{
                car.tick(&track,Input{gas:1.,..Default::default()},Assist{steer:2,brake:true,manual:false},0.);
                off+=usize::from(car.lane.abs()>track.half-0.92);brakes+=usize::from(car.brake>0.12);
                top=top.max(car.speed());elapsed+=DT;
                if car.s>=track.len{break}
            }
            println!("No steering: {} {} {:0.2}s, {:0.0}m, {} contacts, off {:0.2}s, braking {:0.2}s, {:0.1} km/h",name,s.name,elapsed,car.s,car.hits,off as f32*DT,brakes as f32*DT,top*3.6);
            assert!(car.s.is_finite()&&car.s>track.len*0.5);
        }
    }
}
#[test]
fn manual_and_reverse(){
    let mut c=Car::new(2,0);let t=Track::new(0,false);
    c.set_pose(&t,12.,0.,0.);
    let assist=Assist{manual:true,..Default::default()};
    for _ in 0..185{c.tick(&t,Input{stop:1.,..Default::default()},assist,0.);}
    assert_eq!(c.gear,-1);assert!(c.s<12.);
    for i in 0..650{c.tick(&t,Input{gas:1.,up:i==460,..Default::default()},assist,0.);}
    assert!(c.s>15.&&c.gear==2);
}

#[test]
fn empty_boost_cutoff_and_render_time(){
    let t=Track::new(0,false);let mut c=Car::new(0,0);
    c.set_pose(&t,10.,0.,32.);c.energy=0.001;
    let input=Input{gas:1.,boost:true,..Default::default()};
    for _ in 0..170{c.tick(&t,input,Assist::default(),0.);}
    assert!(c.boost<0.001&&c.boost_empty&&c.energy<0.004);
    let x=c.s;
    let dx=c.speed()*DT;
    c.predict_pose(&t,DT*0.5);
    assert!((c.s-x-dx*0.5).abs()<0.002);
    let tap=Input{stop:1.,..Default::default()};
    for _ in 0..196{c.tick(&t,tap,Assist::default(),0.);}
    assert!(c.energy>0.059&&!c.boost_empty);
}

#[test]
fn assisted_inputs(){

    let report=std::env::var("ASTRA_INPUT_TRACK").ok();
    // Simulate short taps or a quantized stick, holding each decision for
    // 90-150 ms. Only sense the heading of the roadway in front of the car.
    for (k,name) in COURSES.iter().enumerate(){
        if report.as_ref().is_some_and(|id|id!=&k.to_string()){continue;}
        for wet in [0.,1.]{
            for digital in [true,false]{
                let mut hits=0u32;
                let mut seconds=0.;
                let mut outside=0.;
                let mut invalid=0;
                let mut rms=0.;
                let mut taps=0;
                let mut worst=0;
                for reverse in [true,false]{
                    let track=Track::new(k,reverse);
                    for model in 0..crate::car::CAR_COUNT{
                        let mut car=Car::new(model,0);
                        car.set_pose(&track,0.,0.,0.);
                        let mut turn=0.;
                        let mut next=0;
                        let mut dirty=false;
                        let mut last=0.;
                        for tick in 0..120*270{
                            if tick>=next{
                                let point=track.road(car.s+8.+0.71*car.speed(),car.lane);
                                let target=car.target_point(&track,8.+0.71*car.speed(),point,point.line*0.49)-car.pos(&track);
                                let error=crate::track::heading(car.yaw+car.omega*0.14).angle_to(target);
                                let effort=error*5.3;
                                turn=if digital{if effort.abs()>0.32{effort.signum()}else{0.}}
                                     else{(effort*12.).round().clamp(-12.,12.)/12.};
                                next=tick+11+(tick*7+model*3)%8;
                                if last!=turn{taps+=1}
                                last=turn;
                            }
                            let input=Input{gas:1.,turn,analog:!digital,..Default::default()};
                            let previous=car.hits;
                            car.tick(&track,input,Assist{steer:2,brake:true,manual:false},wet);
                            if report.is_some()&&car.hits>previous{
                                println!("CRASH {k} {model} rev{reverse} wet{wet} keys{digital} {:0.1}m lane {:0.1} spd {:0.1} turn {:0.5} impact {:0.3}",car.s,car.lane,car.speed(),track.turn(car.s,car.lane),car.impact);
                            }
                            if car.lane.abs()>track.half-0.83{outside+=DT}
                            if car.lane.abs()>track.half+1.21||car.impact>0.41{dirty=true}
                            seconds+=DT;rms+=DT*car.lane*car.lane;
                            if car.s>=track.len{break}
                        }
                        hits+=car.hits;
                        worst=worst.max(car.hits);
                        if dirty{invalid+=1}
                        assert!(car.s>=track.len,"{name} C{model} wet={wet} digital={digital} reverse={reverse} s={}",car.s);
                    }
                }
                assert!(invalid<=1&&worst<=2&&outside/seconds<0.03,"{name} {wet} {digital} worst {worst} invalid {invalid} outside {}",outside/seconds);

                println!("INPUT {name:10} wet{wet} {} {:5.2}s hits {hits:3} worst {worst:3} dirty {invalid}/{} rms {:3.2} off {:4.2}% taps/s {:3.2}",if digital{"keys"}else{"stick"},seconds/(2*crate::car::CAR_COUNT)as f32,2*crate::car::CAR_COUNT,(rms/seconds).sqrt(),100.*outside/seconds,taps as f32/seconds);
            }
        }
    }
}
#[test]
fn change_event_rules_then_trial(){
    use crate::race::Rule;
    let mut g=Game::new(Profile::default(),false);
    g.act(Nav::Accept);g.select(7);g.act(Nav::Right);
    assert_eq!(g.preview().rule,Rule::Rush);
    g.act(Nav::Right);g.select(0);g.act(Nav::Accept);
    assert_eq!(g.event.rule,Rule::Battle);assert_eq!(g.field.count,2);
    g.ready();g.home();g.select(2);g.act(Nav::Accept);
    assert_eq!(g.preview().rule,Rule::Circuit);assert!(g.preview().valid());
    g.home();g.select(1);g.act(Nav::Accept);
    assert_eq!(g.preview().rule,Rule::Circuit);assert!(g.preview().valid());
}

#[test]
fn rematch_swaps_sides_using_the_shared_score_only(){
    let s=Setup{mode:Mode::Duel,rule:crate::race::Rule::Breakline,..Default::default()};
    for me in 0..2{
        let mut g=Game::new(Profile::default(),false);
        g.profile.races=me as u32+2;
        for (i,score) in [[0,0],[1,0],[1,1],[1,2],[1,3],[2,3]].into_iter().enumerate(){
            g.duel.score=score;
            g.go_grid(s,me);
            assert_eq!(g.field.cars[0].lane>0.,i%2==1);
            assert_eq!(g.field.cars[0].lane,-g.field.cars[1].lane);
            assert_eq!(g.field.cars[0].s,g.field.cars[1].s);
        }
    }
}

#[test]
fn breakline_is_one_move_from_home_and_carries_into_a_host_room(){
    use crate::race::Rule;
    let mut g=Game::new(Profile::default(),false);
    g.act(Nav::Left);
    assert_eq!(g.profile.setup.rule,Rule::Breakline);
    g.act(Nav::Accept);
    assert_eq!(g.preview().count(),GRID);
    g.act(Nav::Accept);
    assert!(g.field.special.lines.is_some());
    g.ready();g.home();
    g.select(3);g.act(Nav::Accept);
    assert_eq!(g.mode,Mode::Duel);
    assert_eq!(g.preview().rule,Rule::Breakline);
    assert_eq!(g.preview().count(),2);
    for r in [Rule::Circuit,Rule::Rush,Rule::Battle,Rule::Breakline]{
        assert_eq!(r.next_duel(1).next_duel(-1),r);
        assert_ne!(r.next_duel(-1),Rule::Knockout);
    }
}

#[test]
fn starting_positions_follow_finished_races_and_cup_points(){
    let mut g=Game::new(Profile::default(),false);
    let setup=Setup::default();
    let normal=Field::grid(&g.track,setup);
    let mut neighbours=Vec::new();
    for n in 0..GRID-1{
        g.profile.races=n as u32;
        g.go_grid(setup,0);
        if n==0{assert_eq!(g.field.order,normal.order);}
        assert_eq!(g.last_rank,GRID-1);
        let started=g.field.order;
        neighbours.push(started[GRID-2]);
        g.go_grid(setup,0);
        assert_eq!(g.field.order,started);
    }
    neighbours.sort_unstable();
    assert_eq!(neighbours,[1,2,3,4,5,6,7]);
    let cup=Setup{mode:Mode::Cup,..setup};
    g.go_grid(cup,0);
    let mut finished=g.field;
    finished.order=[4,0,3,1,5,6,2,7];
    g.finish(finished);
    g.stage=1;
    g.go_grid(cup,0);
    assert_eq!(g.field.order,[7,2,6,5,1,3,0,4]);
    assert_eq!(g.last_rank,6);
    for (slot,&id) in g.field.order.iter().enumerate(){
        let car=g.field.cars[id];
        let reference=normal.cars[normal.order[slot]];
        assert_eq!((car.s,car.lane),(reference.s,reference.lane));
    }
    let mut round2=g.field;
    round2.order=[7,0,2,6,1,4,3,5];
    g.finish(round2);
    g.stage=2;
    g.go_grid(cup,0);
    assert_eq!(g.cup_order[0],0);
    assert_eq!(g.last_rank,7);
    for mode in [Mode::Trial,Mode::Duel,Mode::Mission(0),Mode::Mission(12)]{
        let s=Setup{mode,..setup};
        let reference=Field::grid(&g.track,s);
        let field=Field::event_grid(&g.track,s,3,Some(g.cup_order));
        assert_eq!(reference.order,field.order);
        for (a,b) in field.cars.iter().zip(reference.cars){
            assert_eq!((a.s,a.lane),(b.s,b.lane));
        }
    }
}

#[test]
fn battle_review_uses_pre_contact_fuel_and_respects_manual_playback(){
    use crate::car::action::Clash;
    let mut g=Game::new(Profile::default(),false);
    g.go_grid(Setup::default(),0);g.ready();
    for n in -30..=150{
        let f=&mut g.field;
        f.tick=n*4;
        f.cars[0].energy=if n<=57{0.14}else{0.36};
        if n==72{
            let act=&mut f.cars[0].act;
            act.taken=1;act.clash=Clash::Crushed;act.spin=66;act.flash=137;
            f.cars[2].act.stomps=1;
            f.cars[2].act.clash=Clash::Stomp;
        }
        g.replay.record(f);
    }
    g.field.clock[0].finish=4.3;
    g.finish(g.field);
    let event=g.exchange().unwrap();
    assert_eq!((event.result,event.fuel,event.airborne),(Clash::Crushed,0.14,false));
    assert_eq!(event.rival,2);
    assert!((event.at-3.4).abs()<0.0001);
    assert_eq!(g.replay.telemetry(0,event.at).unwrap().1,0.36);
    g.select(1);
    let before=(g.profile.races,g.profile.km,g.field.tick,g.field.order,g.selected);
    let advance=|g:&mut Game|{
        for _ in 0..374{g.tick(1./60.,Input::default(),CameraInput::default(),Instant::now());}
    };
    g.act(Nav::Moment(true));
    assert_eq!((g.screen,g.replay_cam,g.rate),(Screen::Replay,1,1));
    advance(&mut g);
    assert_eq!(g.screen,Screen::Results);
    assert_eq!((g.profile.races,g.profile.km,g.field.tick,g.field.order,g.selected),before);
    g.act(Nav::Moment(true));
    g.act(Nav::Camera);
    advance(&mut g);
    assert_eq!(g.screen,Screen::Replay);assert!(g.review.is_none());
    g.act(Nav::Back);assert_eq!(g.screen,Screen::Results);
    g.act(Nav::Accept);assert_eq!((g.screen,g.rate,g.playhead),(Screen::Replay,2,0.));
}

#[test]
fn records_cover_every_route_and_cup(){
    let mut g=Game::new(Profile::default(),false);
    g.change(Screen::Stats,0);
    assert_eq!(g.profile.cup.len(),crate::race::SERIES.len()*LEVELS.len());
    let mut coverage=[0;crate::track::TRACK_COUNT];
    for &(_,rounds) in &crate::race::SERIES{
        for &(id,weather,reverse) in rounds{
            assert!(weather<crate::race::SKIES);
            coverage[id]|=if reverse{2}else{1};
        }
    }
    assert!(coverage.iter().all(|&mask|mask==3));
    for page in 0..Profile::PAGES{
        assert_eq!(g.record_page,page);
        g.act(Nav::Next);
    }
    assert_eq!(g.record_page,0);
    g.act(Nav::Left);assert_eq!(g.record_page,Profile::PAGES-1);
}


