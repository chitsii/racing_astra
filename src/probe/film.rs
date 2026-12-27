//! Reproducible on-track tests. Drive through Game::tick with the five
//! ordinary buttons, including the input queue, replay and race UI. No
//! transport or recorded pose is installed in the field.
use super::*;
use crate::car::{DT,action::pacer::Pacer};

fn grid(id:usize,salt:usize)->Game{
    let mut p=Profile::default();
    let mut s=Setup{track:id,laps:1,weather:[0,3,1,0,2,4,0,3,4,0,1,4,1,3,4][id],
        difficulty:if salt==2{2}else{1},..Default::default()};
    if std::env::var_os("ASTRA_FILM_LINES").is_some(){s.rule=crate::race::Rule::Breakline;}
    s.players[0].model=if salt==0{0}else{[0,1,4,2,1,5,0,3,5,4,3,2,0,4,5][id]};
    s.players[0].paint=[0,2,4,0,6,5,0,5,2,8,4,8,1,0,4][id];
    s.players[0].livery=[0,5,6,1,3,6,0,1,0,4,2,6,1,7,0][id];
    p.first_run=false;p.setup=s;p.guide=true;
    let mut g=Game::new(p,false);
    g.go_grid(s,0);g.ready();
    g
}
fn step(g:&mut Game,driver:&mut Pacer,salt:i32){
    let style=if g.event.rule==crate::race::Rule::Breakline{7}else{4};
    let v=driver.at(&g.track,&g.field,&g.event,0,style,salt);
    assert!(!v.analog&&!v.boost&&!v.ai&&!v.reset&&v.gas.fract()==0.&&v.stop.fract()==0.&&v.turn.fract()==0.);
    g.tick(DT,v,Default::default(),Instant::now());
}
#[test]
#[ignore="audit events over a full race using the playable five keys"]
fn timecodes(){
    for id in 0..crate::track::TRACK_COUNT{
        for salt in 0..3{
            let mut g=grid(id,salt);
            let mut driver=Pacer::default();
            let mut near=[0;4];
            let mut in_range=[0;4];let mut section=[0;4];
            let mut stamps=String::new();
            let mut gate=0;
            for _ in 0..120*160{
                let c=*g.car();
                let x=g.field.rank(0)+1;
                step(&mut g,&mut driver,salt as i32);
                g.cues.clear();
                if g.field.tick<=0{continue}
                let n=g.car();
                let l=(n.s/g.track.len*4.).clamp(0.,3.)as usize;
                section[l]+=1;
                let gap=g.field.cars[1..g.field.count].iter().filter(|r|r.invuln==0.).map(|r|(n.s-r.s).abs()).fold(1e4f32,f32::min);
                if gap<=50.{near[l]+=1;}
                if gap<=20.{in_range[l]+=1;}
                let add=|s:&mut String,name:&str|{
                    s.push_str(&format!(" {name}@{:.2}",g.field.time()));
                };
                if let Some(lines)=g.field.special.lines{
                    let r=lines.racers[0];
                    if r.next!=gate{
                        gate=r.next;
                        add(&mut stamps,&format!("{:?}({:.0}m,P{})",r.outcome,gap,g.field.rank(0)+1));
                    }
                }
                if n.act.flash==137{add(&mut stamps,&format!("{:?}",n.act.clash));}
                if c.drift.exits<n.drift.exits{add(&mut stamps,&format!("D{}",n.drift.awarded));}
                if c.arc.rings<n.arc.rings{add(&mut stamps,"R");}
                if n.arc.trick!=0&&c.arc.trick==0{add(&mut stamps,"FLIP");}
                if n.act.wall_grace==48{add(&mut stamps,"WALL");}
                if n.arc.slingshot>c.arc.slingshot{add(&mut stamps,"SLING");}
                if g.field.tick>100&&g.field.rank(0)+1<x{add(&mut stamps,&format!("P{}",g.field.rank(0)+1));}
                if c.act.hop==false&&n.act.hop{add(&mut stamps,"J");}
                if g.field.finished(0){break}
            }
            let percent=|v:[i32;4]|->Vec<i32>{(0..4).map(|i|v[i]*100/section[i].max(1)).collect()};
            println!("CUT {id} {salt} {} {:.2} {:?} {:?} /{}",g.field.rank(0)+1,g.field.time(),percent(near),percent(in_range),stamps);
            assert!(g.field.finished(0));
        }
    }
}

