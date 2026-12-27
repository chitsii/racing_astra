//! Five-key play tests. This driver takes a decision only 7–10
//! times/s. No analog steering, AI guidance, hidden buttons or paths.
use super::*;
use crate::race::{Field,Setup,Mode};
use crate::track::TRACK_COUNT;

use super::pacer::Pacer as Keys;

fn play(t:&Track,level:usize,laps:usize,mode:u8,duel:bool,salt:i32,races:u32)->[f32;17]{
    let s=Setup{track:t.id,difficulty:level,laps,weather:if t.reverse{2}else{0},reverse:t.reverse,
        mode:if duel{Mode::Duel}else{Mode::Race},..Default::default()};
    let mut f=Field::event_grid(t,s,races,None);
    let mut a=Keys::default();let mut b=Keys::default();
    let mut close=0.;let mut combat=0.;let mut brake=0.;let mut boost=0.;
    let mut dead=0.;let mut off=0.;let mut high=0f32;
    let mut mark=Car::new(0,0);
    let mut done=false;
    let mut gap=0.;
    for _ in 0..120*300*laps{
        let mut input=a.at(t,&f,&s,0,if mode>=5{1}else{mode},salt);
        if mode>=5&&f.tick>0{
            // Same pad-seeking steering as the braking test. Flat out
            // even in corners, tapping throttle every three seconds.
            let c=f.cars[0];
            let pulse=f.tick+salt*37;
            input.gas=(pulse%360>11)as u8 as f32;input.stop=0.;
            input.slide=mode==6&&c.can_jump()&&pulse%185<9;
        }
        let other=if duel{b.at(t,&f,&s,1,3,(salt+3)%10)}else{Input::default()};
        f.advance(t,&s,[input,other]);
        if f.tick<=0{continue}
        if !done{
            mark=f.cars[0];
            let p=f.order[if f.order[0]==0{1}else{0}];
            let g=(mark.s-f.cars[p].s).abs();
            gap+=g*DT;
            if g<60.{close+=DT;}
            if f.cars[1..f.count].iter().any(|p|(mark.s-p.s).abs()<20.){combat+=DT;}
            brake+=mark.brake*DT;boost+=mark.boost*DT;
            if mark.energy<COST{dead+=DT;}
            if mark.lane.abs()>t.half+0.66{off+=DT;}
            
            high=high.max(mark.speed()*3.6);
            done=f.finished(0);
        }
        if done&&f.order.iter().take(2).all(|&i|f.finished(i)){break;}
    }
    let rank=f.rank(0)+1;
    let fastest=f.clock[f.order[if rank==1{1}else{0}]].finish;
    let lap=f.clock[0].finish;
    assert!(lap>0.&&fastest>0.);
    [lap,rank as f32,lap-fastest,close/lap*100.,combat/lap*100.,brake,boost,dead/lap*100.,off,high,
        mark.act.hops as f32,mark.act.stomps as f32,mark.act.uppers as f32,mark.act.taken as f32,mark.drift.exits as f32,
        mark.arc.pads as f32,gap/lap].map(|v|(v*10.).round()/10.)
}

#[test]
#[ignore="drive all tracks with only WASD and Space"]
fn keys_only(){
    let opt=std::env::var("ASTRA_LAB").unwrap_or_default();
    let duel=opt.contains("duel");
    let rev=opt.contains("rev");
    let level=opt.split_whitespace().find_map(|x|x.parse::<usize>().ok()).unwrap_or(1);
    let many=opt.contains("more");
    let rotate=opt.contains("rotate");
    let laps=if opt.contains("long"){2}else{1};
    std::thread::scope(|pool|{
        let jobs:Vec<_>=(0..TRACK_COUNT).map(|id|pool.spawn(move||{
            let t=Track::new(id,rev);
            let mut lines=vec![];
            for mode in 0..7{
                for salt in 0..if rotate{7}else if many{5}else{1}{
                    let races=if rotate{salt as u32}else{0};
                    let row=play(&t,level,laps,mode,duel,salt,races);
                    lines.push((id,mode,salt,row));
                }
            }
            lines
        })).collect();
        for j in jobs{for (id,mode,salt,row) in j.join().unwrap(){println!("KEYS {id} {mode} {salt} {row:?}");}}
    });
}

