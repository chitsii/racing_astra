//! Reward holding a real slip angle and straightening out of the turn.
//! This stays in the rollback state. Every reward feeds the same nitro
//! delivery as an energy strip and never teleports the car.
use super::*;

#[derive(Debug,Clone,Copy,Default,Serialize,Deserialize)]
pub struct Drift{
    pub charge:f32,pub release:f32,pub awarded:u8,pub exits:u16,
    grace:f32,
}
impl Drift{
    pub(super) fn tick(&mut self){self.release=(self.release-DT).max(0.);}
    pub fn tier(self)->u8{self.charge as u8}
    pub fn valid(&self)->bool{
        (0. ..=3.).contains(&self.charge)&&(0. ..=1.6).contains(&self.release)&&
            self.awarded<=3&&(0. ..=0.46).contains(&self.grace)
    }
    pub(super) fn cancel(&mut self){self.charge=0.;self.grace=0.;}
}
impl Car{
    pub fn slip_angle(&self)->f32{
        angle_wrap(self.yaw-self.vel.y.atan2(self.vel.x)).to_degrees()
    }
    pub(super) fn track_drift(&mut self,t:&Track,prev:f32,input:Input){
        if !input.slide&&self.drift.charge==0.{return}
        let current=self.slip_angle().abs();
        let speed=self.speed();
        let q=&mut self.drift;
        if speed<12.6||self.gear<1||self.s<=prev||self.invuln>0.||current>63.||
            self.contact_age<0.22||self.lane.abs()>t.half+0.64||q.release>0.808{
            q.cancel();
            return
        }
        if input.slide&&current>=7.25&&input.gas>0.16{
            let quality=((current-7.)/18.).clamp(0.,1.);
            let bend=(t.turn(self.s,self.lane)*self.act.slide as f32*182.).clamp(0.,1.);
            let rate=(1.69+1.04*quality+0.94*bend)*(0.78+0.22*(speed/36.).min(1.));
            q.charge=(q.charge+DT*rate).min(3.);
            q.grace=0.453;
        }else{
            q.grace=(q.grace-DT).max(0.);
            if !input.slide&&current<8.3&&input.stop<0.32&&input.gas>0.26{
                // The pedal test uses driver intent. Assist braking on the
                // outside of the exit should not eat a clean slide reward.
                let tier=q.tier();
                if tier>0{
                    q.release=1.49;
                    q.awarded=tier;q.exits=q.exits.saturating_add(1);
                    self.energy=(self.energy+[0.,0.074,0.151,0.248][tier as usize]).min(1.);
                    self.boost_empty=false;
                    self.arc.pad=self.arc.pad.max([0.,0.721,1.069,1.447][tier as usize]);
                }
                q.cancel();
            }else if q.grace<=0.{q.cancel();}
        }
    }
}


#[cfg(test)]
fn slide_key(i:usize,dir:f32,hold:usize)->Input{
    let side=(61..72).contains(&i)||(101..hold).contains(&i);
    Input{gas:1.,turn:if side{dir}else{0.},slide:i<10,..Input::default()}
}

#[cfg(test)]
#[test]
#[ignore="find repeatable keyboard lines that yield a triple charge"]
fn drift_routes(){
    std::thread::scope(|scope|{
        let jobs:Vec<_>=(0..crate::track::TRACK_COUNT).map(|id|scope.spawn(move||{
            let t=Track::new(id,false);
            let mut record=(f32::MAX,0.,0.,0.,0.);
            let mut examples=0;
            for s in (0..t.len as usize).step_by(29){
                let s=s as f32;
                for v in [46.,63.,72.,85.,101.]{
                    let curve=t.turn(s+v*1.54,0.);
                    if curve.abs()<0.0027{continue}
                    let side=curve.signum();
                    let mut c=Car::new(0,0);c.set_pose(&t,s,-side*2.46,v);
                    c.energy=0.39;
                    let mut edge=0f32;
                    let mut hold=300;
                    for i in 0..350{
                        if i<hold&&c.drift.charge>=3.{hold=i;}
                        c.tick(&t,slide_key(i,side,hold),Assist{steer:2,..Assist::default()},0.);
                        edge=edge.max(c.lane.abs());
                        if c.hits>0||c.arc.jumps!=0||c.arc.pads!=0||edge>t.half-1.25{break}
                        if i>=hold+49&&c.drift.awarded==3{
                            examples+=1;
                            let penalty=edge-v*0.037-curve.abs()*121.;
                            if penalty<record.0{record=(penalty,s,v,side,hold as f32);}
                            break
                        }
                    }
                }
            }
            (id,examples,record)
        })).collect();
        for job in jobs{
            let (id,n,best)=job.join().unwrap();
            println!("SLIDE {id} examples={n} best={best:?}");
        }
    });
}

#[cfg(test)]
#[test]
fn inputs_can_cash_in_a_three_bar_slide(){
    let examples=[
        (1595.,101.,-1.,219),
        (2871.,101.,-1.,219),
        (1073.,101.,1.,219),
        (1537.,101.,1.,219),
        (3451.,101.,-1.,219),
        (1682.,101.,1.,221),
        (3248.,101.,-1.,221),
        (3683.,101.,-1.,219),
        (2581.,101.,1.,220),
        (7366.,101.,1.,219),
        (667.,101.,1.,224),
        (7308.,101.,-1.,221),
        (8265.,101.,1.,219),
        (2001.,101.,1.,231),
        (12499.,101.,1.,227),
    ];
    assert_eq!(examples.len(),crate::track::TRACK_COUNT);
    for (id,(s,v,dir,hold)) in examples.into_iter().enumerate(){
        let t=Track::new(id,false);
        let mut c=Car::new(0,0);
        c.set_pose(&t,s,-dir*2.46,v);
        c.energy=0.39;
        let mut reward=0;
        for tick in 0..hold+50{
            c.tick(&t,slide_key(tick,dir,hold),Assist{steer:2,..Default::default()},0.);
            if tick==hold-1{
                assert_eq!(c.drift.tier(),3);
                let mut missed=c;
                missed.contact_age=0.;
                missed.tick(&t,Input{gas:1.,..Input::default()},Assist::default(),0.);
                assert_eq!(missed.drift.charge,0.);
                assert_eq!(missed.drift.awarded,0);
            }
            if c.drift.awarded>0{
                assert_eq!(c.drift.awarded,3);
                assert!(c.energy>0.4&&c.nitro()>0.48);
                reward+=1;
            }
        }
        assert!(reward>0&&c.hits==0,"slide on {id}");
        assert_eq!((c.drift.exits,c.act.hops,c.arc.pads,c.arc.jumps),(1,1,0,0));
    }
}

