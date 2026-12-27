//! Offline balance lab. Deterministic keyboard-like inputs and a racing line
//! driver are independent baselines. Descriptive statistics do not alter the
//! race, nor do they grant the computer extra power.
use super::*;


fn keys(f:&Field,t:&Track,strong:bool)->Input{
    let c=f.cars[0];
    let speed=c.speed();
    let aim=t.road(c.s+8.+0.71*speed,c.lane);
    let target=c.target_point(t,8.+0.71*speed,aim,aim.line*0.49)-c.pos(t);
    let error=crate::track::heading(c.yaw+c.omega*0.14).angle_to(target);
    let turn=if error.abs()>0.061{error.signum()}else{0.};
    let mut input=Input{
        turn,gas:1.,boost:strong&&speed>28.,..Default::default()
    };
    if c.flying(){input.slide=strong;input.turn=0.;}
    input
}

fn run(id:usize,level:usize,pilot:usize,laps:usize,reverse:bool,rule:Rule)->[f32;14]{
    let t=Track::new(id,reverse);
    let s=Setup{track:id,reverse,laps,difficulty:level,rule,weather:if reverse{2}else{0},..Default::default()};
    let mut f=Field::grid(&t,s);
    let mut input=Input::default();
    let mut nearby=0;
    let mut late=0;
    let mut last_third=0;
    let mut draft=0;
    let mut passes=0;
    let mut lost=0;
    let mut root=0.;
    let mut peak=0f32;
    let mut hard=0;
    let mut lap=0.;
    let mut ahead=[false;GRID];
    let mut slow=[0;GRID];
    let mut worst=0;
    for i in 0..120*300*laps{
        if pilot<2{
            if i%if pilot==0{20}else{15}==0{input=keys(&f,&t,pilot==1);}
        }else{
            let now=f.time();
            let peers:[Peer;GRID]=std::array::from_fn(|k|f.cars[k].peer(&t));
            let cell=if s.rule==Rule::Rush{t.next_cell(f.special.charges[0].next,s.laps)}else{None};
            input=f.cars[0].pilot(&t,&peers[..f.count],0,(0.998,s.rain(),now),cell);
        }
        let old=f.cars[0].impact;
        f.advance(&t,&s,[input,Input::default()]);
        if f.tick<0{continue;}
        let c=f.cars[0];
        if f.finished(0)&&lap==0.{lap=f.clock[0].finish;}
        if f.finished(0)&&f.order[..f.count].iter().any(|&k|k!=0&&f.finished(k)){break}
        if lap>0.{continue}
        let mut gap=f32::INFINITY;
        for k in 1..f.count{
            let other=f.cars[k];
            let delta=c.s-other.s;
            if delta>4.2&&!ahead[k]{passes+=1;ahead[k]=true;}
            if delta< -4.2&&ahead[k]{lost+=1;ahead[k]=false;}
            gap=gap.min(delta.abs());
            if other.speed()<5.&&f.time()>4.&&!f.finished(k){slow[k]+=1;worst=worst.max(slow[k]);}else{slow[k]=0;}
        }
        if c.draft>0.21{draft+=1;}
        if c.impact>old+0.28&&c.impact>0.47{hard+=1;}
        let near=gap<1.24*c.speed()+6.;
        let percent=c.s/t.len/laps as f32;
        if near{nearby+=1;}
        if percent>0.6667{last_third+=1;if near{late+=1;}}
        root+=gap;
        peak=peak.max(gap);
    }
    let winner=f.order[..f.count].iter().copied().find(|&x|x!=0).unwrap();
    let rival=f.clock[winner].finish;
    let div=(lap/DT).max(1.);
    let ai_hits=f.cars[1..f.count].iter().map(|c|c.hits as u32).sum::<u32>()as f32/(f.count-1)as f32;
    assert!(lap>0.1&&rival>0.,"{id} pilot={pilot} rival={rival} lap={lap} worst={worst}");
    [lap,lap-rival,(f.rank(0)+1)as f32,nearby as f32/div*100.,late as f32*100./last_third.max(1)as f32,
     passes as f32,lost as f32,f.cars[0].hits as f32,hard as f32,ai_hits,draft as f32*DT,root/div,peak,worst as f32*DT]
}


#[test]
#[ignore]
fn traffic_report(){
    let mut data=vec![];
    let settings=std::env::var("ASTRA_TRAFFIC").unwrap_or_default();
    let count=crate::track::TRACK_COUNT;
    let reverse=settings.contains("reverse");
    let laps=if settings.contains("multi"){2}else{1};
    let rule=if settings.contains("rush"){Rule::Rush}else if settings.contains("battle"){Rule::Battle}else{Rule::Circuit};
    let first=if settings.contains("quick"){1}else{0};
    std::thread::scope(|scope|{
        let mut threads=vec![];
        for id in 0..count{
            threads.push(scope.spawn(move||{
                let mut results=vec![];
                for level in first..4{
                    for pilot in first..3{
                        let result=run(id,level,pilot,laps,reverse,rule);
                        results.push((id,level,pilot,result));
                    }
                }
                results
            }));
        }
        for work in threads{data.extend(work.join().unwrap());}
    });
    for (id,level,pilot,result) in data{
        println!("PACK {id} {level} {pilot} {:?}",result.map(|x|(100.*x).round()*0.01));
    }
}

#[test]
#[ignore="balance check all venues, no steering or tricks"]
fn unattended(){
    let mut results=vec![];
    std::thread::scope(|scope|{
        let jobs:Vec<_>=(0..crate::track::TRACK_COUNT).map(|id|scope.spawn(move||{
            let t=Track::new(id,false);
            let mut rows=vec![];
            for (level,boost) in [(0,true),(1,false),(1,true),(2,true)]{
                let s=Setup{track:id,laps:1,difficulty:level,..Default::default()};
                let mut f=Field::grid(&t,s);
                let mut highest=0f32;let mut last=0.;
                for _ in 0..120*420{
                    let gas=Input{gas:1.,boost,..Default::default()};
                    f.advance(&t,&s,[gas,Input::default()]);
                    highest=highest.max(f.cars[0].speed());
                    if f.clock[0].finish>0.{last=f.clock[0].finish;break}
                    if f.finished(f.order[0])&&f.time()>f.clock[f.order[0]].finish+50.{break}
                }
                rows.push((id,level,boost,f.rank(0)+1,last,f.clock[f.order[0]].finish,highest*3.6,f.cars[0].hits));
            }
            rows
        })).collect();
        for job in jobs{results.extend(job.join().unwrap());}
    });
    for (id,level,b,r,lap,w,v,h) in results{
        println!("CRUISE {id} {level} {b} {r} {lap:.2} {w:.2} {v:.0} {h}");
    }
}