#[test]
#[ignore="audit timed laps with 5 digital controls, including wet reverse layouts"]
fn practice_laps(){
    use crate::game::attack::{Attack,goals,medal};
    for track in 0..TRACK_COUNT{
        for reverse in [false,true]{
            let t=Track::new(track,reverse);
            for weather in [0,3,2]{
                let s=Setup{track,reverse,weather,mode:Mode::Trial,laps:1,..Default::default()};
                let gate=goals(track,reverse,weather);
                let a=Attack::new(&t,&s,0.);
                let mut results=[0.;8];
                for (k,out) in results.iter_mut().enumerate(){
                    let mode=[0,1,1,1,4,4,4,4][k];
                    let mut f=Field::grid(&t,s);
                    f.tick=0;f.cars[0]=*a.formation.last().unwrap();
                    let mut drive=Keys::default();
                    let audit=std::env::var_os("ASTRA_SLIDE_AUDIT").is_some()&&mode==4;
                    let mut errors=0;
                    let mut contacts=0;
                    let mut away=false;
                    let mut last= -999;
                    for _ in 0..300*120{
                        let v=drive.at(&t,&f,&s,0,mode,k as i32+3);
                        f.advance(&t,&s,[v,Input::default()]);
                        if audit{
                            let c=&f.cars[0];
                            let road=t.road(c.s,c.lane);
                            let off=c.lane.abs()>t.half+1.21;
                            if off&&!away||contacts<c.hits&&f.tick-last>40{
                                errors+=1;last=f.tick;
                                let unit=if c.lane.signum()==0.{1.}else{c.lane.signum()};
                                let what=if c.act.hop{0}else if c.act.drifting(){1}else if c.drift.release>0.0{2}else if c.flying(){4}else{3};
                                let speed=c.speed();
                                println!("DC {track} {} {weather} {k} {what} {:.2} {:.1} {:.2} {:.2} {} {:.2} {:.1} {:.1} {:.0} {:.2} {:.2} {:.1}",
                                    reverse as u8,f.time(),c.s,c.arc.airborne,c.drift.charge,c.act.slide_age,c.drift.release,c.lane,
                                    speed,unit*t.turn(c.s,c.lane)*speed*speed,speed/c.safe(&t,s.rain()),unit*v.turn,c.vel.dot(road.dir().perp())*unit);
                            }
                            contacts=c.hits;away=off;
                        }
                        if f.finished(0){break}
                    }
                    assert!(f.finished(0));
                    if audit{
                        let c=f.cars[0];println!("DS {track} {} {weather} {k} {} {} {} {errors}",reverse as u8,c.act.hops,c.drift.exits,c.hits);
                    }
                    let tt=f.clock[0];
                    *out=if tt.last_clean{tt.last_lap}else{-tt.last_lap};
                }
                let medals=results.map(|x|medal(gate,x));
                println!("KEYLAP {track} {} {weather} {:0.2} {medals:?} {results:.2?}",reverse as i32,gate[3]);
            }
        }
    }
}