/// The optional capture test writes only in shots/. Each cut starts on
/// the actual grid and drives to its in-point. No time scaling or set_pose.
/// ASTRA_CUTS is a list of track:salt:camera:start_frame:duration_frames
/// entries separated by commas. Frames are at 60 Hz relative to green.
/// Set ASTRA_FILM_LINES=1 to race in Breakline. Track -1 records the
/// actual school. Salt picks one of five inputs, first is the idle lead-in.
#[test]
#[ignore="on-device gameplay capture, requires FFmpeg on PATH"]
fn capture_gameplay(){
    use std::{process::{Command,Stdio},io::Write};
    let var=|key:&str,default:&str|std::env::var(key).unwrap_or_else(|_|default.to_string());
    let cuts=var("ASTRA_CUTS","0:0:0:-42:654");
    let song:usize=var("ASTRA_MIX","12").parse().unwrap();
    let hd=var("ASTRA_RES","full")=="full";
    let (w,h)=if hd{(1920,1080)}else{(960,540)};
    let title=var("ASTRA_TAKE","game");
    assert!(title.chars().all(|c|c.is_ascii_alphanumeric()||c=='_'));
    let base=format!("shots/{title}");
    std::fs::create_dir_all("shots").unwrap();
    let (mut gpu,_)=Gpu::new(&wgpu::Instance::default(),None).unwrap();
    let mut mixer=crate::audio::Mixer::new(48000,false).unwrap();
    let mut samples=Vec::new();
    let mut frame_count=0;
    let mut cmd=Command::new("ffmpeg");
    cmd.args(["-v","error","-y","-f","rawvideo","-pix_fmt","rgb24","-s",&format!("{w}x{h}"),"-r","60","-i","pipe:0",
        "-an","-vf","scale=out_color_matrix=bt709:flags=accurate_rnd+full_chroma_int,format=yuv420p",
        "-colorspace","bt709","-color_primaries","bt709","-color_trc","bt709"]);
    if var("ASTRA_CODEC","x264")=="nvenc"{
        cmd.args(["-c:v","h264_nvenc","-preset","p6","-rc","vbr","-cq","16","-b:v","0","-spatial_aq","1"]);
    }else{
        cmd.args(["-c:v","libx264","-threads","10","-preset","fast","-crf","16"]);
    }
    let mut pipe=cmd.arg(format!("{base}.mp4")).stdin(Stdio::piped()).spawn().unwrap();
    let mut stream=pipe.stdin.take().unwrap();
    let mut last=usize::MAX;
    let now=Instant::now();
    if cuts=="retry"{
        frame_count=capture_drill(&mut gpu,&mut mixer,&mut stream,&mut samples,(w,h));
    }
    for text in cuts.split(',').filter(|s|*s!="retry"){
        let [track,salt,view,first,duration]:[i32;5]=text.split(':').map(|s|s.parse().unwrap()).collect::<Vec<_>>().try_into().unwrap();
        let lesson=track== -1;
        let mut g=if lesson{
            let mut g=Game::new(Profile::default(),false);
            g.practice(if salt<3{5}else{4});
            g.ready();
            g
        }else{grid(track as usize,salt as usize)};
        g.profile.camera=view as usize;
        g.profile.engine=7;g.profile.rivals=7;g.profile.music=8;
        g.radio=Some(song);
        if last!=g.track.id{
            gpu.install(World::generate(&g.track).unwrap()).unwrap();
            last=g.track.id;
        }
        gpu.fx=Some(crate::gpu::Effects::new(&gpu).unwrap());
        let mut driver=Pacer::default();
        let frame=gpu.frame(w,h,1);
        if lesson{
            capture_lesson(&mut g,&mut gpu,&frame,&mut stream,&mut mixer,&mut samples,salt,first,duration);
            frame_count+=duration as usize;
            println!("CUT {text} at {:.2} elapsed",now.elapsed().as_secs_f32());
            continue
        }
        let mut scene_frames=0;
        while g.field.tick<(first+duration)*2-2{
            if g.screen!=Screen::Run{break}
            g.cues.clear();
            step(&mut g,&mut driver,salt);
            step(&mut g,&mut driver,salt);
            let at=g.field.tick/2-first;
            if at< -68{continue}
            if at< -7{
                gpu.fx.as_mut().unwrap().prepare(&gpu.queue,&g,&g.view(w as f32/h as f32));
                continue
            }
            gpu.game_frame(&mut g,&frame,1./60.,true);
            if at<0{gpu.save_nothing(&frame);continue;}
            let rgb=gpu.pixels(&frame).unwrap();
            stream.write_all(&rgb).unwrap();
            mixer.fill(&g,800,&mut samples);
            if at%60==0{
                let c=g.car();
                println!("TAKE {frame_count} id {track} salt {salt} camera {view} @ {:.2}s P{} {:3.0}km/h {:?} {:3.0}% fuel",
                    g.field.time(),g.field.rank(0)+1,c.speed()*3.6,c.act.clash,c.energy*100.);
            }
            scene_frames+=1;frame_count+=1;
        }
        assert_eq!(scene_frames,duration,"end of scene {text}");
        println!("CUT {text} at {:.2} elapsed",now.elapsed().as_secs_f32());
    }
    drop(stream);assert!(pipe.wait().unwrap().success());
    assert_eq!(samples.len(),frame_count*1600);
    std::fs::write(format!("{base}.pcm"),bytemuck::cast_slice(&samples)).unwrap();
    println!("WROTE {frame_count} frames / {} samples in {:.2}s",samples.len(),now.elapsed().as_secs_f32());
}

