//! World-space jets, lamp trails, magnetic ground lighting and air gates.
use super::*;
use std::f32::consts::TAU;

#[derive(Clone,Copy)]
pub(super) struct Trace{
    at:f32,point:[Vec3;2],strength:f32,up:Vec3,tips:[Vec3;2],open:f32,
}
pub(super) const TAIL:[(f32,f32);6]=[(0.674,2.14),(0.718,2.23),(0.655,2.27),(0.746,2.09),(0.574,2.48),(0.598,2.31)];
impl Effects{
    pub(super) fn stunt_particles(&mut self,t:&Track,i:usize,c:&Car,old:&Car,near:f32,ticks:usize){
        let (p,f,u,r)=camera::driver_basis(t,c);
        let (h,d)=TAIL[c.model];
        let v=c.speed();
        let path=&mut self.paths[i];
        let induction=t.induction(c.s);
        let push=c.nitro().max(induction*0.64);
        let airborne=if c.flying(){if c.arc.trick!=0{1.}else{0.49}}else{0.};
        let strength=(near*push.max(airborne)*((v-18.)/53.).clamp(0.,1.)).min(1.);
        let core=p+u*(h+(0.277-h)*induction)-f*((d+0.057)*(1.-induction)+(c.spec().base*0.5+0.37)*induction);
        let radius=0.641+0.511*induction;
        let open=c.wing_open(t);
        let tips=if open>0.015{
            let body=camera::transforms(t,c).1;
            [-1.,1.].map(|side|{
                let m=body*camera::wing_mount(side,open);
                m.transform_point3(vec3(-1.23,0.735,3.196*side))
            })
        }else{[core;2]};
        let trace=Trace{at:self.time,point:[core-r*radius,core+r*radius],up:u,strength,tips,open};
        while path.front().is_some_and(|a|self.time-a.at>if t.wings(){0.419}else{0.201})||path.len()>63{path.pop_front();}
        if strength>0.012||!path.is_empty(){
            if path.back().is_some_and(|a|a.point[0].distance_squared(trace.point[0])>25.*25.||self.time-a.at>0.138){path.clear();}
            if path.back().is_none_or(|a|self.time-a.at>0.0064){path.push_back(trace);}
        }
        if self.particles.len()>4820||near<0.27{return}
        let (p,f,u,r)=camera::basis(t,c);
        let vel=camera::velocity(t,c);
        let tier=c.drift.tier();
        if tier>0{
            let tint=drift_light(tier);
            let burst=if tier>old.drift.tier(){31}else{0};
            let count=(ticks*(1+tier as usize)+burst)as f32*near;
            let side=vel.dot(r).clamp(-8.,8.);
            let mag=t.induction(c.s);
            for j in 0..count as usize{
                let z=if j%2==0{-1.}else{1.};
                let origin=p-f*c.spec().base*0.49+r*(z*(0.91+0.27*mag))+u*(0.038+mag*0.07);
                let spot=origin+r*(0.163*(self.rand()-0.5))-vel*crate::car::DT*self.rand();
                let v=vel*(0.16+0.52*self.rand())-r*(side*(0.06+self.rand()*0.16)-z*self.rand()*2.84)
                    +u*(1.14+self.rand()*3.17);
                let life=0.116+self.rand()*0.29;
                let scale=0.007+self.rand()*0.012;
                self.particles.push(Particle{p:spot,v,tint,life,age:0.,scale,kind:0,ground:p,normal:u});
            }
        }
        if c.arc.hoop_hits()>old.arc.hoop_hits()&&c.flying(){
            for k in 0..129{
                let a=(k as f32+self.rand())*TAU/129.;
                let s=r*a.cos()+u*a.sin();
                let place=p+u*0.77+s*(1.05+self.rand()*2.4)+f*(self.rand()-0.5)*2.;
                let v=vel*(0.81+self.rand()*0.26)+s*(4.+self.rand()*13.);
                let life=0.14+self.rand()*0.48;
                let tint=if k%2==0{vec3(3.,13.,19.)}else{vec3(27.,11.,0.33)};
                let scale=0.006+0.025*self.rand();
                self.particles.push(Particle{p:place,v,tint,life,age:0.,scale,kind:0,ground:p-u*20.,normal:u});
            }
        }
        if c.arc.pad>old.arc.pad+0.23&&c.arc.land<1.85{
            for k in 0..54{
                let side=if k%2==0{1.}else{-1.};
                let place=p+r*side*(1.+1.3*self.rand())+u*0.16+f*(self.rand()*3.-1.);
                let v=vel*(0.64+self.rand()*0.38)+r*side*(0.7+self.rand()*4.8)+u*(1.5+5.5*self.rand());
                let life=0.12+self.rand()*0.32;
                let tint=if k%4==0{vec3(15.,13.,9.)}else{vec3(0.2,6.,18.)};
                self.particles.push(Particle{p:place,v,tint,life,age:0.,scale:0.021,kind:0,ground:p,normal:u});
            }
        }
        let water=t.water(c.s);
        if !c.flying()&&ticks>0&&water>0.05&&v>7.{
            let n=(water*ticks as f32*near*11.)as usize;
            for k in 0..n{
                let side=if k%2==0{1.}else{-1.};
                let wheel=if k%3==0{-1.}else{1.};
                let place=p+f*(wheel*c.spec().base*0.5-0.14)+u*0.098+r*(side*0.84);
                let strength=(v/42.).min(1.38);
                let v=vel*(0.31+0.48*self.rand())+(r*side*(3.+self.rand()*11.)+u*(2.+self.rand()*8.))*strength;
                let life=0.16+self.rand()*0.63;
                let tint=Vec3::splat(0.7+self.rand()*1.8)*vec3(0.55,0.77,1.);
                let scale=0.004+0.016*self.rand();
                self.particles.push(Particle{p:place,v,tint,life,age:0.,scale,kind:0,ground:p,normal:u});
            }
        }
    }