/// Use two drivers who both have to steer. Count only changes of the lead
/// that stick for at least a full car length and actual attack opportunities
/// late in the race. These are repeatable strategy probes, not human results.
fn contest(t:&Track,kind:usize,salt:usize)->[i32;18]{
    let modes=[[3,3],[4,4],[4,3],[3,2],[4,4],[4,4],[4,1],[4,4]][kind];
    let mut s=Setup{track:t.id,laps:2,weather:if t.reverse{2}else{0},reverse:t.reverse,mode:Mode::Duel,..Default::default()};
    if kind==4{
        s.players[0].model=salt%6;
        s.players[1].model=(salt+1+t.id%5)%6;
    }
    let wait=match kind{5=>102,7=>202,_=>0};
    let mut f=Field::grid(t,s);
    let mut drivers=[Keys::default(),Keys::default()];
    let mut count=0;let mut close=0;let mut nose=0;let mut late=0;let mut alive=0;
    let mut changes=0;let mut lead=0;let mut first=-1;let mut rescued=0;let mut last=0;
    let mut after=0;let mut follow=0;
    let mut gap=0.;
    for _ in 0..120*400{
        let cmd=std::array::from_fn(|i|{
            let key=drivers[i].at(t,&f,&s,i,modes[i],((salt+3*i)%10)as i32);
            if i==1&&f.tick<wait&&wait>0{Input::default()}else{key}
        });
        f.advance(t,&s,cmd);
        if f.tick<=0{continue}
        let car=&f.cars[..2];
        for (i,c) in car.iter().enumerate(){
            if f.tick%10==0||c.act.flash==137{
                assert!(c.arc.valid()&&c.act.valid()&&c.drift.valid(),"{kind} {} {salt} {i} {} {:?} {:?}",t.id,f.tick,c.act,c.arc);
                assert!(!c.act.thrust&&!c.act.hop||c.flying());
            }
        }
        if f.finished(0)||f.finished(1){break}
        let delta=car[0].s-car[1].s;
        let sep=delta.abs();
        let h=car[0].s.max(car[1].s);
        if lead>=0&&delta< -5.||lead<=0&&delta>5.{
            if lead!=0{changes+=1;}
            lead=if delta<0.{-1}else{1};
        }
        if first<0{
            if car[0].act.taken>0{first=0;after=f.tick;}
            if car[1].act.taken>0{first=1;after=f.tick;}
        }
        if first>=0&&f.tick-after>180&&(delta>5.&&first==0||delta< -5.&&first==1){rescued=1;}
        if f.tick>120*4{
            gap+=sep;
            count+=1;
            if sep<60.{close+=1;}
            if sep<20.{nose+=1;}
            if sep<20.&&h>t.len*1.50{last=1;}
            if h>t.len*1.41{late+=1;if sep<52.{alive+=1;}}
            if car[0].draft>0.05||car[1].draft>0.05{follow+=1;}
        }
    }
    assert!(f.finished(0)||f.finished(1));
    let ix=f.order[0];
    let [a,b]=[f.cars[0].act,f.cars[1].act];
    [ix as i32,count,close,nose,changes,a.stomps as i32,b.stomps as i32,a.uppers as i32,b.uppers as i32,
        first,rescued,late,alive,last,(gap/count as f32)as i32,(f.cars[0].s-f.cars[1].s)as i32,follow,f.tick]
}

#[test]
#[ignore="two independently timed players, no privileged inputs"]
fn duel_profiles(){
    let opt=std::env::var("ASTRA_LAB").unwrap_or_default();
    std::thread::scope(|pool|{
        let jobs:Vec<_>=(0..TRACK_COUNT).map(|id|{
            let quick=opt.contains("quick");
            let extended=opt.contains("deep");
            pool.spawn(move||{
                let mut lines=vec![];
                for rev in [false,true]{
                    if rev&&!extended{break}
                    let t=Track::new(id,rev);
                    for k in 0..8{
                        if quick&&[3,4,6].contains(&k){continue;}
                        for salt in 0..if quick{3}else{6}{
                            let a=contest(&t,k,salt);
                            lines.push((id,rev,k,salt,a));
                        }
                    }
                }
                lines
            })
        }).collect();
        for j in jobs{for (id,rev,k,salt,a) in j.join().unwrap(){println!("DUEL {id} {} {k} {salt} {a:?}",rev as i32);}}
    });
}


