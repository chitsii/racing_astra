//! Survey road space in both directions. The actual meters are committed
//! with the course; small differences in floating point cannot move a gate.
use super::*;
pub(super) fn quality(t:&Track,z:f32)->Option<f32>{
    if z<430.||z>t.len-141.{return None}
    let a=z-LEAD;
    if t.forks.iter().any(|f|f.a<z+84.&&f.b>a-10.) ||
        t.features.jumps.iter().any(|j|j.at<z+104.&&j.exit()+131.>a)||
        t.features.pads.iter().any(|p|(p.at-z).abs()<p.long+32.||(p.at-a).abs()<p.long+12.){
        return None
    }
    let mut strain=0.;
    let mut worst=0f32;
    let mut blind=0.;
    let centre=t.frame_at(z,0.);
    for n in -14..=5{
        let s=z+n as f32*16.;
        let r=t.frame_at(s,0.);
        let dot=centre.f.dot(r.f);
        let change=(1.-dot).min(1.6);
        let w=if n< -8{0.34}else{1.};
        strain+=change*w;
        if (-8..=3).contains(&n){worst=worst.max(change);}
        if (-8..-2).contains(&n){
            let eye=r.p+r.u*2.45;
            for i in 1..6{
                let d=i as f32/6.;
                let m=t.frame_at(s+(z-s)*d,0.);
                let h=(eye.lerp(centre.p+centre.u*0.73,d)-m.p).dot(m.u);
                blind+=(0.29-h).max(0.)*0.32;
            }
        }
    }
    if worst>0.75||blind>1.46{return None}
    let pads=t.features.pads.iter().filter(|p|p.at>a&&p.at<z).count()as f32;
    let steep=if t.magnetic(){t.induction(z)*0.07}else{0.};
    Some((1.+steep)/(1.+strain*0.195+blind+worst*1.85+pads*0.24))
}

fn select(t:&Track)->Vec<usize>{
    let cap=((t.len/1070.).round()as usize).clamp(4,7);
    let step=(t.len-560.)/cap as f32;
    let cand:Vec<_>=(430..t.len as usize).step_by(8).filter_map(|s|quality(t,s as f32).map(|q|(s,q))).collect();
    let mut dp=vec![vec![(f32::NEG_INFINITY,0usize);cand.len()];cap];
    let mut result=vec![];
    let mut score=0.;
    for k in 0..cap{
        for (j,&(z,q)) in cand.iter().enumerate(){
            let value=1.4+q;
            let mut best=(value-0.56*((z as f32-590.)/step).abs(),0);
            if k>0{
                best.0=f32::NEG_INFINITY;
                for (i,&(p,_)) in cand[..j].iter().enumerate(){
                    if z-p<515{break}
                    let d=(z-p)as f32/step;
                    let candidate=dp[k-1][i].0+value-0.42*(d-1.).powi(2)-0.32*(d-1.).abs();
                    if candidate>best.0{best=(candidate,i);}
                }
            }
            dp[k][j]=best;
            let total=best.0-0.63*((t.len-z as f32-345.)/step).abs();
            if total>score{
                score=total;
                result.clear();let mut m=j;
                for i in (0..=k).rev(){result.push(cand[m].0);m=dp[i][m].1;}
                result.reverse();
            }
        }
    }
    result
}

#[test]
#[ignore="resurvey after road geometry changes"]
fn line_survey(){
    for id in 0..crate::track::TRACK_COUNT{
        for rev in [false,true]{
            let t=Track::new(id,rev);
            let gates=select(&t);
            println!("PLAN {id:2} {} {:.0} {:?} {:?}",rev as u8,t.len,gates,
                gates.iter().map(|&x|(quality(&t,x as f32).unwrap()*100.)as usize).collect::<Vec<_>>());
        }
    }
}
