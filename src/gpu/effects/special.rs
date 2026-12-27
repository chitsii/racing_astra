use super::*;
use crate::race::{Rule,special::{Cell,GATES}};

impl Effects{
    pub(super) fn pickups(&mut self,g:&Game,v:&View){
        let t=&g.track;
        let c=&v.cars[v.focus];
        let pos=c.s;
        let live=!g.is_replay()||g.attempt().is_some();
        let field=g.driving_field();
        let s=&field.special;
        if live&&field.finished(v.focus){return}
        match g.event.rule{
            Rule::Circuit=>(),
            Rule::Breakline=>self.breakline(g,v),
            Rule::Rush=>{
                let end=t.cells()*g.event.laps as u16;
                let start=if live{s.charges[v.focus].next}
                    else{((pos/t.len*t.cells() as f32)as u16).saturating_sub(1)};
                let double=live&&s.charges[v.focus].chain==2;
                for i in (start..(start+4).min(end)).rev(){
                    let Some(cell)=t.cell(i)else{continue};
                    let d=cell.s-pos;
                    if !(-3.0..287.).contains(&d){continue}
                    let k=((287.-d)/82.).min(1.)*((d+3.)/6.).clamp(0.,1.);
                    self.energy_cell(t,cell,cell.side,k,double,d);
                    if cell.twin{self.energy_cell(t,cell,-cell.side,k,double,d);}
                }
            },
            Rule::Knockout=>{
                for round in 0..crate::race::Cuts::ROUNDS{
                    let at=t.cut_at(round,g.event.laps);
                    let d=at-pos;
                    if !(-6. ..332.).contains(&d){continue}
                    self.duel_gate(t,at,d,false,true);
                    break
                }
            },
            Rule::Battle=>{
                let start=if live{s.passed}else{0};
                for gidx in start..g.event.laps as u8*GATES{
                    let at=t.battle_gate(gidx);
                    let d=at-pos;
                    if d< -6.{continue}
                    if d>332.{break}
                    let finish=(gidx+1).is_multiple_of(GATES);
                    self.duel_gate(t,at,d,finish,false);
                }
            }
        }
    }
    fn energy_cell(&mut self,t:&Track,cell:Cell,lane:f32,k:f32,gold:bool,d:f32){
        let col=if gold{vec3(7.5,2.86,0.13)}else{vec3(0.032,2.27,6.87)};
        let white=vec3(3.6,4.4,5.4);
        let r=t.frame_at(cell.s,lane);
        let u=r.u;
        let p=r.pos(lane,0.072);
        let size=cell.radius;
        let phase=self.time*6.4;
        let k2=k*(0.86+0.14*phase.sin());
        // Conform each stripe to the bank and pitch, including the loop apex.
        for i in 0..4{
            let tail=t.frame_at(cell.s-1.-2.55*i as f32,lane);
            let strength=(1.-i as f32*0.183)*k;
            let center=tail.pos(lane,0.093);
            self.sprite(center,tail.r*size,tail.f*1.08,col.extend(0.93*strength),3);
            for side in [-1.,1.]{
                let edge=center+side*size*tail.r;
                self.sprite(edge,tail.r*0.068,tail.f*1.09,white.extend(strength),5);
                self.sprite(edge,tail.r*0.43,tail.f*1.24,col.extend(0.44*strength),1);
            }
        }
        self.sprite(p,r.r*size,r.f*0.146,white.extend(k),5);
        for side in [-1.,1.]{
            let edge=p+r.r*(size*side);
            self.sprite(edge+u*0.89,r.r*0.064,u*0.91,col.extend(0.94*k2),5);
            self.sprite(edge+u*0.69,r.r*0.46,u*1.45,col.extend(0.3*k2),1);
            self.sprite(edge+u*1.76,r.r*0.095,u*0.14,white.extend(k),5);
            self.ball(edge,0.96,col.extend(k*0.42));
        }
        let center=p+u*(1.46+0.138*phase.sin());
        let fade=((d-2.)/7.).clamp(0.,1.)*k;
        let leeway=(1.+(d-29.).max(0.)*0.0085).min(2.38);
        self.ball(center,1.75*leeway,col.extend(0.27*fade));
        self.sprite(center,r.r*0.746*leeway,u*0.75*leeway,col.extend(fade),12);
        for i in -2..3{
            let q=(self.time*1.22+i as f32*0.39).rem_euclid(1.);
            let x=(i as f32*0.92+0.26*phase.cos())*0.74;
            self.streak(p+r.r*x+u*(q*2.),p+r.r*x+u*(q*2.+0.28),0.022,col.extend((1.-q)*fade*0.81));
        }
    }
    fn duel_gate(&mut self,t:&Track,at:f32,d:f32,finish:bool,cut:bool){
        if t.fork_at(at).is_some(){
            for lane in [-t.wall*0.5,t.wall*0.5]{self.half_gate(t,at,d,finish,cut,lane);}
        }else{self.half_gate(t,at,d,finish,cut,0.)}
    }
    fn half_gate(&mut self,t:&Track,at:f32,d:f32,finish:bool,cut:bool,lane:f32){
        let fade=((d+6.)/6.).clamp(0.,1.)*((332.-d)/103.).min(1.);
        let r=t.frame_at(at,lane);
        let u=r.u;
        let x=r.r;
        let v=r.f;
        let pos=r.pos(lane,0.071);
        let color=if cut{vec3(7.639,0.079,0.011)}else if finish{vec3(5.74,2.76,0.11)}else{vec3(4.54,0.303,0.101)};
        let white=vec3(3.91,4.17,4.23);
        let navy=vec3(0.009,0.016,0.035);
        let w=if lane==0.{t.half-0.18}else{t.wall*0.5-0.48};
        let high=if finish{4.1}else{5.05};
        for side in [-1.,1.]{
            let post=pos+side*x*w;
            let middle=post+u*high*0.5;
            self.sprite(middle,x*0.31,u*high*0.5,navy.extend(0.89*fade),5);
            self.sprite(middle,x*0.18,u*high*0.5,color.extend(0.94*fade),5);
            self.sprite(middle-x*0.14*side,x*0.036,u*high*0.5,white.extend(fade),5);
            self.sprite(middle,x*1.8,u*high*0.8,color.extend(0.21*fade),1);
            self.sprite(post,x*1.71,v*5.71,color.extend(0.32*fade),1);
            for j in 0..3{
                let z=((self.time*2.1-j as f32*0.28).rem_euclid(1.)*1.3).min(1.);
                let p=post+u*(high*0.65)-x*side*(0.86+j as f32*0.69);
                self.sprite(p,-x*side*0.488,u*0.84,navy.extend(0.91*fade),8);
                self.sprite(p,-x*side*0.399,u*0.74,color.extend((0.6+0.4*z)*fade),8);
            }
        }
        self.sprite(pos,x*w,v*0.42,white.extend(fade),7);
        let cap=pos+u*high;
        self.sprite(cap,x*w,u*0.23,navy.extend(fade),5);
        self.sprite(cap,x*w,u*0.141,color.extend(fade),5);
        self.sprite(cap,x*w,u*1.62,color.extend(0.13*fade),1);
        for side in [-1.,1.]{
            self.sprite(cap+side*x*w*0.55,x*(w*0.45),u*0.14,white.extend(fade),7);
        }
        if cut{
            let hue=vec3(5.21,0.11,0.044);
            self.sprite(cap,x*1.16,u*0.91,navy.extend(0.94*fade),5);
            for side in [-1.,1.]{
                self.sprite(cap,(x+side*u)*0.563,(u-side*x)*0.134,hue.extend(fade),5);
                self.sprite(cap,(x+side*u)*0.617,(u-side*x)*0.049,white.extend(fade),5);
            }
            for j in 1..=5{
                let fade=fade*(1.-j as f32*0.16);
                self.sprite(pos-v*j as f32*1.34,x*w,v*0.151,color.extend(0.427*fade),5);
            }
            return
        }
        // Back-lit +1 / +2, readable even on a short straight.
        self.sprite(cap,x*1.24,u*0.68,navy.extend(0.98*fade),5);
        for s in [-1.,1.]{
            self.sprite(cap+s*u*0.68,x*1.24,u*0.047,color.extend(fade),5);
        }
        self.sprite(cap-x*0.48,x*0.313,u*0.089,color.extend(fade),5);
        self.sprite(cap-x*0.48,x*0.09,u*0.305,color.extend(fade),5);
        if finish{
            for i in -1..2{
                self.sprite(cap+x*0.42+u*i as f32*0.412,x*0.331,u*0.081,white.extend(fade),5);
            }
            for side in [-1.,1.]{
                self.sprite(cap+x*(0.42+0.246*side)+u*(0.2*side),x*0.085,u*0.207,white.extend(fade),5);
            }
        }else{
            self.sprite(cap+x*0.39,x*0.108,u*0.443,white.extend(fade),5);
            self.sprite(cap+x*0.26+u*0.37,x*0.137,u*0.075,white.extend(fade),5);
        }
    }
}
