//! Road-relative contact, fuel and landing cues, drawn in the same depth
//! pass as the tyre spray. Never paint a road target through a bridge.
use super::*;
use crate::car::action::Clash;

impl Effects{
    pub(super) fn action(&mut self,g:&Game,view:&View,id:usize,occlusion:f32){
        let t=&g.track;
        let c=&view.cars[id];let me=&view.cars[view.focus];
        let player=id==view.focus;
        if !player&&t.apart(c.s,c.lane,me.s,me.lane){return;}
        let (p,f,u,r)=camera::driver_basis(t,c);
        let dist=p.distance(self.eye);
        if dist>89.{return;}
        let road=t.frame_at(c.s,c.lane);
        let ground=road.pos(c.lane,if t.gravel(){0.097}else{0.059});
        let strength=((84.-dist)/47.).clamp(0.,1.);
        let onboard=player&&view.p.lens[3]>=2.;
        let active=g.battle_cues();
        if c.act.hop&&c.arc.height>0.019{
            let height=(c.arc.height/3.).clamp(0.,1.);
            let warn=if player{vec3(0.07,1.78,3.65)}else if c.act.spin!=0||c.act.guard>0{vec3(0.55,0.76,0.86)}else{vec3(4.8,0.493,0.045)};
            let near=((30.-t.delta(c.s,me.s).abs())/14.).clamp(0.,1.);
            // The road contact patch stays directly beneath the hull, even
            // through a banked turn. The brackets contract as it comes down.
            let alpha=(0.63+0.29*height)*strength;
            let bright=if active&&c.act.spin==0{(0.52+0.58*near)*height.sqrt()}else{0.};
            let col=(warn*bright).extend(alpha);
            self.sprite(ground,road.r*(1.71+0.66*height),road.f*(3.04+0.48*height),col,16);
            if !onboard&&c.act.spin==0&&occlusion<0.18&&c.act.thrust{
                let lift=(c.arc.vz/12.).clamp(0.,1.);
                let mid=(height*2.4).min(1.);
                let scale=(0.24+0.78*lift)*mid*strength;
                for side in [-1.,1.]{
                    let shoe=p-f*0.76+r*side*0.65+u*0.183;
                    let flame=shoe-u*(0.41+lift*0.81)-f*0.45;
                    let color=vec3(0.051,1.96,5.78);
                    self.streak(flame,shoe,0.29,color.extend(scale));
                    self.ball(shoe,0.431,color.extend(0.74*scale));
                }
            }
        }
        if !player&&active&&c.act.spin==0&&occlusion<0.14&&dist<67.{
            let (h,d)=super::rush::TAIL[c.model];
            let back=p-f*(d+0.084)+u*(h-0.049);
            let approach=(f.dot(p-self.eye)/dist.max(0.1)*1.39).clamp(0.,1.);
            let fade=((66.-dist)/27.).clamp(0.,1.)*approach;
            // Two short cyan bars, one amber bar, or no light. The shape
            // remains readable without discriminating warm and cool colours.
            let bars=c.fuel_bars();
            if fade>0.&&bars>0{
                let tint=crate::mesh::linear(c.fuel_color());
                let gain=(1.+(dist-9.).max(0.)*0.017).min(1.55);
                for i in 0..bars{
                    let offset=i as f32-0.5*(bars-1)as f32;
                    let pt=back+r*(0.39*offset*gain);
                    self.sprite(pt,r*0.152*gain,u*0.05*gain,(tint*2.43).extend(fade),17);
                    self.sprite(pt,r*0.29*gain,u*0.133*gain,tint.extend(fade*0.35),1);
                }
            }
        }
        if c.act.flash>94&&c.act.clash.scored(){
            let tick=(137-c.act.flash.min(137))as f32;
            let phase=(tick/39.).min(1.);
            let color=if c.act.clash==Clash::Upper{vec3(0.049,2.18,5.97)}else{vec3(5.15,0.68,0.051)};
            let air=if c.act.clash==Clash::Upper{0.77+phase*4.1}else{0.07};
            let q=ground+road.u*air-road.f*(phase*3.33);
            let radius=1.31+4.87*(1.-(1.-phase).powi(2));
            self.sprite(q,road.r*radius,road.f*radius,color.extend((1.-phase).powi(2)*strength),18);
        }
        if c.act.spin>0&&!onboard{
            let flash=c.act.spin as f32*0.071;
            let glow=vec3(4.11,0.416,0.027);
            for dir in [-1.,1.]{
                let center=p+r*dir*0.91+u*0.28-f*0.6;
                self.streak(center+f*0.94,center-f*1.6,0.029,glow.extend(0.64*flash.min(1.)));
            }
        }
    }
}
