//! The track frame carries all the paint, signs and fragments. A marker
//! behind a crest disappears with its piece of road, even on the ceiling.
use super::*;
use crate::race::breakline::{Gate,Lines,Outcome,HEIGHT,LEAD};
use crate::car::DT;
use glam::Quat;

const HEAT:Vec3=vec3(4.64,0.527,0.041);
const COOL:Vec3=vec3(0.046,2.39,5.25);
const WHITE:Vec3=vec3(2.43,2.82,3.04);
const STEEL:Vec3=vec3(0.047,0.061,0.088);
const BLACK:Vec3=vec3(0.007,0.011,0.022);

impl Effects{
    pub(super) fn breakline(&mut self,g:&Game,v:&View){
        let Some((state,tick))=g.lines()else{return};
        let id=v.focus;
        let t=&g.track;
        let pos=v.cars[id].s;
        let next=state.racers[id].next;
        for n in (next.saturating_sub(1)..=next.saturating_add(1)).rev(){
            let Some(gate)=state.gate(t,n,g.event.laps)else{continue};
            let distance=gate.at-pos;
            if !(-105.0..540.).contains(&distance){continue}
            if gate.armed(){
                let lift=if n+1==state.armed{((tick-state.raised)as f32/24.).clamp(0.,1.)}else{1.};
                self.line_gate(t,gate,distance,1.-(1.-lift).powi(3));
                if gate.broken{self.line_fragments(t,gate,state,n,tick);}
            }
            if distance-LEAD> -13.{self.line_switch(t,gate,distance-LEAD);}
        }
    }

    fn line_switch(&mut self,t:&Track,g:Gate,d:f32){
        let w=t.wall-0.98;
        let fade=((276.-d)/89.).clamp(0.,1.)*((d+12.)/9.).clamp(0.,1.);
        let road=t.frame_at(g.switch(),0.);
        let at=road.pos(0.,0.085);
        self.sprite(at,road.r*w,road.f*2.31,BLACK.extend(fade*0.88),5);
        for y in [-1.93,1.93]{
            self.sprite(at+road.f*y,road.r*w,road.f*0.138,WHITE.extend(fade),17);
        }
        for k in [-1.,1.]{
            let sign=at+road.r*(k*(w-0.28));
            let tint=if g.armed(){if k==g.side{HEAT}else{COOL}}else{WHITE};
            for step in 0..7{
                let x=k*w*(step as f32+0.5)/7.;
                self.sprite(at+road.r*x,road.r*(w/15.8),road.f*1.48,tint.extend(0.82*fade),3);
            }
            self.sprite(sign+road.u*1.56,road.r*0.053,road.u*1.55,tint.extend(fade),5);
            self.sprite(sign+road.u*3.45,road.r*0.62,road.u*0.62,tint.extend(fade),21);
        }
    }

