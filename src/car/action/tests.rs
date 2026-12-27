use super::*;
mod evade;
use crate::race::{Field,Mode,Setup};
fn pair(t:&Track,s:f32,speed:f32,gap:f32)->(Field,Setup){
    let setup=Setup{track:t.id,reverse:t.reverse,mode:Mode::Duel,..Default::default()};
    let mut f=Field::grid(t,setup);
    f.tick=1;
    for (j,c) in f.cars[..2].iter_mut().enumerate(){
        c.set_pose(t,s+gap*j as f32,0.,speed);
        c.energy=0.91;
    }
    (f,setup)
}
const GO:Input=Input{turn:0.,gas:1.,stop:0.,slide:false,up:false,down:false,analog:false,ai:false,boost:false,reset:false};
#[test]
fn hop_press_has_one_cost(){
    let t=Track::new(0,false);
    let mut car=Car::new(0,0);
    car.set_pose(&t,0.,0.,48.);
    let mut apex=0f32;
    for _ in 0..270{
        car.tick(&t,Input{slide:true,..GO},Assist::default(),0.);
        apex=apex.max(car.arc.height);
    }
    assert!((2.9..3.2).contains(&apex),"{apex}");
    assert!(!car.flying()&&car.act.hops==1);
    assert!(car.energy<0.75-COST-0.12&&car.energy>0.38,"{}",car.energy);
    assert!(car.speed()>65.);
    let before=car.act.hops;
    car.tick(&t,GO,Assist::default(),0.);
    car.energy=COST-0.01;
    car.tick(&t,Input{slide:true,..GO},Assist::default(),0.);
    assert!(!car.flying()&&car.act.hops==before&&car.act.dry>0);
}
#[test]
fn pulse_and_recovery(){
    let t=Track::new(0,false);
    let mut c=Car::new(1,0);
    c.set_pose(&t,0.,0.,79.);
    let mut i=|input:Input,n:usize|{
        for _ in 0..n{c.tick(&t,input,Assist::default(),0.);}
        c
    };
    let a=i(GO,6);let b=i(Input::default(),13);let d=i(GO,91);
    assert!(a.speed()-b.speed()<0.5);
    assert!(d.speed()>b.speed()+10.&&d.energy<a.energy-0.14);
    let e=i(Input{stop:1.,..Input::default()},73);
    assert!(e.energy>d.energy+0.07&&e.speed()<d.speed()-13.);
}
#[test]
fn tap_drift(){
    let t=Track::new(0,false);let mut c=Car::new(3,0);
    c.set_pose(&t,0.,0.,43.);
    for tick in 0..290{
        let turn=if (71..83).contains(&tick){-1.}else if (106..134).contains(&tick){1.}else{0.};
        let v=Input{turn,slide:tick==0,..GO};
        c.tick(&t,v,Assist::default(),0.);
        if tick==113{assert_eq!(c.act.arm,1);}
        if tick==130{assert!(c.act.drifting());}
    }
    assert!(!c.act.drifting());
}
fn meet(gap:f32,counter:i32,boost:bool,drained:bool)->[Car;2]{
    let t=Track::new(0,false);let (mut f,s)=pair(&t,12.,62.,gap);
    if drained{f.cars[1].energy=0.018;}
    for k in 0..170{
        f.advance(&t,&s,[Input{slide:k==0,boost,..GO},Input{slide:k==counter,..GO}]);
    }
    [f.cars[0],f.cars[1]]
}
#[test]
fn drive_by_and_counter(){
    let plain=meet(9.,-1,false,false);
    let block=meet(9.,97,false,false);
    let empty=meet(9.,97,false,true);
    let fake=meet(9.,97,true,false);
    let early=meet(9.,36,false,false);
    assert_eq!((early[0].act.stomps,early[1].act.uppers),(0,0));
    for c in [plain,block,empty,fake]{
        println!("CHASE {} {} {} {} {} {} {:?} {:?}",c[0].s,c[1].s,c[0].speed(),c[1].speed(),c[0].energy,c[1].energy,c[0].act,c[1].act);
    }
    assert_eq!(plain[0].act.stomps,1);
    assert_eq!(block[1].act.uppers,1);
    assert_eq!(empty[0].act.stomps,1);
    assert!(fake[0].s>fake[1].s&&fake[1].act.uppers==0);
}

#[test]
#[ignore="duel balance lab"]
fn air_grid(){
    let t=Track::new(0,false);
    for speed in [35.,66.,85.]{
        for boost in [false,true]{
            for gap in [5.,7.,9.,11.,13.,15.,17.,19.,21.]{
                let mut line=String::new();
                for defend in (-6..=132).step_by(3){
                    let (mut f,s)=pair(&t,3.,speed,gap);
                    for k in 0..160{
                        f.advance(&t,&s,[Input{slide:k==0,boost,..GO},Input{slide:k==defend,..GO}]);
                    }
                    line.push(if f.cars[0].act.stomps>0{'S'}else if f.cars[1].act.uppers>0{'U'}else if f.cars[0].s>f.cars[1].s{'+'}else{'-'});
                }
                println!("AIR {speed} {boost} {gap:2} {line}");
            }
        }
    }
}

#[test]
fn rear_lamps_show_the_shared_jump_budget(){
    let mut c=Car::new(0,0);
    for (energy,bars) in [(0.,0),(COST-0.0001,0),(COST,1),(COST*2.-0.0001,1),(COST*2.,2),(1.,2)]{
        c.energy=energy;
        assert_eq!(c.fuel_bars(),bars);
    }
}

