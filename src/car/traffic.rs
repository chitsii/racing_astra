//! Local lane planning. The AI sees a read-only snapshot of the entire pack.
//! Resolve three-wide situations before the cars steer, so the order in
//! which controllers tick cannot decide who gets a lane.
use super::*;

#[derive(Clone,Copy,Default)]
struct Rival{
    lane:f32,gap:f32,closing:f32,extent:f32,offset:f32,future:f32,urgency:f32
}
impl Car{
    pub(super) fn plan_traffic(&mut self,t:&Track,peers:&[Peer],idx:usize,ideal:f32,pace:f32,width:f32)->(f32,f32){
        let me=peers[idx];
        let speed=me.spd.max(3.);
        let mut neighbors=[Rival::default();GRID];
        let mut count=0;
        let mut left=if me.lane>=0.&&t.divider(me.s)>0.01{1.73}else{-width};
        let mut right=if me.lane<0.&&t.divider(me.s)>0.01{-1.73}else{width};
        let mut limit=pace;
        let mut press=0f32;
        for (k,p) in peers.iter().enumerate(){
            if k==idx||p.ghost{continue}
            if t.apart(p.s,p.lane,me.s,me.lane){continue}
            let gap=t.delta(p.s,me.s);
            let closing=me.spd-p.spd;
            if gap< -8.+closing.min(0.)*0.73||gap>20.+speed*0.19+closing.clamp(0.,43.)*1.31{continue}
            let extent=me.span+p.span+if k==0{0.54}else{0.328};
            let offset=p.lane-me.lane;
            let future=(p.lane+(p.lateral*0.366).clamp(-1.82,1.82)).clamp(-width,width);
            let approach=(gap.signum()*closing).max(0.);
            let range=if gap>=0.{10.5+speed*0.106+approach*1.18}else{8.1+approach*0.618};
            let urgency=((range-gap.abs())/(range-5.62)).clamp(0.,1.);
            if urgency<=0.{continue}
            // If we are running side by side the forward car keeps its lane
            // too. Allow a small error either way when comparing footprints.
            if gap.abs()<6.1+approach*0.249&&offset.abs()>0.43{
                let center=p.lane+(p.lateral*0.26).clamp(-1.15,1.15);
                if offset>0.{right=right.min(center-extent);}
                else{left=left.max(center+extent);}
            }
            neighbors[count]=Rival{lane:p.lane,gap,closing,extent,offset,future,urgency};
            count+=1;
            press=press.max(urgency);
        }
        self.avoid_timer=(self.avoid_timer-DT).max(0.);
        if count==0{
            if self.avoid_timer<=0.{return (ideal,pace)}
            return (ideal+(self.pass-ideal)*(self.avoid_timer*1.6).clamp(0.,1.),pace)
        }
        // Minimise deviation from the next apex, lateral effort and risk.
        // The previous solution gives the selected side some hysteresis:
        // an opening cannot alternate sides at the physics step rate.
        let traffic=&neighbors[..count];
        let last=if self.avoid_timer>0.{self.pass}else{me.lane};
        let mut chosen=me.lane;
        let mut best=f32::INFINITY;
        if left>right{
            let mid=((left+right)*0.5).clamp(-width,width);
            left=mid;right=mid;
        }
        left=left.clamp(-width,width);
        right=right.clamp(-width,width);
        for k in 0..=22{
            let y=match k{
                0=>ideal.clamp(left,right),1=>last.clamp(left,right),
                _=>left+(right-left)*(k-2)as f32*0.05
            };
            let mut cost=(y-ideal).abs()*0.41+(y-last).abs()*0.27+(y-me.lane).abs()*0.18;
            cost+=(y.abs()-width+0.7).max(0.)*0.65;
            for p in traffic{
                let separation=(p.future-y).abs();
                let avoid=(p.extent+0.39-separation).max(0.);
                let over=p.gap.abs()<7.8+p.closing.abs()*0.763;
                let crosses=p.offset*(p.lane-y)<0.&&p.offset.abs()>0.39;
                cost+=(avoid*(4.+avoid*1.8)+if crosses{if over{14.}else{4.}}else{0.})*p.urgency;
            }
            if cost<best{chosen=y;best=cost;}
        }
        // Lift only when the predicted path stays blocked. Reserve enough
        // braking distance to follow a rival diving into a hairpin, while
        // keeping throttle through the draft if another lane is free.
        for p in traffic{
            if p.gap<=0.0{continue}
            let closing=p.closing.max(0.);
            let bias=((p.gap-5.)/(closing+4.)).clamp(0.08,0.67);
            let distance=(p.future-chosen).abs();
            let drift=0.5*(p.future-p.lane)-me.lateral*bias.min(0.23);
            let now=(p.offset+drift).abs();
            let possible=4.76*bias*bias;
            let open=distance>p.extent&&now+possible>p.extent+0.06;
            if now>=p.extent&&distance>=p.extent{continue}
            let room=p.gap-4.72-if open{0.19}else{speed*0.076};
            let safe=if open{room*1.398+2.5}else if room>0.{(16.*room).sqrt().min(room*1.37)}else{room*2.4};
            let cap=(me.spd-p.closing+safe).max(0.);
            if cap<limit{limit=cap;}
        }
        self.pass=chosen;
        self.avoid_timer=0.53;
        let mix=(0.34+press*1.8).min(1.);
        let line=(ideal+(chosen-ideal)*mix).clamp(left,right);
        (line,limit)
    }
}