    pub(super) fn light_trails(&mut self,i:usize,c:&Car,t:&Track,focus:bool,motion:f32){
        let (p,f,u,r)=camera::driver_basis(t,c);
        if p.distance_squared(self.eye)>9600.{return}
        let induction=t.induction(c.s);
        let magnetic=induction>0.016;
        let power=c.nitro();
        if !c.flying()&&(magnetic||power>0.03||c.arc.land>1.7){
            let road=t.frame_at(c.s,c.lane);
            let glow=if c.arc.overdrive{vec3(0.11,1.25,3.7)}else if magnetic{vec3(0.044,0.59,2.8)}else{vec3(0.14,0.49,1.35)};
            let brightness=power*0.86+induction*0.54;
            let under=road.pos(c.lane,0.039);
            if magnetic{
                self.sprite(under,f*3.7,r*2.05,glow.extend(brightness*0.48*induction),1);
                for s in [-1.,1.]{
                    let point=p+r*(0.88*s)+u*0.118;
                    self.sprite(point,f*1.95,u*0.29,glow.extend(0.45*induction),1);
                    self.sprite(under+r*(1.03*s),f*2.9,r*0.66,glow.extend(0.58*induction),1);
                    let side=s*(0.86+0.298*induction*(2.-induction));
                    let pulse=induction*(0.73+0.13*power+0.09*(self.time*43.+s).sin());
                    let glow=vec3(0.061,1.93,6.02);
                    for end in [-1.,1.]{
                        let center=under+road.f*(end*c.spec().base*0.5)+road.r*side;
                        self.sprite(center,road.f*0.79,road.r*0.62,glow.extend(0.91*pulse),1);
                        self.sprite(center,road.f*(0.361+0.05*pulse),road.r*(0.361+0.05*pulse),glow.extend(0.39*pulse),11);
                        let emitter=center+road.u*(0.14+0.208*induction);
                        let axis=(self.eye-emitter).cross(road.u).normalize_or_zero();
                        self.sprite(emitter-road.u*0.12,axis*0.424,road.u*0.321,glow.extend(0.338*pulse),1);
                    }
                }
            }
            if power>0.05{
                self.sprite(under-f*2.37,f*2.3,r*1.62,glow.extend(power*0.55),1);
            }
            let ring=(2.-c.arc.land)*4.;
            if ring<1.&&c.arc.turns>0{
                self.sprite(under,road.f*(1.8+ring*2.),road.r*(1.+ring*4.),vec4(0.48,1.2,2.,(1.-ring)*0.62),11);
            }
        }
        let surge=c.arc.sky_burst();
        if surge>0.{
            let color=vec3(1.87,1.134,0.139);
            let phase=(2.-c.arc.land)*1.71;
            if phase<1.{
                let road=t.frame_at(c.s,c.lane);
                let sheet=road.pos(c.lane,0.074);
                self.sprite(sheet,road.f*(3.5+4.*phase),road.r*(1.94+phase*9.3),color.extend(1.27*(1.-phase)),11);
            }
            for s in [-1.,1.]{
                let a=p+r*(s*1.042)-f*1.961+u*0.321;
                self.streak(a-f*(3.7*surge),a,0.245,color.extend(0.88*surge));
                self.ball(a,0.773,color.extend(0.72*surge));
            }
        }
        if c.drift.tier()>0&&!c.flying(){
            let hue=drift_light(c.drift.tier());
            for s in [-1.,1.]{
                let center=p+r*(0.87+0.31*induction)*s-f*(c.spec().base*0.5);
                self.ball(center+u*0.18,0.61,hue.extend(0.092));
                self.sprite(center+u*0.07,f*1.54,r*0.873,hue.extend(0.164),1);
            }
        }
        if t.wings(){
            let open=c.wing_open(t);
            if open>0.05{
                let body=camera::transforms(t,c).1;
                let jet=open*(0.52+0.15*c.gas+0.33*power);
                for side in [-1.,1.]{
                    let m=body*camera::wing_mount(side,open);
                    let p=m.transform_point3(vec3(-1.332,0.039,side*1.22));
                    let f=m.x_axis.truncate().normalize();
                    let pulse=0.17*(self.time*143.+side).sin();
                    let tail=p-f*(1.36+0.85*power+pulse)*jet;
                    let wing=(tail-p).cross(self.eye-p).normalize_or_zero()*0.261;
                    let rgb=if c.arc.overdrive{vec3(0.8,11.,19.)}else{vec3(0.41,5.,15.)};
                    self.ball(p-f*0.093,0.44*jet,rgb.extend(0.29*jet));
                    self.quad([tail-wing*0.5,p-wing,p+wing,tail+wing*0.5],rgb.extend(0.81*jet),10);
                    self.streak(tail,p,0.381,rgb.extend(0.11*jet));
                    let tip=m.transform_point3(vec3(-1.23,0.735,3.196*side));
                    self.ball(tip,0.176,vec4(0.52,3.,6.,0.68*jet));
                }
            }
            self.condensation(i,focus,motion);
        }
        if motion<=0.||self.paths[i].len()<2{return}
        let dodge=c.act.evade.trail();
        let ttl=if dodge>0.{if focus{0.118}else{0.198}}else if focus{if c.flying(){0.124}else{0.079}}else{0.143};
        let mint=vec3(0.06,3.66,2.27);
        let color=if dodge>0.{mint}else if magnetic{vec3(0.32,3.51,8.4)}else if c.flying(){vec3(3.93,1.62,0.11)}else{vec3(5.31,0.118,0.016)};
        for k in (1..self.paths[i].len()).rev(){
            let a=self.paths[i][k-1];let b=self.paths[i][k];
            let e=(self.time-b.at)/ttl;
            if e>=1.{break}
            let power=(1.-e).powi(2)*(a.strength+b.strength)*0.5*motion.min(1.);
            if dodge>0.01{
                // Trace the actual recent rear-axle positions. Interpolation
                // keeps the two silhouettes at the same age at any frame rate.
                for step in [0.272,0.607]{
                    let mark=self.time-step*ttl;
                    if mark<a.at||mark>=b.at{continue}
                    let part=(mark-a.at)/(b.at-a.at).max(0.0001);
                    let [l,r]=[0,1].map(|q|a.point[q].lerp(b.point[q],part));
                    let up=a.up.lerp(b.up,part);
                    let mid=(l+r)*0.5;
                    if (mid-self.eye).dot(self.forward)<1.76{continue}
                    let width=(r-l)*0.5;
                    let strength=(1.-step)*motion.min(1.)*dodge;
                    for sign in [-1.,1.]{
                        let edge=mid+width*sign*1.46;
                        let roof=mid+width*sign*0.92+up*0.47;
                        self.streak(edge-up*0.34,edge,0.042,mint.extend(0.58*strength));
                        self.streak(edge,roof,0.036,mint.extend(0.47*strength));
                        self.sprite(mid+width*sign,width*0.397,up*0.063,mint.extend(0.67*strength),17);
                    }
                    self.sprite(mid+up*0.47,width*0.91,up*0.027,mint.extend(0.37*strength),17);
                }
            }
            if power<0.004{continue}
            for s in 0..2{
                let m=a.point[s];let n=b.point[s];
                if (m-self.eye).dot(self.forward)<1.24||(n-self.eye).dot(self.forward)<1.24{continue}
                let energy=power*((m-self.eye).length()*0.48-0.46).clamp(0.,1.);
                let dx=0.039+0.013*(1.-e);
                for (w,a1) in [(dx,0.72),(dx*3.81,0.088)]{
                    let aa=a.up*w;let bb=b.up*w;
                    self.quad([m-aa,n-bb,n+bb,m+aa],color.extend(energy*a1),9);
                }
            }
        }
    }
}

