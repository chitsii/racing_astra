//! World anchored, replayable volcanic flares and drifting embers. The life
//! of a particle is evaluated analytically, including at arbitrary replay seeks.
use super::*;
fn jitter(x:u32)->f32{
    let mut z=x.wrapping_mul(747796405).wrapping_add(2891336453);
    z=((z>>((z>>28)+4))^z).wrapping_mul(277803737);
    ((z>>22)^z)as f32/4294967296.
}
impl Effects{
    pub(super) fn volcanic_debris(&mut self,t:&Track,c:&Car,sun:f32){
        let day=((sun+3.)/13.).clamp(0.,1.);
        let mut vents=crate::world::chimneys(t);
        vents.sort_by(|a,b|b.distance_squared(self.eye).total_cmp(&a.distance_squared(self.eye)));
        for chimney in vents{
            let delta=chimney-self.eye;
            if delta.dot(self.forward)< -83.||delta.length()>1650.{continue}
            let fade=(1.96-delta.length()*0.00122).clamp(0.,1.);
            let seed=chimney.x*0.76129;
            let vapour=vec3(0.094,0.14,0.21).lerp(vec3(1.18,1.29,1.45),day);
            for i in (0..40).rev(){
                let age=((self.time*0.034+seed)+i as f32/40.).fract();
                let swirl=seed+i as f32*0.26;
                let p=chimney+vec3(211.*age*age+age*15.*swirl.sin(),age*210.,age*(13.*swirl.cos()-19.));
                let width=23.+age*66.;
                self.sprite(p,self.right*width,self.up*width*0.97,vapour.extend(fade*0.259*(1.-age).powf(1.671)),2);
            }
        }
        let n=(t.len/22.).round()as i32;
        let size=t.len/n as f32;
        let base=(c.s/size).floor()as i32;
        for k in base-4..base+13{
            let cell=k.rem_euclid(n);
            let s=cell as f32*size;
            let road=t.frame(s);
            if (road.p-self.eye).dot(self.forward)< -63.{continue}
            for sign in [-1.,1.]{
                let hot=crate::world::vent_radiance(t,s,sign);
                if hot<0.091{continue}
                let source=road.pos(sign*(t.wall+5.3),0.42);
                let ray=source-self.eye;
                let l=ray.length();
                let fade=1.-((l-116.)/127.).clamp(0.,1.);
                if fade<0.01||ray.dot(self.forward)< -42.{continue}
                let seed=cell as u32*617+if sign>0.{2239}else{1};
                let surge=(self.time*1.13+jitter(seed)*13.66).sin().max(0.).powi(6);
                let strength=hot*fade;
                let glare=source+Vec3::Y*4.4;
                self.ball(glare,12.+surge*4.,vec4(1.,0.137,0.01,0.174*strength));
                if hot>0.306{self.ball(source+Vec3::Y*2.,3.,vec4(2.,0.157,0.024,strength*0.239));}
                let num=if l<134.{111}else{56};
                for i in 0..num{
                    let a=seed+i*1229;
                    let dx=jitter(a+3);
                    let u=jitter(a+4);
                    let w=jitter(a+5);
                    let ember=i%3!=0;
                    let duration=if ember{1.7+u*3.7}else{1.7+w*1.94};
                    let phase=(self.time/duration+dx).fract();
                    let step=phase*duration;
                    let birth=source+road.f*((jitter(a+6)-0.5)*23.)+road.r*sign*(4.6*w)+Vec3::Y*(u*2.-1.72);
                    let h=if ember{4.2+5.8*w}else{8.+11.*u+10.*surge};
                    let swirl=step*1.8+dx*7.;
                    let drift=road.r*(if ember{-(0.63+3.46*u)*sign}else{sign*(dx*5.-2.)})+road.f*(w*4.-1.66);
                    let gravity=if ember{0.74}else{5.57};
                    let p=birth+drift*step+Vec3::Y*(h-gravity*step)*step+road.f*(swirl.sin()*0.51);
                    if (p-self.eye).dot(self.forward)<2.44||p.y<road.p.y-2.{continue}
                    let velocity=drift+Vec3::Y*(h-2.*gravity*step)+road.f*(swirl.cos()*0.91);
                    let rad=(0.012+0.032*u*u)*(if ember{0.67}else{1.39})*(0.91+0.0036*l);
                    let tail=p-velocity*if ember{0.021}else{0.041};
                    let envelope=(phase*(1.-phase)*7.).min(1.);
                    let glow=envelope*(0.49+0.91*dx)*strength;
                    let color=vec3(16.8,1.41+4.*u,0.066+w*0.31);
                    self.streak(tail,p,rad,color.extend(glow));
                    self.ball(p,rad*6.,color.extend(glow*0.098));
                }
            }
        }
    }
}