fn capture_lesson(g:&mut Game,gpu:&mut Gpu,frame:&crate::gpu::Frame,stream:&mut impl std::io::Write,
    mixer:&mut crate::audio::Mixer,samples:&mut Vec<i16>,which:i32,delay:i32,duration:i32){
    use crate::car::Input;
    use crate::game::school::Step;
    let trial=which as usize;
    let label=["アクセルのみ","左へ移って給油","跳び越えて加速","一瞬ブレーキ","右にかわす"][trial];
    for k in 0..duration{
        let before=g.school.unwrap();
        let gas=k>=delay;
        let mut cmd=Input{gas:gas as u8 as f32,..Default::default()};
        let i=before.ticks;
        let key=match trial{
            1=>{cmd.turn=if (16..68).contains(&i){-1.}else{0.};("A",cmd.turn<0.)}
            2=>{cmd.slide=(92..112).contains(&i);("SPACE",cmd.slide)}
            3=>{cmd.stop=if (39..72).contains(&i){1.}else{0.};("S",cmd.stop>0.)}
            4=>{cmd.turn=if (39..83).contains(&i){1.}else{0.};("D",cmd.turn>0.)}
            _=>("SPACE",false),
        };
        g.cues.clear();
        for _ in 0..2{g.tick(DT,cmd,Default::default(),Instant::now());}
        if g.school.map(|s|s.stage)!=Some(before.stage){
            println!("School {which}, frame {k}, tick {i} -> {:?} lane {:.1} v {:.1}",
                g.school.map(|s|s.stage),g.car().lane,g.car().speed()*3.6);
        }
        gpu.game_frame(g,frame,1./60.,true);
        if gas{
            let hud=gpu.hud.as_mut().unwrap();
            hud.drive_caption(trial,label,gas,key,true);
            hud.upload(&gpu.queue);
        }
        stream.write_all(&gpu.pixels(frame).unwrap()).unwrap();
        mixer.fill(g,800,samples);
    }
    assert_eq!(g.school.unwrap().stage,if trial==0{Step::Miss}else{Step::Won});
    if trial<3{
        use crate::race::breakline::Outcome::*;
        assert_eq!(g.field.special.lines.unwrap().racers[0].outcome,[Smash,Charge,Vault][trial]);
    }else{assert_eq!(g.car().act.evade.count,1);}
}

/// A synchronous controller demonstration. A single real race and a single
/// replay supply all three runs. Only the simulated keypresses are different.
fn capture_drill(gpu:&mut Gpu,mixer:&mut crate::audio::Mixer,stream:&mut impl std::io::Write,samples:&mut Vec<i16>,(w,h):(u32,u32))->usize{
    use crate::car::{Input,action::Clash};
    use crate::game::{Nav,retry::Stage};
    let mut g=Game::new(Profile::default(),false);
    g.go_grid(g.preview(),0);g.ready();
    for _ in 0..96000{
        let now=g.field.time();
        let cmd=g.field.cars[0].pilot(&g.track,&[],0,(0.978,g.event.rain(),now),None);
        g.cues.clear();
        g.tick(DT,cmd,Default::default(),Instant::now());
        if g.screen==Screen::Results{break}
    }
    assert_eq!(g.exchange().unwrap().result,Clash::Crushed);
    let official=(g.field.tick,g.field.order,g.profile.races,g.profile.km);
    g.profile.engine=7;g.profile.rivals=6;g.profile.music=7;g.radio=Some(0);
    gpu.install(World::generate(&g.track).unwrap()).unwrap();
    let frame=gpu.frame(w,h,1);
    const REPLAY:usize=126;
    const FORK:usize=REPLAY+280;
    const START:usize=FORK+61;
    const ROUND:usize=255;
    const END:usize=START+3*ROUND+18;
    for k in 0..END{
        g.cues.clear();
        if k==REPLAY{g.act(Nav::Moment(true));}
        if k==FORK{assert!(g.begin_retry());}
        let trial=(k.saturating_sub(START)/ROUND).min(2);
        let age=k.saturating_sub(START+trial*ROUND);
        let tap=[999,27,83][trial];
        let v=Input{gas:(k>=START&&age<188)as u8 as f32,slide:(tap..tap+14).contains(&age),..Default::default()};
        for _ in 0..2{g.tick(DT,v,Default::default(),Instant::now());}
        gpu.game_frame(&mut g,&frame,1./60.,true);
        if k>=START{
            let hud=gpu.hud.as_mut().unwrap();
            let label=["アクセルのみ","早めにジャンプ","影に重ねて迎撃"][trial];
            hud.drive_caption(trial,label,v.gas>0.,("SPACE",v.slide),false);
            hud.upload(&gpu.queue);
            if age==203{
                let a=g.attempt().unwrap();
                println!("DRIVE {} {:?} delta {:+0.1} m gap {:+0.1} m",trial+1,a.outcome,a.difference,a.gap);
                assert_eq!(a.stage,Stage::Done);
                assert_eq!(a.outcome,[Clash::Crushed,Clash::None,Clash::Upper][trial]);
            }
        }
        stream.write_all(&gpu.pixels(&frame).unwrap()).unwrap();
        mixer.fill(&g,800,samples);
    }
    g.act(Nav::Back);
    assert_eq!(g.screen,Screen::Results);
    assert_eq!((g.field.tick,g.field.order,g.profile.races,g.profile.km),official);
    END
}