impl Effects{
    // Ribbon edges derive from the local secant at each sample so adjacent
    // segments share endpoints as the wing tip rolls around the fuselage.
    fn condensation(&mut self,i:usize,focus:bool,motion:f32){
        let len=self.paths[i].len();
        if len<2||motion<=0.001{return}
        for side in 0..2{
            let mut last=None;
            for k in (0..len).rev(){
                let item=self.paths[i][k];
                let age=(self.time-item.at)/if focus{0.296}else{0.415};
                if age>=1.{break}
                let p=item.tips[side];
                let dir=p-self.eye;
                if item.open<0.27||dir.dot(self.forward)<1.46{last=None;continue}
                let v=self.paths[i][(k+1).min(len-1)].tips[side]-self.paths[i][k.saturating_sub(1)].tips[side];
                let mut normal=v.cross(dir).normalize_or_zero()*(0.061+0.241*age);
                if let Some((n,prev))=last{
                    if normal.dot(prev)<0.{normal= -normal;}
                    let intensity=(1.-age).powi(2)*item.open*item.open*motion.min(1.)*if focus{0.8}else{1.};
                    let rgb=vec3(0.27,1.23,2.17).lerp(vec3(0.71,0.78,0.91),age);
                    let energy=(0.57+item.strength*0.44)*intensity;
                    self.quad([p-normal,n-prev,n+prev,p+normal],rgb.extend(energy),9);
                    let x=normal*3.21;let y=prev*3.21;
                    self.quad([p-x,n-y,n+y,p+x],rgb.extend(0.13*energy),9);
                }
                last=Some((p,normal));
            }
        }
    }
}

fn drift_light(tier:u8)->Vec3{
    match tier{1=>vec3(0.18,3.46,12.1),2=>vec3(0.14,8.21,4.07),_=>vec3(15.1,6.85,0.086)}
}
