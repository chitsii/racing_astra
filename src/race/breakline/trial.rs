//! Compare the same cars, starting positions and weather with different
//! player inputs. The simulated player has the keyboard's control set.
use super::*;
use crate::car::action::pacer::Pacer;
fn lap(t:&Track,variant:usize,k:usize,duel:bool,swap:bool)->[i32;20]{
    let s=Setup{track:t.id,reverse:t.reverse,weather:if t.reverse{2}else{0},
        mode:if duel{Mode::Duel}else{Mode::Race},rule:Rule::Breakline,laps:1,..Default::default()};
    let mut f=Field::event_grid(t,s,k as u32,None);
    if swap{
        assert!(duel);
        f.reverse_sides(t);
    }
    let mut player=Pacer::default();
    let mut opponent=Pacer::default();
    let mut changes=0;
    let mut contested=0;
    let mut quiet=0;
    let mut guard=0;
    let mut last=None;
    let mut peak=0f32;
    let mut reversals=0;
    for _ in 0..120*330{
        let mut v=player.at(t,&f,&s,0,[1,4,7][variant],k as i32);
        if variant==0&&f.tick>0{
            v.gas=((f.tick+37*k as i32)%360>11)as u8 as f32;v.stop=0.;v.slide=false;
        }
        assert!(!v.analog&&!v.ai&&!v.boost&&[0.,1.].contains(&v.turn.abs()));
        let rival=if duel{opponent.at(t,&f,&s,1,7,(k as i32+3)%10)}else{Input::default()};
        f.advance(t,&s,[v,rival]);
        let c=&f.cars[0];
        if f.tick<360{continue}
        if !f.finished(0){
            let lead=f.rank(0)==0;
            if last.is_some_and(|l|l!=lead){changes+=1;}
            last=Some(lead);
            let closest=f.cars[1..f.count].iter().map(|p|(p.s-c.s).abs()).fold(f32::MAX,f32::min);
            if closest<18.{contested+=1;}
            if c.gear<0{reversals+=1;}
            if closest>120.{quiet+=1;}
            if closest<34.&&c.act.evade.target().is_some(){guard+=1;}
            peak=peak.max(c.speed()*3.6);
        }
        if (0..f.count).all(|j|f.finished(j)){break;}
    }
    let lines=f.special.lines.unwrap();
    let n=t.gates().len();
    assert!(f.special.valid(&s,t));
    for i in 0..f.count{
        assert!(f.finished(i),"{variant} driver {i} stalled on {} rev{} at {}",t.id,t.reverse,f.cars[i].s);
        assert_eq!(lines.racers[i].next as usize,n);
    }
    let a=lines.racers[0];
    let b=&lines.racers[1..f.count];
    let c=&f.cars[0];
    let d=c.act;
    let time=f.clock[0].finish;
    let proportion=|t:i32|(100.*t as f32*DT/time).round()as i32;
    [(time*100.).round()as i32,f.rank(0)as i32+1,a.vaults as i32,a.charges as i32,a.smashes as i32,
        b.iter().map(|r|r.vaults as i32).sum(),b.iter().map(|r|r.charges as i32).sum(),
        b.iter().map(|r|r.smashes as i32).sum(),d.evade.count as i32,d.stomps as i32,d.uppers as i32,
        d.taken as i32,changes,proportion(contested),proportion(quiet),guard,peak as i32,
        reversals,lines.broken.count_ones()as i32,((time-f.clock[1].finish)*100.)as i32]
}

#[test]
#[ignore="keyboard tests for every breakline in both directions"]
fn all_lines(){
    let opt=std::env::var("ASTRA_LAB").unwrap_or_default();
    let duel=opt.contains("duel");
    let swap=opt.contains("swap");
    let n=if opt.contains("more"){7}else{2};
    std::thread::scope(|pool|{
        let jobs:Vec<_>=(0..crate::track::TRACK_COUNT).map(|id|pool.spawn(move||{
            let mut rows=vec![];
            for rev in 0..=1{
                let t=Track::new(id,rev==1);
                for style in (if duel{2}else{0})..=2{
                    for k in 0..n{rows.push((id,rev,style,k,lap(&t,style,k,duel,swap)));}
                }
            }
            rows
        })).collect();
        for j in jobs{for (id,rev,style,k,row) in j.join().unwrap(){
            println!("LINE {id} {rev} {style} {k} {row:?}");
        }}
    });
}
