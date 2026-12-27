use super::*;

fn duel(rule:Rule)->Setup{Setup{mode:Mode::Duel,rule,laps:9,..Default::default()}}

#[test]
fn all_gates_and_cells_are_reachable(){
    let mut locations=0;
    for i in 0..crate::track::TRACK_COUNT{
        for backwards in [false,true]{
            let t=Track::new(i,backwards);
            let mut s=duel(Rule::Battle);
            s.track=i;s.reverse=backwards;
            let mut f=Field::grid(&t,s);
            let mut pos=0.;
            for n in 0..GATES*9{
                let d=t.battle_gate(n);
                assert!(d>pos+80.);
                for j in &t.features.jumps{
                    let dist=t.delta(d,j.at);
                    assert!(!(0.0..j.span).contains(&dist),"gate in air {i} {backwards} index {n} at {d} offset {dist}");
                }
                f.tick=n as i32*963+5;
                let first=(n%2)as usize;
                f.cars[first].s=d-0.12;
                f.cars[1-first].s=d-0.6;
                let prev=std::array::from_fn(|i|f.cars[i].peer(&t));
                f.cars[first].s=d+0.19;
                f.cars[1-first].s=d+0.38;
                f.score_special(&t,9,&prev);
                assert_eq!(f.special.passed,n+1);
                assert_eq!(f.special.owner(n),first);
                assert!(f.special.valid(&s,&t));
                pos=d;
            }
            assert_eq!(f.special.points.iter().sum::<u8>(),72);
            assert!((pos-9.*t.len).abs()<0.1);
            s.rule=Rule::Rush;
            let mut spec=Special{rule:s.rule,..Default::default()};
            let car=&mut f.cars[0];
            let mut count=0;
            for idx in 0..t.cells()*9{
                let Some(cell)=t.cell(idx)else{continue};
                assert!(cell.side.abs()+0.9<t.half);
                assert!(cell.hit(cell.target(-1.)));
                assert!(cell.hit(cell.target(1.)));
                car.s=cell.s+0.083;car.lane=cell.target(idx as f32%2.-0.5);
                car.energy=0.;
                spec.collect(&t,car,0,cell.s-0.082,idx as i32*362+9,9);
                count+=1;
                assert_eq!(spec.charges[0].hits,count);
                assert_eq!(spec.charges[0].chain,(count%3)as u8);
                assert!(spec.valid(&s,&t));
                assert_eq!(car.energy,if count%3==0{1.}else{0.275});
                car.energy=0.;
                spec.collect(&t,car,0,cell.s-0.08,idx as i32*362+12,9);
                assert_eq!(car.energy,0.);
            }
            assert!(count>=54);
            locations+=count;
        }
    }
    println!("Charge routes checked {locations}");
}

#[test]
fn rush_individual_miss_and_retry(){
    let track=Track::new(0,false);
    let s=duel(Rule::Rush);
    let mut f=Field::grid(&track,s);
    let mut from=0;
    for k in 0..4{
        let cell=track.next_cell(from,1).unwrap();
        let target=cell.target(1.);
        for i in 0..2{
            let car=&mut f.cars[i];
            car.energy=0.15;
            car.s=cell.s+0.18;
            car.lane=if i==1&&k==1{if cell.twin{0.}else{-target.signum()*track.half}}else{target};
            f.special.collect(&track,car,i,cell.s-0.081,15_000,1);
        }
        from=f.special.charges[0].next;
    }
    let [a,b,..]=f.special.charges;
    assert_eq!((a.hits,a.best,a.chain),(4,3,1));
    assert_eq!((b.hits,b.best,b.chain),(3,2,2));
}
#[test]
fn battle_ranking_tie_and_timeout(){
    let t=Track::new(2,true);
    let s=duel(Rule::Battle);
    let mut f=Field::grid(&t,s);
    f.special.points=[5,3];
    f.cars[1].s=t.len;
    f.sort();assert_eq!(f.order[0],1);
    f.tick=9160;f.clock[1].finish=76.;
    f.sort();assert_eq!(f.order[0],0);
    f.tick=14000;f.sort();assert_eq!(f.order[0],1);
    f.clock[0].finish=80.;f.sort();assert_eq!(f.order[0],0);
    f.special.points=[4,4];f.sort();assert_eq!(f.order[0],1);
}

#[test]
fn only_two_cars_in_cpu_battle(){
    let t=Track::new(0,false);
    for rule in [Rule::Rush,Rule::Battle]{
        let s=Setup{rule,laps:1,difficulty:2,..Default::default()};
        let mut f=Field::grid(&t,s);
        assert_eq!(f.count,if rule==Rule::Battle{2}else{GRID});
        for _ in 0..28000{
            f.advance(&t,&s,Default::default());
            if f.finished(1){break}
        }
        assert!(f.finished(1));
        if rule==Rule::Battle{assert_eq!(f.special.points,[0,8]);}
        else{assert!(f.special.charges[1].hits>0);}
    }
}