impl Car{
    /// Ride the wake of a single rival and step out beside it. Stored charge
    /// follows that rival, expires on a missed move and is spent exactly once.
    pub(crate) fn in_wake(&mut self,t:&Track,peers:&[Peer],best:Option<usize>,input:Input){
        let speed=self.speed();
        let q=&mut self.arc;
        if q.flight()||q.slingshot>0.||self.invuln>0.||self.impact>0.115||speed<17.||self.gear<1{
            q.draft_clock=0.;q.wake=0;
            return
        }
        if q.draft_clock>=1.&&q.wake>0{
            if let Some(p)=peers.get(q.wake as usize-1).filter(|p|!p.ghost&&!t.apart(self.s,self.lane,p.s,p.lane)){
                let gap=t.delta(p.s,self.s);
                let clear=(self.lane-p.lane).abs();
                let threshold=1.47+0.45*t.induction(self.s);
                if (1.3..23.).contains(&gap)&&clear>threshold&&input.gas>0.28&&input.stop<0.39{
                    q.slingshot=1.42;
                    q.pad=q.pad.max(if t.extreme(){0.942}else{1.18});
                    q.draft_clock=0.;q.wake=0;
                    self.energy=(self.energy+0.129).min(1.);
                    self.boost_empty=false;
                    return
                }
                if (-1.5..24.).contains(&gap)&&clear<2.11&&p.spd>15.{return}
            }
            q.draft_clock=0.;q.wake=0;
        }
        if let Some(k)=best.filter(|_|self.draft>0.264){
            if q.wake!=k as u8+1{q.draft_clock=0.;}
            q.wake=k as u8+1;
            // Only announce READY inside the pass window. The faint wake
            // farther back may give speed but cannot fire a slingshot yet.
            let gap=t.delta(peers[k].s,self.s);
            let cap=(1.-(gap-22.6).max(0.)*0.0041).max(0.57);
            q.draft_clock=(q.draft_clock+DT*(0.76+0.381*self.draft)).min(cap);
        }else{
            q.draft_clock=(q.draft_clock-DT*1.85).max(0.);
        }
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn wake_gives_a_continuous_readout_until_the_pass_is_possible(){
        let t=Track::new(0,false);
        let mut a=Car::new(0,0);let mut b=Car::new(2,2);
        a.set_pose(&t,24.,0.,73.);
        a.draft=0.63;
        b.set_pose(&t,183.,0.,73.);
        let v=Input{gas:1.,..Default::default()};
        for i in 0..600{
            a.in_wake(&t,&[a.peer(&t),b.peer(&t)],Some(1),v);
            if i>120{assert!((0.5..1.).contains(&a.arc.draft_clock));}
        }
        b.s=a.s+13.;
        for _ in 0..63{a.in_wake(&t,&[a.peer(&t),b.peer(&t)],Some(1),v);}
        assert_eq!(a.arc.draft_clock,1.);
    }
    #[test]
    fn slingshot_needs_a_clean_exit(){
        let t=Track::new(11,false);
        let mut a=Car::new(3,0);
        let mut b=Car::new(2,1);
        let input=Input{gas:1.,..Default::default()};
        a.set_pose(&t,360.,0.,66.);
        b.set_pose(&t,371.,0.,63.);
        a.draft=0.83;
        for _ in 0..144{
            let peers=[a.peer(&t),b.peer(&t)];
            a.in_wake(&t,&peers,Some(1),input);
            assert_eq!(a.arc.slingshot,0.);
        }
        assert_eq!(a.arc.draft_clock,1.);
        a.lane=-2.21;
        let peers=[a.peer(&t),b.peer(&t)];
        for k in 0..4{
            let mut c=a;
            if k==0{c.impact=0.55;}
            if k==1{c.invuln=1.;}
            if k==2{c.s=b.s+3.;}
            let mut other=peers;
            if k==3{other[1].ghost=true}
            c.in_wake(&t,&other,None,input);
            assert_eq!((c.arc.slingshot,c.arc.draft_clock),(0.,0.));
        }
        a.in_wake(&t,&peers,None,input);
        assert!(a.arc.slingshot>1.&&a.arc.pad>0.85&&a.energy>0.87);
        let spent=a.energy;
        a.in_wake(&t,&peers,None,input);
        assert_eq!(a.energy,spent);
    }
    #[test]
    fn off_centre_taps_release_without_adding_energy(){
        let t=Track::new(11,false);
        let mut a=Car::new(0,0);let mut b=Car::new(1,1);
        for offset in [-1.8,-0.4,0.51,1.61]{
            a.set_pose(&t,325.,offset,61.);b.set_pose(&t,329.255,0.,57.);
            let energy=|a:&Car,b:&Car|a.vel.length_squared()*a.spec().mass+b.vel.length_squared()*b.spec().mass;
            let prior=energy(&a,&b);
            assert!(contact(&t,&mut a,&mut b));
            assert!(a.vel.y*offset>0.&&b.vel.y*offset<0.);
            assert!(energy(&a,&b)<prior);
            assert!(!contact(&t,&mut a,&mut b));
        }
    }
}

#[cfg(test)]
#[test]
fn rounded_bumpers_conserve_momentum(){
    let t=Track::new(11,false);
    for left in 0..CAR_COUNT{
        for right in 0..CAR_COUNT{
            for lateral in [-11.,-3.03,0.,4.,15.]{
                for closing in [0.1,1.7,5.3,14.87]{
                    let mut a=Car::new(left,0);let mut b=Car::new(right,1);
                    let edge=a.dimensions(&t).0+b.dimensions(&t).0;
                    a.set_pose(&t,290.,1.76,closing+44.);
                    b.set_pose(&t,290.+edge-0.044,0.,44.);
                    a.vel.y=lateral;
                    let (ma,mb)=(a.spec().mass,b.spec().mass);
                    let initial=ma*a.vel+mb*b.vel;
                    let prior=a.vel.distance_squared(b.vel);
                    assert!(contact(&t,&mut a,&mut b));
                    assert!((ma*a.vel+mb*b.vel-initial).length()<0.039);
                    assert!(a.vel.distance_squared(b.vel)<prior+0.0001);
                }
            }
        }
    }
}
impl Car{
    /// Decide in advance while a change of lane is still possible. Past the
    /// nose of the splitter the actual tyre position is the only authority.
    pub(crate) fn split_target(&self,t:&Track,look:f32,steer:Option<f32>)->Option<(f32,f32)>{
        if t.forks.is_empty(){return None}
        let distance=(self.speed()*1.66).clamp(78.,164.);
        let (fork,d)=t.fork_cue(self.s,distance)?;
        let r=t.road(self.s,self.lane);
        let projected=self.lane+self.vel.dot(r.dir().perp())*(d*0.006).clamp(0.,0.43);
        let side=if d<=0.{self.lane.signum()}
        else if let Some(w)=steer{
            let y=projected+w*(d*0.089).clamp(0.,6.9);
            if y.abs()<0.12{-fork.high}else{y.signum()}
        }else if projected.abs()>2.37||d<look+13.{projected.signum()}
        else{
            let style=(self.style+fork.a*0.00061).fract();
            if style>0.21+self.energy*0.46{fork.high}else{-fork.high}
        };
        let bend=t.turn(self.s+look,side);
        let aim=(t.wall*0.46*side+(bend*322.).clamp(-1.51,1.51))*if steer.is_some(){1.}else{0.96};
        let t=((distance-d)/(distance-look*1.24)).clamp(0.,1.);
        let fade=((fork.len()+d)/(look*1.16)).clamp(0.,1.);
        Some((aim,t*t*(3.-2.*t)*fade))
    }
    pub(crate) fn fence_aim(&self,t:&Track,look:f32,y:f32)->f32{
        if let Some(f)=t.fork_at(self.s){
            let margin=2.09*((f.b-self.s.rem_euclid(t.len))/(look*0.73)).clamp(0.,1.);
            if self.lane<0.{y.min(-margin)}else{y.max(margin)}
        }else{y}
    }
}
