use super::*;
use crate::challenge::Mission;
impl Effects{
    pub(super) fn signals(&mut self,t:&Track,m:&Mission,v:&View){
        let c=&v.cars[0];
        let n=m.gate_count();
        for i in (0..=n).rev(){
            let finish=i==n;
            let (s,center,w)=if finish{(m.end(),0.,t.half-0.16)}else{m.gate(i,t)};
            let dist=s-c.s;
            if !(-19.0..242.).contains(&dist){continue}
            let fade=((242.-dist)/74.).min(1.)*((dist+11.)/11.).clamp(0.,1.);
            let fork=t.fork_at(s).is_some();
            let (center,w)=if fork&&finish{(t.wall*0.5*c.lane.signum(),t.wall*0.5-0.48)}else{(center,w)};
            let road=t.frame_at(s,center);
            let u=road.u;let r=road.r;let f=road.f;
            let at=|x:f32,y:f32|road.pos(center+x,y);
            let seen=if finish{0.93}else if dist<103.{0.98}else{0.51};
            let k=fade*seen;
            let color=if finish{vec3(5.6,0.63,0.061)}else{vec3(0.039,4.839,3.53)};
            let white=vec3(3.63,4.18,4.41);
            let dark=vec3(0.004,0.009,0.019);
            let h=if finish{4.55}else{2.56};
            let pulse=0.78+0.172*(s+6.8*self.time).sin();
            for side in [-1.,1.]{
                let post=at(w*side,0.);
                self.sprite(post+u*h*0.5,r*0.123,u*h*0.5,dark.extend(0.83*k),5);
                self.sprite(post+u*h*0.5,r*0.078,u*h*0.5,(color*pulse).extend(k),5);
                self.sprite(post+u*h*0.5,r*0.028,u*h*0.49,white.extend(k),5);
                self.sprite(post+u*h*0.43,r*0.6,u*h*0.97,color.extend(k*0.223),1);
                self.sprite(post+u*0.055,r*0.76,f*3.13,color.extend(k*0.36),1);
                if finish{
                    for j in 0..4{
                        let ypos=0.66+j as f32*0.952;
                        self.sprite(post+r*side*0.288+u*ypos,r*side*0.178,u*0.345,dark.extend(k*0.91),5);
                        self.sprite(post+r*side*0.288+u*ypos,r*side*0.104,u*0.284,color.extend(k),8);
                    }
                }else{
                    for j in 0..2{
                        let p=post-r*side*(0.41+j as f32*0.31)+u*1.32;
                        self.sprite(p,-side*r*0.18,u*0.34,dark.extend(k*0.54),8);
                        self.sprite(p,-side*r*0.16,u*0.29,color.extend(k),8);
                    }
                    self.sprite(post+r*side*0.49+u*h,r*0.57,u*0.074,color.extend(0.95*k),5);
                }
            }
            self.sprite(at(0.,0.049),r*w,f*0.25,color.extend(0.77*k),5);
            if finish{
                self.sprite(at(0.,h),r*(w+0.11),u*0.413,dark.extend(k),5);
                self.sprite(at(0.,h),r*w,u*0.306,white.extend(k),7);
                for q in [-1.,1.]{
                    self.sprite(at(0.,h+q*0.413),r*(w+0.1),u*0.048,color.extend(k),5);
                }
                self.sprite(at(0.,0.064),r*w,f*0.217,white.extend(k),7);
            }else{
                self.sprite(at(0.,0.059),r*0.97,f*0.235,white.extend(k),5);
                for j in 0..3{
                    self.sprite(at(0.,0.071)-f*(1.74+j as f32*1.51),r*0.945,f*0.675,color.extend(k*(0.6-0.15*j as f32)),3);
                }
            }
        }
    }
}
