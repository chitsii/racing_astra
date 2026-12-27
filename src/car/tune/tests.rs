use super::*;
use crate::{car::CAR_COUNT,race::Choice};

#[test]
fn dyno_envelope(){
    let t=Track::new(0,false);
    for id in 0..CAR_COUNT{
        let mut stock=Metrics::default();
        for (i,(_,p)) in PRESETS.iter().enumerate(){
            let stats=Metrics::measure(&t,id,*p);
            println!("DYNO {id} {i} {stats:?}");
            assert!((1.15..2.4).contains(&stats.sprint));
            assert!((6.4..10.).contains(&stats.quarter));
            assert!((170.0..340.).contains(&stats.terminal));
            assert!((8.2..15.).contains(&stats.stop));
            assert!((4.3..6.8).contains(&stats.lateral));
            if i==0{stock=stats;}
            if i==2{assert!(stats.lateral>stock.lateral);}
            if i==3{assert!(stats.lateral<stock.lateral);}
        }
    }
}
#[test]
fn bounded_wire_format(){
    let mut c=Choice::default();
    c.model=5;c.paint=19;c.livery=7;
    c.mods=super::Mods{tune:PRESETS[3].1,finish:3,rim:5,number:99};
    assert!(c.valid());
    let encoded=postcard::to_allocvec(&c).unwrap();
    assert!(encoded.len()<22);
    let copy=postcard::from_bytes::<Choice>(&encoded).unwrap();
    assert_eq!(copy.mods,c.mods);
    assert_eq!(copy.mods.material(7,5)as u32,7|(3<<4)|(5<<6)|(99<<9)|(5<<16));
    c.mods.tune.balance=-128;assert!(!c.valid());
    c.mods.tune.balance=5;c.mods.tune.wing=6;assert!(!c.valid());
    c.mods.tune.wing=-5;c.mods.finish=4;assert!(!c.valid());
    c.mods.finish=0;c.mods.number=100;assert!(!c.valid());
}

#[test]
fn wheel_parts_are_wire_compatible(){
    let mut m=Mods::default();
    let mut ids=std::collections::HashSet::new();
    for wheel in 0..7{for rim in 0..6{for caliper in 0..6{
        m.wheels(wheel,rim,caliper);assert!(m.valid());
        let bits=(m.material(7,5)+0.5)as u32;
        assert_eq!((bits>>6)&7,rim as u32);
        assert_eq!((bits>>20)&7,caliper as u32);
        assert_eq!(wheel,m.wheel());
        assert!(ids.insert(m.rim));
        assert_eq!(postcard::to_allocvec(&m).unwrap().len(),postcard::to_allocvec(&Mods::default()).unwrap().len());
    }}}
    assert_eq!(ids.len(),252);
    for bad in 252..=255{m.rim=bad;assert!(!m.valid());}
}
#[test]
fn tuning_all_circuits(){
    let mut n=0;
    let mut impacts=0;
    for track in 0..crate::track::TRACK_COUNT{
        let t=Track::new(track,track%2==1);
        for id in 0..CAR_COUNT{
            for (p,(_,tune)) in PRESETS.iter().enumerate().skip(1){
                let mut c=Car::new(id,0);c.mods.tune=*tune;
                c.set_pose(&t,-5.,0.,0.);
                let rain=if p==4{1.}else{0.};
                for k in 0..120*240{
                    let v=c.driver(&t,&[],0,0.972,rain,k as f32*DT);
                    c.tick(&t,v,Assist::default(),rain);
                    if c.s>=t.len{break}
                }
                assert!(c.s>=t.len&&c.speed().is_finite(),"{track} {id} {p}");
                if c.hits>0{println!("TUNING IMPACTS {track} {id} {p} {} hits",c.hits);}
                impacts+=c.hits;n+=1;
            }
        }
    }
    println!("TUNING {n} laps {impacts} impacts");
    assert!(impacts<10);
}
