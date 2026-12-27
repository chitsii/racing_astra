use super::*;

fn run(t:&Track,v:f32,gap:f32,boost:bool,start:i32,key:u8)->([Car;2],String){
    let (mut f,s)=pair(t,12.,v,gap);
    let mut trace=String::new();
    for k in 0..245{
        let input=if start<0 || k<start || k>=start+if key==1 {45}else if key==2{47}else{26} { GO }
            else if key==1{Input{turn:1.,..GO}} else {Input{stop:1.,..Input::default()}};
        f.advance(t,&s,[Input{slide:k==0,boost,..GO},input]);
        if [36,60,84,100,115,140,244].contains(&k){
            let (a,b)=(&f.cars[0],&f.cars[1]);
            trace+=&format!(" {k} {:.1}/{:.1}/{:.1}",a.s-b.s,b.lane-a.lane,b.speed());
        }
    }
    ([f.cars[0],f.cars[1]],trace)
}

#[test]
#[ignore="measure the room for steering and braking against an incoming attack"]
fn evade_grid(){
    let t=Track::new(0,false);
    for boost in [false,true]{
        for speed in [35.,62.,85.,110.,135.]{
            for gap in [5.,7.,9.,11.,13.,15.,17.,19.]{
                let mut line=String::new();
                for key in [1,2,3]{
                    line.push(' ');
                    for start in (-6..=102).step_by(6){
                        let ([a,b],trace)=run(&t,speed,gap,boost,start,key);
                        if speed==62.&&gap==9.&&!boost&&[-6,24,42,54].contains(&start){
                            println!("TRACE {key} {start:2} {trace}");
                        }
                        line.push(if a.act.stomps>0{'X'}else if b.act.evade.count>0{if a.s>b.s{'d'}else{'D'}}else if b.hits>0{'h'}else if a.s>b.s{'-'}else{'+'});
                    }
                }
                println!("EV {speed:3} {boost} {gap:2} {line}");
            }
        }
    }
}

#[test]
fn take_the_outside_or_tuck_behind(){
    let t=Track::new(0,false);
    for speed in [35.,62.,85.,110.]{
        let ([p,victim],_)=run(&t,speed,9.,false,-1,0);
        assert_eq!((p.act.stomps,victim.act.evade.count),(1,0));
        for key in [1,2,3]{
            let ([a,b],trace)=run(&t,speed,9.,false,42,key);
            assert_eq!((a.act.stomps,b.act.evade.count),(0,1),"{speed} {key} {trace}");
            assert!(b.act.valid()&&b.act.spin==0);
            println!("ESCAPE speed={speed} key={key} gained {:.1}m, now {:.1}m behind",b.s-victim.s,a.s-b.s);
            assert!(b.s>victim.s+10.,"{speed} {key} {trace}");
        }
    }
}

#[test]
fn dodge_needs_a_threat_a_move_and_a_clean_exit(){
    let t=Track::new(0,false);
    for (gap,start,hot,key) in [(9,-1,false,2),(9,81,false,1),(25,24,false,2),(5,33,true,1),(9,35,true,2)]{
        let ([_,b],trace)=run(&t,62.,gap as f32,hot,start,key);
        assert_eq!(b.act.evade.count,0,"{gap} {start} {key} {trace}");
    }
    let (mut f,s)=pair(&t,12.,62.,9.);
    f.cars[1].energy=0.;
    for k in 0..130{
        let turn=if (37..79).contains(&k){-1.}else{0.};
        f.advance(&t,&s,[Input{slide:k==0,..GO},Input{turn,..GO}]);
    }
    let b=&mut f.cars[1];
    assert!(b.can_jump()&&b.act.evade.burst>0);
    b.recover(&t);
    assert_eq!((b.act.evade.count,b.act.evade.burst,b.act.evade.target()),(1,0,None));
}
