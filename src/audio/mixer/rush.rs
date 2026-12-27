//! Moving surfaces, launch transients, and spatial cues. A seek or rollback
//! must not retrigger a cluster of one-shots.
use super::*;
use crate::{car::Car,track::Track};
const NITRO:usize=23;
const THUMP:usize=24;
const SWEEP:usize=25;
const RING:usize=26;
const GRAVEL:usize=27;
const SPLASH:usize=28;
const RAIL:usize=29;
#[derive(Clone,Copy,Default)]
pub(in crate::audio) struct TrackMix{
    pub(super) time:f32,listener:usize,track:usize,
    hop:bool,battle:bool,award:u8,
    ignition:bool,pad:f32,full:bool,leap:f32,thump:f32,air:f32,hoop:u8,
    roll:f32,sway:f32,dirt:f32,water:f32,rail:f32,speed:f32,turns:u8,deployed:f32,ready:bool,breakaway:f32,stage:u8,exit:f32,
}
impl TrackMix{
    pub(in crate::audio) fn new(c:&Car,t:&Track,time:f32,listener:usize)->Self{
        let speed=(c.speed()/83.).min(1.3);
        let q=c.arc;
        let dirt=if t.gravel()&&!q.flight(){(speed*2.2).min(1.)*(0.66+0.5*c.skid)}else{0.};
        let water=if dirt>0.{t.water(c.s)}else{0.};
        let deployed=t.induction(c.s);
        let rail=if deployed>0.001{(0.361+(1.-t.frame_at(c.s,c.lane).u.y)*0.331)*deployed}else{0.};
        let spin=q.trick.signum()as f32;
        Self{
            hop:c.act.hop,battle:c.act.flash>=102,award:c.drift.awarded,
            time,track:t.id,listener,speed,rail,deployed,ready:q.draft_clock>=1.,breakaway:q.slingshot,stage:c.drift.tier(),exit:c.drift.release,dirt:dirt*(1.-water*0.87),water,turns:q.turns,
            ignition:q.tap>0.1,full:q.overdrive,pad:q.pad,leap:q.launch,thump:q.land*q.impact,
            air:q.airborne,hoop:q.hoop_hits(),roll:if q.trick==0{0.}else{(q.phase*TAU*0.5).sin()},
            sway:spin*(q.phase*TAU).sin(),
        }
    }
}
#[derive(Default)]
pub(super) struct Layer{
    dirt:f32,mag:f32,speed:f32,sweep:f32,sway:f32,
    left:f64,right:f64,track:f64,low:f64,wind:f64,cool:[f32;10],
}
impl Layer{
    fn trigger(&mut self,i:usize,length:f32)->bool{
        if self.cool[i]>0.{return false}
        self.cool[i]=length;true
    }
    pub(super) fn render(&mut self,bank:&Bank,dt:f32,x:TrackMix,levels:Levels,inside:f32,wind:f32)->Vec2{
        for c in &mut self.cool{*c=(*c-dt).max(0.);}
        let k=dt*34.;
        self.speed+=(x.speed-self.speed)*k;
        self.dirt+=(x.dirt-self.dirt)*k;
        self.mag+=(x.rail-self.mag)*k*0.24;
        let rushing=if x.air>0.{0.4+x.roll*0.55}else{0.};
        self.sweep+=(rushing-self.sweep)*k;
        self.sway+=(x.sway-self.sway)*k;
        let sense=levels.fx*(1.-0.34*inside);
        let mut out=Vec2::ZERO;
        if self.dirt>0.0001{
            let bed=&bank.clips[GRAVEL];
            let rate=dt*48000.*(0.6+0.94*self.speed);
            let a=read(bed,&mut self.left,rate);
            let b=read(bed,&mut self.right,rate*1.077);
            out+=vec2(a+0.22*b,b+0.27*a)*self.dirt*0.80*sense;
        }
        if self.mag>0.0001{
            let humming=&bank.clips[RAIL];
            let rate=dt*48000.*(0.55+self.speed*0.82+self.mag*0.45);
            let a=read(humming,&mut self.track,rate);
            let b=read(humming,&mut self.low,rate*1.032);
            out+=vec2(a+0.26*b,b+0.26*a)*self.mag*(0.17+0.16*self.speed)*sense;
        }
        if self.sweep>0.001{
            let p=read(&bank.clips[20],&mut self.wind,dt*48000.*(0.34+wind*0.36));
            out+=mono(p*self.sweep*wind*0.29*levels.air,self.sway*0.82);
        }
        out
    }
}
impl Scene{
    pub(super) fn continuous(&self,prev:&Self)->bool{
        let (a,b)=(self.surface,prev.surface);
        self.live&&prev.live&&a.track==b.track&&a.listener==b.listener&&(0. ..=0.37).contains(&(a.time-b.time))
    }
}
impl Mixer{
    pub(super) fn update_motion(&mut self,scene:&Scene){
        let now=scene.surface;
        let prev=self.state.surface;
        if !scene.continuous(&self.state){return}
        let sky=scene.bed;
        if let Some(pass)=sky.train{
            if self.motion.trigger(9,2.69){
                let slot=self.current;
                self.one_shot(34,pass.gain*scene.surround,pass.pan,pass.rate);
                let peak=1.576;
                let from=(peak-pass.delay*pass.rate).max(0.);
                self.voices[slot].phase=(from*48000.)as f64;
                self.voices[slot].t=from/pass.rate;
            }
        }
        if sky.strike>0&&sky.strike==self.state.bed.strike+1{
            let gain=sky.level*scene.surround;
            self.one_shot(32,gain*0.843,sky.pan,0.846+0.047*(sky.strike%5)as f32);
            self.one_shot(32,gain*0.47,sky.pan*-0.23,0.614);
        }
        let force=(now.speed*1.3).clamp(0.2,1.);
        if !now.battle&&now.ignition&&!prev.ignition&&self.motion.trigger(0,1.38){
            self.one_shot(NITRO,if now.full{0.59}else{0.385},0.,if now.full{0.931}else{1.189});
            self.duck=self.duck.max(if now.full{0.69}else{0.4});
        }
        if !now.hop&&now.leap>prev.leap+0.12&&self.motion.trigger(1,0.82){
            self.one_shot(SWEEP,0.54,0.,1.+0.31*now.speed);
            self.duck=self.duck.max(0.35);
        }
        if now.hoop>prev.hoop&&self.motion.trigger(2,0.29){
            self.one_shot(RING,0.199+0.049*now.hoop as f32,0.,0.936+0.162*now.hoop as f32);
        }
        if now.thump>prev.thump+0.31&&self.motion.trigger(3,0.65){
            let intensity=if prev.hop{(0.13+0.155*now.thump).min(0.47)}else{(0.30+0.44*now.thump).min(1.)};
            self.one_shot(THUMP,intensity,0.,1.17-0.16*now.thump);
            self.tone(112.,27.,0.245,0.20*intensity,0.32);
            if now.hoop==3&&now.turns>0{
                self.one_shot(NITRO,0.436,0.,1.275);
                self.tone(81.,49.,0.371,0.198,0.21);
            }
            if now.turns>0{
                self.one_shot(SWEEP,0.22,0.,1.55);
                self.one_shot(RING,0.093+0.029*now.turns as f32,0.,1.10+now.turns as f32*0.13);
            }
            self.duck=self.duck.max(0.77*intensity);
        }else if !now.battle&&now.exit<=prev.exit&&now.pad>prev.pad+0.21&&self.motion.trigger(4,0.59){
            if now.hoop==3&&now.turns==0{
                self.one_shot(NITRO,0.422,0.,1.47);
                self.tone(128.,45.,0.328,0.197,0.27);
                self.duck=self.duck.max(0.49);
            }
            self.one_shot(SWEEP,0.37,0.,1.68);
            self.tone(63.,214.,0.39,0.153,0.40);
        }
        if now.stage>prev.stage&&self.motion.trigger(8,0.183){
            self.one_shot(RING,0.168,0.,0.931+0.218*now.stage as f32);
        }
        if now.exit>prev.exit+0.73{
            let tier=now.award as f32;
            self.one_shot(NITRO,0.17+0.051*tier,0.,1.59-0.12*tier);
            self.tone(58.,142.+46.*tier,0.246+0.083*tier,0.113+0.028*tier,0.47);
            if now.award==3{self.one_shot(SWEEP,0.265,0.13,1.64);}
            self.duck=self.duck.max(0.359);
        }
        if now.ready&&!prev.ready&&self.motion.trigger(7,1.4){
            self.one_shot(RING,0.124,0.18,1.69);
        }
        if now.breakaway>prev.breakaway+0.61{
            self.tone(138.,441.,0.32,0.104,0.34);
            self.duck=self.duck.max(0.31);
        }
        if now.deployed>0.184&&prev.deployed<=0.184&&self.motion.trigger(6,1.4){
            self.one_shot(SWEEP,0.31,-0.17,0.806);
            self.tone(82.,291.,0.318,0.127,0.30);
            self.duck=self.duck.max(0.34);
        }
        if now.water>0.06&&prev.water<=0.06&&self.motion.trigger(5,1.16){
            self.one_shot(SPLASH,0.78*force,-0.37,1.09);
            self.one_shot(SPLASH,0.49*force,0.76,0.97);
            self.duck=self.duck.max(0.47);
        }
    }
}