    fn line_gate(&mut self,t:&Track,g:Gate,d:f32,lift:f32){
        let w=t.wall-0.61;
        let half=w*0.5;
        let fade=((423.-d)/123.).clamp(0.,1.)*((d+102.)/36.).clamp(0.,1.);
        let road=t.frame_at(g.at,0.);
        let (u,x,f)=(road.u,road.r,road.f);
        let at=road.pos(0.,0.066);
        for k in [-1.,1.]{
            let hot=k==g.side;
            let color=if hot{HEAT}else{COOL};
            let center=k*half;
            let p=at+x*center;
            let live=fade*(0.2+0.8*lift);
            if hot&&g.broken{
                // An empty rail stays on the ground after a smash. It must
                // not look like a second charging lane or another active wall.
                self.sprite(p,x*half,f*0.54,BLACK.extend(0.77*fade),5);
                for i in -4..=4{
                    self.sprite(p+x*(i as f32*half*0.22),x*0.16,f*0.34,vec4(0.47,0.12,0.044,0.89*fade),5);
                }
                continue
            }
            // Dashed rails, then solid paint on the final approach.
            for j in (0..13).rev(){
                let z=g.at-4.-j as f32*8.;
                let r=t.frame_at(z,center);
                let q=r.pos(center,0.083);
                let a=live*(1.-j as f32/14.).sqrt();
                let pulse=1.-(self.time*1.47+j as f32*0.143).fract();
                let length=if j<5{4.01}else{2.35};
                for side in [-1.,1.]{
                    let edge=q+r.r*(half-0.192)*side;
                    self.sprite(edge,r.r*0.074,r.f*length,color.extend(a*(0.55+0.4*pulse)),5);
                    self.sprite(edge,r.r*0.274,r.f*(length+0.28),color.extend(0.24*a),1);
                }
                if j<5{
                    self.sprite(q,r.r*(half-0.25),r.f*4.02,color.extend(a*if hot{0.085}else{0.132}),5);
                }
                if j==2||j==4||j==7{
                    self.sprite(q,r.r*(half*0.69),r.f*2.89,color.extend(a*0.67),3);
                }
            }
            let marker=(1.+(d-21.).max(0.)*0.0125).min(3.27);
            let alpha=live*((d-6.)/17.).clamp(0.,1.);
            let pole=p+x*((half-0.22)*k);
            self.sprite(pole+u*1.76,x*0.054,u*1.76,color.extend(live),5);
            self.ball(pole+u*3.58,0.616,color.extend(live*0.68));
            self.ball(p+u*3.12,marker*1.76,color.extend(alpha*0.183));
            self.sprite(p+u*(2.72+marker*0.72),x*(marker*0.819),u*(marker*0.819),color.extend(alpha),if hot{20}else{12});
            if hot{
                let h=lift*HEIGHT;
                if h<0.01{continue}
                self.sprite(p,x*half,f*1.48,BLACK.extend(fade*0.68),5);
                let count=(w/2.54).round().clamp(2.,5.)as usize;
                let width=w/count as f32;
                for i in 0..count{
                    let b=at+x*(k*(i as f32+0.5)*width);
                    let a=x*(width*0.49);
                    let end=f*0.347;
                    let q=b+u*(h*0.5);
                    self.sprite(q,a,u*h*0.5,STEEL.extend(fade),5);
                    for side in [-1.,1.]{
                        self.sprite(q+a*side,end,u*h*0.5,STEEL.extend(fade),5);
                    }
                    self.sprite(q-end,a,u*h*0.5,HEAT.extend(fade),19);
                    self.sprite(b+u*h,a,end,STEEL.extend(fade),5);
                    self.sprite(b+u*h-f*0.256,a*0.93,f*0.073,HEAT.extend(fade),5);
                }
                self.sprite(p+u*h-f*0.41,x*half,u*0.178,HEAT.extend(0.48*fade),1);
            }else{
                self.sprite(p,x*half,f*0.77,color.extend(live),17);
                self.sprite(p+u*0.18,x*half,u*0.22,color.extend(0.41*live),1);
                for j in 0..8{
                    let t=(self.time*0.928+j as f32*0.375).fract();
                    let q=p+x*((j as f32-3.5)*half*0.236)+u*(0.1+t*1.64);
                    self.streak(q,q+u*0.36,0.028,color.extend(live*(1.-t)));
                }
            }
        }
    }

    /// An analytic burst survives a replay cut. All plates accelerate back
    /// towards the local road under the same gravity, including on a wall.
    fn line_fragments(&mut self,t:&Track,g:Gate,lines:&Lines,n:u8,tick:i32){
        let Some(r)=lines.racers.iter().find(|r|r.next==n+1&&r.outcome==Outcome::Smash)else{return};
        let a=(tick-r.at)as f32*DT;
        if !(0.0..1.12).contains(&a){return}
        let road=t.frame_at(g.at,0.);
        let hit=r.offset as f32*0.125;
        let (u,x,f)=(road.u,road.r,road.f);
        let flash=(1.-a/0.256).max(0.);
        let c=road.pos(hit,0.47);
        self.ball(c+f*(a*26.),2.84,HEAT.extend(0.87*flash));
        let radius=1.24+9.*(1.-flash);
        self.sprite(c-u*0.31,x*radius,f*radius,HEAT.extend(flash*0.91),18);
        for id in 0..87{
            let p=(id*23+n as usize*7)%89;
            let q=((id*53+17)%89)as f32/89.;
            let y=((id*31+4)%89)as f32/89.;
            let start=g.side*(0.38+(t.wall-0.86)*p as f32/89.);
            let delta=start-hit;
            let kick=1./(1.+0.36*delta.abs());
            let h=0.14+0.87*y+(3.6+q*9.5)*a-14.7*a*a;
            let along=(5.+(11.+y*43.)*kick)*a;
            let z=start+a*(delta.signum()*(4.+q*9.)+y*5.-2.5);
            if h<0.||z.abs()>t.wall+1.8{continue}
            let point=t.frame_at(g.at+along,z).pos(z,h);
            let tint=if id%3==0{HEAT}else{STEEL};
            let w=(0.082+y*0.161)*(1.-a*0.65);
            if id<39{
                let turn=Quat::from_axis_angle(f,a*(q*26.-13.))*Quat::from_axis_angle(x,a*(y*31.-15.));
                let axis=turn*x*w;
                let top=turn*u*(w*0.76);
                self.sprite(point,axis,top,tint.extend(0.96),5);
                self.sprite(point+top,axis,turn*f*0.038,WHITE.extend(0.79),5);
            }else{
                let vec=(f*(0.64+0.71*kick)+u*(0.35-a)+x*delta*0.14)*(1.+y);
                self.streak(point-vec,point,0.042,vec4(6.7,2.44,0.31,1.-a));
            }
        }
    }
}
