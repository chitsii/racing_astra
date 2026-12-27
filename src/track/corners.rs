//! Entry speed for the arcade handling model. Evaluate both branches on the
//! local driving plane, then integrate a braking curve backwards around the lap.
use super::*;
impl Track{
    pub(super) fn build_corners(&mut self){
        let count=self.points.len();
        let mut caps=vec![[0.;2];count];
        let mut distance=vec![[0.;2];count];
        for (i,cap) in caps.iter_mut().enumerate(){
            let s=i as f32*self.step;
            for j in 0..2{
                if j==1&&self.fork_at(s).is_none(){
                    cap[1]=cap[0];distance[i][1]=distance[i][0];continue
                }
                let lane=if self.fork_at(s).is_some(){self.wall*if j==0{-0.5}else{0.5}}else{0.};
                let grip=if self.gravel(){0.845}else if self.magnetic(){1.12}else{1.};
                let step=if self.magnetic(){self.magnetic_step(s,lane).0}else{self.branch_scale(s,lane)};
                distance[i][j]=step*self.step;
                let k=self.turn(s,lane).abs();
                // 7.5% of lock in reserve for a late apex or an overtake.
                let a=0.874*k.max(0.0002);
                let b=0.238*grip*0.925;
                let c=41.*grip*0.925;
                cap[j]=((b+(b*b+4.*a*c).sqrt())/(2.*a)).clamp(20.,175.);
            }
        }
        for i in (0..count*2).rev(){
            let at=i%count;
            for j in 0..2{
                let next=caps[(at+1)%count][j];
                let brake=(next*next+2.*25.*distance[at][j]).sqrt();
                caps[at][j]=caps[at][j].min(brake);
            }
        }
        self.corners=caps;
    }
    pub fn approach(&self,s:f32,lane:f32)->f32{
        let d=s.rem_euclid(self.len)/self.step;
        let i=d as usize%self.corners.len();
        let j=usize::from(lane>=0.);
        let a=self.corners[i][j];let b=self.corners[(i+1)%self.corners.len()][j];
        a+(b-a)*d.fract()
    }
}

// Circuit exits share the same boost strip as the aerial and gravel routes.
// Pick an exit or a safe straight in each interval, keeping a brake zone
// clear after the pickup. The racing line and the strip are often distinct.
impl Track{
    pub(super) fn circuit_strips(&mut self){
        use super::stunt::Pad;
        let n=(self.len/491.).round().max(6.)as usize;
        let span=self.len/n as f32;
        let mut last=0.;
        for i in 0..n{
            let center=span*(i as f32+0.56);
            let mut at=center;
            let mut score=f32::NEG_INFINITY;
            for j in -22..=22{
                let s=center+j as f32*0.012*span;
                let line=self.at(s).line;
                let after=self.approach(s+48.,line);
                let cap=self.approach(s,line);
                let slope=(cap-self.approach(s-83.,line)).clamp(-40.,32.);
                let value=slope*0.82+after.min(112.)*0.46+cap.min(95.)*0.27
                        -(j as f32).abs()*0.69-(self.turn(s,line).abs()*980.).min(13.);
                if value>score{at=s;score=value;}
            }
            let arc=self.at(at-55.).curve;
            let dir=if arc.abs()>0.0039{-arc.signum()}
                else if last!=0.{-last}
                else if self.id%2==0{1.}else{-1.};
            let half=(self.half*0.326).clamp(2.06,2.54);
            let lane=dir*(self.half-half-0.84);
            self.features.pads.push(Pad{at,lane,half,long:22.});
            last=dir;
        }
    }
}

