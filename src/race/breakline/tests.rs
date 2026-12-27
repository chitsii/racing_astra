use super::*;

fn game(t:&Track)->(Field,Setup){
    let s=Setup{mode:Mode::Duel,rule:Rule::Breakline,track:t.id,reverse:t.reverse,laps:9,..Default::default()};
    let mut f=Field::grid(t,s);
    f.tick=316;
    (f,s)
}
fn run(t:&Track,f:&mut Field,cars:[(f32,f32,f32);2],advance:[f32;2]){
    for (c,(s,lane,height)) in f.cars.iter_mut().zip(cars){
        c.set_pose(t,s,lane,85.);
        c.arc.height=height;
        c.arc.airborne=if height>0.{0.52}else{0.};
        c.act.hop=height>0.;
    }
    let old=std::array::from_fn(|j|f.cars[j].peer(t));
    for i in 0..2{f.cars[i].s+=advance[i];}
    f.tick+=1;
    f.score_special(t,9,&old);
}
#[test]
fn each_direction_has_clear_ground_for_switch_and_wall(){
    for id in 0..crate::track::TRACK_COUNT{
        for rev in [false,true]{
            let t=Track::new(id,rev);
            let sites=t.gates();
            assert!((4..=7).contains(&sites.len()));
            for &z in sites{assert!(plan::quality(&t,z as f32).is_some(),"{id} {rev} {z}");}
            assert!(sites.windows(2).all(|a|a[1]>a[0]+500));
            let (mut f,s)=game(&t);
            for n in 0..sites.len()*9{
                let g=f.special.lines.unwrap().gate(&t,n as u8,9).unwrap();
                let z=g.at;
                for y in [g.switch(),z]{
                    run(&t,&mut f,[(y-0.5,-2.,0.),(y-0.3,2.,3.)],[1.,1.]);
                }
                let lines=f.special.lines.unwrap();
                assert!(lines.gate(&t,n as u8,9).unwrap().side>0.);
                assert_eq!(lines.racers[1].vaults,n as u8+1);
                assert_eq!(lines.racers[0].charges,n as u8+1);
                assert!(f.special.valid(&s,&t));
            }
        }
    }
}

#[test]
fn earlier_fraction_decides_the_wall_and_the_wreckage(){
    let t=Track::new(0,false);let (mut f,_)=game(&t);
    let z=t.gates()[0]as f32;let a=z-LEAD;
    run(&t,&mut f,[(a-0.4,2.,0.),(a-0.59,-2.,0.)],[0.45,1.2]);
    let lines=f.special.lines.unwrap();
    assert_eq!(lines.armed,1);
    assert_eq!(lines.right,0);
    run(&t,&mut f,[(z-0.71,-2.,0.),(z-0.23,-4.7,0.)],[0.89,0.66]);
    let lines=f.special.lines.unwrap();
    assert_eq!(lines.broken,1);
    assert_eq!(lines.racers[0].outcome,Outcome::None);
    assert_eq!(lines.racers[1].outcome,Outcome::Smash);
    assert!(f.cars[0].speed()>84.&&f.cars[1].speed()<67.);
    assert_eq!(f.cars[1].hits,1);
    // Driving back and forth must not earn a second pass.
    run(&t,&mut f,[(z-0.31,2.,0.),(z-0.23,-4.7,3.)],[0.89,0.66]);
    assert_eq!(lines,f.special.lines.unwrap());
}

#[test]
fn a_dead_heat_does_not_depend_on_driver_order(){
    let t=Track::new(0,false);
    let z=t.gates()[0]as f32;
    for swapped in [false,true]{
        let (mut f,s)=game(&t);
        let order=|mut cars:[(f32,f32,f32);2]|{if swapped{cars.swap(0,1);}cars};
        run(&t,&mut f,order([(z-LEAD-0.5,2.,0.),(z-LEAD-0.5,-2.,0.)]),[1.;2]);
        assert_eq!(f.special.lines.unwrap().right,0);
        // Two separate cars reach the same intact barrier at the exact
        // same time. A third car even a fraction later would see a gap.
        run(&t,&mut f,order([(z-0.5,-2.,0.),(z-0.5,-4.7,0.)]),[1.;2]);
        let lines=f.special.lines.unwrap();
        assert_eq!(lines.broken,1);
        assert!(lines.racers[..2].iter().all(|r|r.outcome==Outcome::Smash));
        assert!(f.special.valid(&s,&t));
        let y=t.gates()[1]as f32-LEAD-0.5;
        run(&t,&mut f,order([(y,0.,0.),(y,-2.,0.)]),[1.;2]);
        assert_eq!(f.special.lines.unwrap().right,2);
    }
}

#[test]
fn only_consistent_barrier_results_are_replayed(){
    let t=Track::new(0,false);
    let (mut f,s)=game(&t);
    let z=t.gates()[0]as f32;
    run(&t,&mut f,[(z-LEAD-0.3,2.,0.),(z-LEAD-0.7,-2.,0.)],[1.,1.]);
    run(&t,&mut f,[(z-0.3,2.,0.),(z-0.7,-2.,0.)],[1.,1.]);
    assert!(f.special.valid(&s,&t));
    let mut invalid=f.special;
    invalid.points[0]=1;
    assert!(!invalid.valid(&s,&t));
    let lines=f.special.lines.unwrap();
    let mut invalid=lines;
    invalid.broken=0;
    assert!(!invalid.valid(4,2));
    let mut invalid=lines;
    invalid.racers[1].outcome=Outcome::Vault;
    assert!(!invalid.valid(4,2));
    let mut invalid=lines;
    invalid.racers[0]=Run::default();
    assert!(!invalid.valid(4,2));
    let mut invalid=lines;
    invalid.armed=255;
    assert!(!invalid.valid(4,2));
}

#[test]
fn a_brief_launch_is_enough_on_the_red_half(){
    let t=Track::new(0,false);let (mut f,s)=game(&t);
    let z=t.gates()[0]as f32;
    for (i,c) in f.cars[..2].iter_mut().enumerate(){
        c.set_pose(&t,z-LEAD-3.-i as f32*2.,if i==0{2.}else{-2.},75.);
        c.energy=0.395;
    }
    for _ in 0..500{
        let c=&f.cars[0];
        let jump=z-c.s<=c.speed()*0.55&&z-c.s>=c.speed()*0.31;
        let go=Input{gas:1.,..Default::default()};
        f.advance(&t,&s,[Input{slide:jump,..go},go]);
        if f.cars[1].s>=z{break}
    }
    let lines=f.special.lines.unwrap();
    assert_eq!(lines.racers[0].outcome,Outcome::Vault);
    assert_eq!(lines.racers[1].outcome,Outcome::Charge);
    assert!(f.cars[1].energy-f.cars[0].energy>0.47);
    assert!(f.cars[0].speed()>f.cars[1].speed()+8.);
}
