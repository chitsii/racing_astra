//! Simulate both endpoints and a no-delay reference. Withhold the
//! defending jump long enough for the predicting client to get it wrong.
use super::*;
use crate::{car::Car,race::{Mode,COUNTDOWN},profile::{Replay,Highlight}};

fn same(a:&Car,b:&Car){
    assert_eq!(a.s,b.s);assert_eq!(a.lane,b.lane);assert_eq!(a.vel,b.vel);
    assert_eq!(a.act,b.act);assert_eq!(a.energy,b.energy);
    assert_eq!(a.arc.height,b.arc.height);assert_eq!(a.arc.vz,b.arc.vz);
    assert_eq!(a.drift.exits,b.drift.exits);assert_eq!(a.drift.charge,b.drift.charge);
}
#[test]
fn last_instant_counter_survives_a_missing_jump_datagram(){
    for choice in 0..=1{losing_an_input_packet(choice);}
}

#[test]
fn both_kinds_of_dodge_survive_missing_input_and_replay(){
    for choice in 2..=3{losing_an_input_packet(choice);}
}

fn losing_an_input_packet(choice:u8){
    let t=Track::new(0,false);
    let defending=choice==1;
    let evade=choice>=2;
    {
        for difficulty in [0,1,2,3]{
            let s=Setup{mode:Mode::Duel,difficulty,..Default::default()};
            let mut f=Field::grid(&t,s);f.tick=480;
            f.cars[0].set_pose(&t,12.,0.,62.);
            f.cars[1].set_pose(&t,21.,0.,62.);
            let mut end=[f;2];let mut all=vec![f];
            let mut delayed:Vec<(usize,usize,Vec<u8>)>=vec![];
            let mut sync=[Sync::new(0),Sync::new(1)];
            let mut replay=[Replay::default(),Replay::default()];
            let mut sample=[0;2];let mut speculated=false;
            let mut sent=0;let mut dropped=0;
            for tick in 0..480{
                let pressed=|n:usize|Input{
                    gas:if tick==194||tick==195{0.}else{1.},
                    slide:if n==0{tick==1||tick==262}else{defending&&tick==92},
                    turn:if n==1&&choice==2&&(42..87).contains(&tick){1.}
                        else if (310..327).contains(&tick)||(348..430).contains(&tick){-1.}else{0.},
                    stop:if n==1&&choice==3&&(42..68).contains(&tick)||(225..236).contains(&tick){1.}else{0.},
                    ..Default::default()};
                let v=[pressed(0),pressed(1)];
                f.advance(&t,&s,v);
                all.push(f);
                delayed.retain(|(arrives,id,msg)|{
                    if *arrives>tick{return true}
                    assert!(sync[*id].receive(msg));
                    false
                });
                for i in 0..2{
                    let p=&mut sync[i];
                    assert!(p.advance(&mut end[i],&t,&s,v[i]));
                    let id=p.confirmed.min(p.head)as usize;
                    let known=p.known(&end[i]);
                    for j in 0..2{same(&known.cars[j],&all[id].cars[j]);}
                    p.record_into(&end[i],&mut sample[i],&mut replay[i]);
                    speculated|=i==0&&defending&&end[i].cars[0].act.stomps>0;
                    if v[i].slide{assert!(p.packet_due());}
                    if !p.packet_due(){continue}
                    let data=p.packet();sent+=1;
                    // Reorder, duplicate, lose 1 in 5, and suppress an extra
                    // burst around the decisive instant on one direction.
                    let burst=match difficulty{0=>0,1=>9,2=>27,_=>52};
                    let cut=if evade{42}else{91};
                    if i==1&&(cut..cut+burst).contains(&tick)||difficulty>0&&sent%5==0{
                        dropped+=1;continue
                    }
                    let jitter=if difficulty==0{0}else{(tick*17+i*19)%16};
                    let first=tick+1+difficulty*3+jitter;
                    if sent%7==0{delayed.push((first+11,1-i,data.clone()));}
                    delayed.push((first,1-i,data));
                }
            }
            if difficulty==3&&defending{assert!(speculated);}
            let winner=usize::from(defending||evade);
            let prize=if evade{Highlight::Evade}else if defending{Highlight::Upper}else{Highlight::Stomp};
            if evade{
                assert_eq!(f.cars[1].act.evade.count,1);
                assert_eq!(f.cars[1].act.taken,0);
            }else{
                assert_eq!(f.cars[winner].act.uppers+f.cars[winner].act.stomps,1);
                assert_eq!(f.cars[1-winner].act.taken,1);
            }
            for i in 0..2{
                let msg=sync[1-i].packet();
                let p=&mut sync[i];
                assert!(p.receive(&msg));p.reconcile(&mut end[i],&t,&s);
                assert_eq!(p.head,p.confirmed);
                for j in 0..2{same(&f.cars[j],&end[i].cars[j]);}
                p.record_into(&end[i],&mut sample[i],&mut replay[i]);
                replay[i].index(winner,2,0.);
                assert_eq!(replay[i].moments[0].1,prize);
                for n in 0..=120{
                    let mut visible=end[i];replay[i].show(n as f32/30.,&mut visible);
                    for j in 0..2{
                        let (a,b)=(visible.cars[j].act.evade,all[n*4].cars[j].act.evade);
                        assert_eq!((a.burst,a.count),(b.burst,b.count));
                        assert_eq!(visible.cars[j].act.spin,all[n*4].cars[j].act.spin);
                        assert_eq!(visible.cars[j].act.hop,all[n*4].cars[j].act.hop);
                        assert_eq!(visible.cars[j].act.clash,all[n*4].cars[j].act.clash);
                    }
                }
            }
            println!("duel {difficulty} {prize:?} lost {dropped}/{sent}, {} and {} B/s, max rollback {:?} ticks",
                sync[0].sent/4,sync[1].sent/4,sync.each_ref().map(|a|a.max_rewind));
        }
    }
}

#[test]
fn highest_legal_repeated_input_never_overwrites_unconfirmed_history(){
    let s=Setup{mode:Mode::Duel,..Default::default()};let t=Track::new(0,false);
    let mut f=Field::grid(&t,s);let mut p=Sync::new(0);
    while !p.waiting(){assert!(p.advance(&mut f,&t,&s,Input::default()));}
    assert_eq!(f.tick,MAX_LEAD as i32-COUNTDOWN);
    let n=p.head;let msg=p.packet();
    for i in 0..msg.len(){
        assert!(!p.receive(&msg[..i]));
        assert_eq!(p.confirmed,0);
    }
    assert!(p.receive(&msg));assert!(p.receive(&msg));assert_eq!(p.confirmed,n);
    assert!(p.advance(&mut f,&t,&s,Input::default()));
}
