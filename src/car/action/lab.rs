//! Reproducible headless tests for human-scale inputs, cone clearance,
 //! thrust management and the number of meaningful car-to-car encounters.
use super::*;
use crate::race::{Field,Setup};

fn human(t:&Track,c:Car,strong:bool)->Input{
    let v=c.speed();
    let aim=t.road(c.s+8.+0.71*v,c.lane);
    let target=c.target_point(t,8.+0.71*v,aim,aim.line*0.49)-c.pos(t);
    let error=heading(c.yaw+c.omega*0.14).angle_to(target);
    let turn=if error.abs()>0.061{error.signum()}else{0.};
    let mut input=Input{turn,gas:1.,boost:strong&&v>28.,..Default::default()};
    if c.flying()&&!c.act.hop{input.slide=strong;input.turn=0.;}
    input
}

fn lap(id:usize,pilot:usize,rev:bool,rain:f32,verbose:bool,t:&Track)->[f32;12]{
    let mut c=Car::new(0,0);
    c.set_pose(t,-12.,0.,0.);
    let mut input=Input::default();
    let mut r=[0f32;12];
    let mut s0=0.;
    for i in 0..120*300{
        let now=i as f32*DT;
        if pilot<2{
            if i%15==0{input=human(t,c,pilot==1);}
        }else{
            let skill=[0.,0.,0.82,0.91,0.986,1.045,1.126,1.25,1.05,1.][pilot];
            input=c.driver(t,&[],0,skill,rain,now);
            if pilot==8{input.gas=1.;input.stop=0.;input.boost=true;}
            if pilot==9{input.gas=1.;input.stop=0.;input.boost=false;}
        }
        let old=c;
        let assist=Assist{steer:2,brake:false,manual:false};
        c.tick(t,input,assist,rain);
        if verbose&&(c.hits>old.hits||(c.s-s0).abs()>=if verbose{45.}else{90.}){
            s0=c.s;
            println!("D {pilot} {now:.2} {:.0} {:.2} {:.0} {:.0} {:.0} {:.0} {:.0} {:.0} {:.0} {:.2} {:.2} {:.2} {} {}",
                c.s,c.lane,c.speed()*3.6,c.safe(t,rain)*3.6,c.energy*100.,c.gas*100.,c.boost*100.,c.brake*100.,
                c.arc.pad*100.,c.steer_cmd,t.turn(c.s,c.lane)*1000.,c.arc.height,c.flying()as i32,c.hits);
        }
        r[1]=r[1].max(c.speed()*3.6);
        r[2]+=DT*c.brake;
        r[3]+=DT*c.boost;
        r[4]+=DT*input.turn.abs();
        r[5]+=DT*c.gas;
        r[6]=r[6].max(t.turn(c.s,c.lane).abs()*1000.);
        r[7]+=DT*if c.energy<0.15{1.}else{0.};
        r[8]=c.hits as f32;r[9]=c.arc.pads as f32;r[10]=r[10].max(c.lane.abs());r[11]+=DT*c.scrape;
        if c.s>=t.len{r[0]=now+DT;break}
    }
    assert!(r[0]>0.,"track {id} rev {rev} wet {rain} pilot {pilot} stopped at {}",c.s);
    r.map(|v|(v*100.).round()/100.)
}
#[test]
#[ignore="compare a held throttle with full brake, coast and nitro control"]
fn speed_scan(){
    let opt=std::env::var("ASTRA_LAB").unwrap_or_default();
    let show:Vec<_>=opt.split_whitespace().filter_map(|x|x.parse::<usize>().ok()).collect();
    let rev=opt.contains("rev");let rain=if opt.contains("wet"){1.}else{0.};
    std::thread::scope(|scope|{
        let mut jobs=vec![];
        for id in 0..crate::track::TRACK_COUNT{
            let verbose=show.contains(&id);
            if !show.is_empty()&&!verbose{continue;}
            jobs.push(scope.spawn(move||{
                let t=Track::new(id,rev);
                let mut rows=vec![];
                for p in 0..10{
                    let row=lap(id,p,rev,rain,verbose,&t);
                    rows.push((id,p,row));
                }
                rows
            }));
        }
        for job in jobs{
            for (id,p,row) in job.join().unwrap(){println!("LAB {id} {p} {row:?}");}
        }
    });
}
#[test]
#[ignore="log close calls, combat and finishing order"]
fn brawl_scan(){
    let opt=std::env::var("ASTRA_LAB").unwrap_or_default();
    let rev=opt.contains("rev");
    let level=opt.split_whitespace().find_map(|x|x.parse::<usize>().ok()).unwrap_or(1);
    std::thread::scope(|scope|{
        let jobs:Vec<_>=(0..crate::track::TRACK_COUNT).map(|id|scope.spawn(move||{
            let t=Track::new(id,rev);
            let s=Setup{track:id,difficulty:level,laps:1,weather:if rev{2}else{0},reverse:rev,..Default::default()};
            let mut f=Field::grid(&t,s);
            let mut input=Input::default();
            let mut max_speed=0f32;
            let mut brake=0.;
            let mut nearby=0.;
            let mut best=0f32;
            let mut crowd=0.;
            let mut swaps=0;
            let mut place=f.order[0];
            let mut peak=0f32;
            for i in 0..120*300{
                if i%15==0{input=human(&t,f.cars[0],true);}
                f.advance(&t,&s,[input,Input::default()]);
                if f.tick<0{continue;}
                if best==0.{
                    let p=f.order[0];
                    let a=f.cars[p];
                    let b=f.cars[f.order[1]];
                    let gap=a.s-b.s;
                    if gap<29.{nearby+=DT;}
                    peak=peak.max(gap);
                    if f.cars.iter().filter(|c|(c.s-f.cars[0].s).abs()<18.).count()>=2{crowd+=DT;}
                    if place!=p{swaps+=1;place=p;}
                    best=f.clock[p].finish;
                }
                for c in &f.cars[1..]{
                    max_speed=max_speed.max(c.speed()*3.6);
                    brake+=c.brake*DT/(GRID-1)as f32;
                }
                if best>0.&&f.time()>best+15.||f.finished(f.order[GRID-1]){break}
            }
            let sum=|fun:fn(&Action)->u16|f.cars.iter().map(|c|fun(&c.act)as u32).sum::<u32>()as f32;
            let total=[sum(|a|a.hops),sum(|a|a.stomps),sum(|a|a.uppers),f.cars[0].act.taken as f32,
                f.cars.iter().map(|c|c.hits).sum::<u32>()as f32,nearby/best*100.,crowd/best*100.,swaps as f32,peak,
                best,f.rank(0)as f32+1.,max_speed,brake];
            assert!(best>0.);
            (id,total.map(|v|(v*10.).round()/10.))
        })).collect();
        for job in jobs{
            let (id,total)=job.join().unwrap();
            println!("FIGHT {id} {total:?}");
        }
    });
}
