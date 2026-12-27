use super::*;
use std::f32::consts::TAU;
mod rush;
mod battle;
mod scenery;
pub(super) use scenery::Perspective;
pub(super) use rush::TrackMix;

fn mono(signal:f32,pan:f32)->Vec2{vec2(1.-pan.max(0.),1.+pan.min(0.))*signal}
fn read(clip:&[f32],pos:&mut f64,step:f32)->f32{
    // An emitter can be reassigned (garage, camera cuts, replay seeks).
    if *pos>=clip.len() as f64{*pos=0.;}
    let i=*pos as usize;
    let a=clip[i];let b=clip[if i+1==clip.len(){0}else{i+1}];
    let v=a+(b-a)*(*pos-i as f64)as f32;
    *pos+=step as f64;
    if *pos>=clip.len() as f64{*pos-=clip.len() as f64;}
    v
}
#[derive(Default,Clone,Copy)]
struct Levels{motor:f32,rivals:f32,air:f32,fx:f32}
#[derive(Default,Clone,Copy)]
struct Engine{
    spin:f32,spin_pan:f32,growl:f32,flow:f32,flutter:f32,heat:f32,shot:f32,
    phase:[f64;7],spool:f32,waste:f32,pass:f32,turbine:f32,rpm:f32,load:f32,vol:f32,pan:f32,doppler:f32,boost:f32,shift:f32,
    smooth:f32,skid:f32,curb:f32,scrape:f32,hits:u32,tail:f32,pitch:f32,
}
impl Engine{
    fn render(&mut self,src:Emitter,bank:&Bank,dt:f32,inside:f32,air:f32,levels:Levels)->Vec2{
        let v=dt*48000.;
        let me=src.close;
        let volume=&mut self.vol;
        *volume+=(src.gain-*volume)*0.0031*v;
        if *volume<0.00045{return Vec2::ZERO}
        self.rpm+=(src.rpm-self.rpm)*0.00163*v;
        self.load+=(src.gas-self.load)*0.0027*v;
        self.pan+=(src.pan-self.pan)*0.002*v;
        self.doppler+=(src.doppler-self.doppler)*0.00128*v;
        self.boost+=(src.boost-self.boost)*0.00196*v;
        self.skid+=(src.skid-self.skid)*0.00194*v;
        self.scrape+=(src.grind-self.scrape)*0.003*v;
        self.curb+=(src.curb-self.curb)*0.0045*v;
        self.pass+=(src.whoosh-self.pass)*0.001*v;
        // Intake turbulence and combustion variation are tied to load, so
        // the pitch still follows each upshift, lift and overrun.
        self.flutter+=(air-self.flutter)*(0.031*v).min(1.);
        let wobble=1.+self.flutter*(0.053-0.026*self.load);
        let pitch=self.rpm.max(860.)*self.doppler.clamp(0.63,1.53)*wobble;
        let ratio=[1.,0.858,0.75,0.684,0.932,1.114][src.model];
        let cycle=pitch/5945.*ratio;
        let raw=&bank.clips;
        let idle=(1.-(self.rpm-1130.)/2430.).clamp(0.,1.);
        let gas=self.load;
        let (growl,tuned)=if src.model==2{
            (read(&raw[14],&mut self.phase[0],(pitch/995.).min(2.38)*v),true)
        }else{
            (read(&raw[4],&mut self.phase[0],(pitch/1150.).min(2.4)*v*ratio),false)
        };
        let mid=read(&raw[5],&mut self.phase[1],cycle*v*1.023);
        let high=read(&raw[6],&mut self.phase[2],cycle*v);
        let blend=((self.rpm-3920.)/3720.).clamp(0.,1.);
        let intake=growl*(idle*0.43+0.055);
        let mut roar=mid*(0.52-blend*0.38)+high*(0.092+blend*0.374);
        if src.model>0{
            let base=[1.,4610.,3240.,6390.,8110.,6930.][src.model];
            let engine=read(&raw[14+src.model],&mut self.phase[6],v*(pitch/base).clamp(0.21,2.84));
            let accent=[0.,0.70,0.635,0.75,0.82,0.71][src.model];
            roar=roar*(1.-accent)+engine*(accent*0.51);
        }
        let drive=(intake+roar*(1.-idle*0.84))*(0.46+gas*0.72)*(1.-src.shift*3.82);
        self.pitch+=dt*pitch/120.;self.pitch-=self.pitch.floor();
        let theta=self.pitch*TAU;
        let crank=theta*crate::car::SPECS[src.model].cyl as f32;
        let flow=(0.34+air*0.21)*(0.42+gas*0.58);
        let octave=(crank*0.5).sin();
        let mut pressure=(theta*4.).sin()*0.018+crank.sin()*(0.017+flow*0.021)
            +octave*(0.009+0.016*flow)+(0.5+air)*(theta*2.).cos()*0.022;
        if tuned{
            pressure+=(theta*3.).sin()*0.033+(theta*5.).sin()*0.023;
        }else if src.model==3||src.model==1{
            self.spool+=(gas*(pitch/7200.).clamp(0.03,1.07)-self.spool)*dt*6.5;
            self.waste=(self.waste+dt*(730.+self.spool*1760.)).fract();
            pressure+=((self.waste*TAU).sin()*0.008+air*0.062)*self.spool;
        }
        self.growl+=(drive-self.growl)*(0.049*v).min(1.);
        self.flow+=(drive-self.flow)*(0.175*v).min(1.);
        let band=self.flow-self.growl;
        let cut=(1.-src.shift*2.33).clamp(0.68,1.);
        let tone=[0.87,1.057,0.924,0.956,0.859,0.918][src.model];
        let timbre=drive*tone+self.growl*(0.081+inside*0.157)-band*0.041;
        let motor=(timbre+pressure*(0.31+0.62*gas)*cut)*if me{levels.motor}else{levels.rivals};
        let lp=if me{0.62-0.37*inside}else{0.26};
        self.smooth+=(motor-self.smooth)*(lp*v).min(1.);
        let mut sound=self.smooth;
        if me{
            self.tail=(self.tail+src.speed*dt/0.68).fract();
            let tire=read(&raw[8],&mut self.phase[3],(0.78+src.speed*0.0056)*v);
            sound+=levels.fx*self.skid*(tire*0.60+air*0.064);
            let spin=src.action.spin as f32/crate::car::action::SPIN as f32;
            self.spin+=(spin-self.spin)*dt*116.;
            let spin_fx=if self.spin>0.001{
                let a=TAU*(1.-self.spin);
                let dir=if src.action.clash==crate::car::action::Clash::Launched{-1.}else{1.};
                self.spin_pan+=(dir*a.sin()-self.spin_pan)*dt*110.;
                mono((tire*0.59+air*0.129)*self.spin.sqrt()*(1.-0.41*a.cos())*levels.fx,self.spin_pan*0.81)
            }else{Vec2::ZERO};
            let rumble=(TAU*self.tail).sin()*0.087+air*0.096;
            sound+=levels.fx*rumble*self.curb;
            self.turbine=(self.turbine+dt*(517.+src.speed*13.+pitch*0.106)).fract();
            sound+=levels.fx*self.boost*(air*0.108+(self.turbine*TAU).sin()*0.024);
            let grind=read(&raw[3],&mut self.phase[5],v*(0.93+src.speed*0.009));
            let metal=grind*0.83+air*0.18;
            let exhaust=(band*0.082+self.growl*0.041+pressure*0.126)*levels.motor*(1.-inside*0.61);
            return (vec2(sound+exhaust,sound-exhaust)+spin_fx+mono(metal*self.scrape*levels.fx,self.pan))*self.vol;
        }
        let wind=self.pass*air*0.36*levels.rivals;
        mono(sound*self.vol+wind,self.pan)
    }
}

#[derive(Default,Clone,Copy)]
struct Voice{index:usize,phase:f64,t:f32,amp:f32,pan:f32,speed:f32,hz:f32,length:f32,noise:f32}
impl Voice{
    fn sample(&mut self,bank:&Bank,dt:f32,air:f32)->Vec2{
        if self.t>=self.length{return Vec2::ZERO}
        let now=self.t;self.t+=dt;
        let x=now/self.length;
        let wave=if self.index<CLIPS{
            let clip=&bank.clips[self.index];
            let audio=read(clip,&mut self.phase,dt*48000.*self.speed);
            let mut out=audio*1.21;
            if self.index<3||(9..=11).contains(&self.index){
                let thud=(TAU*(48.*now+1.54*(1.-(-93.*now).exp()))).sin()*(-20.*now).exp();
                let punch=air*(-54.*now).exp();
                out+=thud*0.60+punch*0.58;
            }
            out
        }else{
            let fade=(now*540.).min(1.)*(1.-x)*(1.-x);
            self.phase+=(TAU*self.hz*(1.+(self.speed-1.)*x)*dt)as f64;
            let phase=self.phase as f32;
            let tone=phase.sin()*0.88+(phase*2.).sin()*0.16+(phase*3.).sin()*0.032;
            (tone+air*self.noise)*fade
        };
        mono(wave*self.amp,self.pan)
    }
}
pub struct Mixer{
    bank:Bank,dt:f32,state:Scene,cars:[Engine;GRID],motion:rush::Layer,bed:scenery::Bed,
    voices:[Voice;32],current:usize,volume:[f32;TRACKS],
    master:f32,ambient:f32,levels:Levels,crowd:[f64;2],cheer:f32,music:f32,rain:f32,tunnel:f32,wind:f32,inside:f32,
    noise:u32,bass:Vec2,hiss:Vec2,wash:Vec2,send:Vec2,delay:Vec<Vec2>,echo:usize,duck:f32,limit:f32,
}
impl Mixer{
    pub fn new(rate:u32,live:bool)->Result<Self>{
        Ok(Self{
            bank:Bank::new(live)?,dt:1./rate as f32,state:Default::default(),motion:rush::Layer::default(),bed:scenery::Bed::new(),
            cars:std::array::from_fn(|i|Engine{phase:[(i*6031)as f64;7],rpm:1000.,doppler:1.,..Default::default()}),
            voices:[Voice::default();32],current:0,volume:[0.;TRACKS],
            master:0.,ambient:0.,levels:Levels::default(),crowd:[0.,73014.],cheer:0.,music:0.,rain:0.,tunnel:0.,wind:0.,inside:0.,
            noise:912433,bass:Vec2::ZERO,hiss:Vec2::ZERO,wash:Vec2::ZERO,send:Vec2::ZERO,
            delay:vec![Vec2::ZERO;(rate as usize*137)/1000],echo:0,duck:0.,limit:1.,
        })
    }
    fn one_shot(&mut self,id:usize,amp:f32,pan:f32,speed:f32){
        let length=(self.bank.clips[id].len()as f32-6.)/48000./speed;
        self.voices[self.current]=Voice{index:id,amp,pan,speed,length,..Default::default()};
        self.current=(self.current+1)%32;
    }
    fn tone(&mut self,hz:f32,end:f32,seconds:f32,amp:f32,noise:f32){
        self.voices[self.current]=Voice{index:99,amp,pan:0.,speed:end/hz,hz,length:seconds,noise,..Default::default()};
        self.current=(self.current+1)%32;
    }
    fn cue(&mut self,c:Cue){
        match c{
            Cue::Move=>self.tone(1420.,930.,0.045,0.058,0.54),
            Cue::Back=>self.tone(498.,171.,0.17,0.088,0.22),
            Cue::Accept=>{self.tone(407.,942.,0.135,0.115,0.08);self.tone(191.,93.,0.14,0.08,0.12);}
            Cue::Beep=>{self.duck=0.67;self.tone(792.,792.,0.28,0.31,0.023);}
            Cue::Go=>{self.duck=0.8;self.tone(1584.,1584.,0.64,0.27,0.04);self.tone(149.,39.,0.68,0.16,0.26);}
            Cue::Launch=>{self.tone(65.,151.,0.77,0.185,0.44);self.tone(371.,1282.,0.51,0.096,0.05);}
            Cue::Clear=>{self.tone(867.,2040.,0.211,0.091,0.09);self.tone(1734.,2730.,0.382,0.059,0.061);}
            Cue::Pass=>{self.tone(672.,1734.,0.19,0.067,0.28);self.tone(194.,67.,0.35,0.078,0.63);}
            Cue::Split=>self.tone(1320.,1180.,0.18,0.062,0.06),
            Cue::PB|Cue::Lap|Cue::Ready=>{self.tone(778.,1166.,0.31,0.09,0.07);self.tone(1166.,1556.,0.51,0.066,0.012);}
            Cue::Rewind=>{self.tone(969.,87.,0.55,0.096,1.8);self.tone(211.,66.,0.72,0.116,1.2);}
            Cue::Shatter=>{
                self.one_shot(37,0.48,0.13,0.83);
                self.one_shot(39,0.41,-0.67,1.45);
                self.one_shot(39,0.35,0.62,1.19);
                self.tone(138.,36.,0.25,0.14,0.29);
                self.duck=self.duck.max(0.39);
            }
            Cue::Shutter=>self.tone(2148.,440.,0.076,0.13,1.6),
            Cue::Win|Cue::Finish=>{
                self.tone(154.,31.,0.69,0.31,0.61);
                self.tone(370.,2200.,0.62,0.117,0.63);
                self.tone(1108.,1108.,1.34,0.105,0.18);
            }
        }
    }
    pub(super) fn apply(&mut self,scene:Scene,events:u32){
        for cue in [Cue::Move,Cue::Accept,Cue::Back,Cue::Beep,Cue::Go,Cue::Launch,Cue::Split,Cue::Lap,Cue::Pass,Cue::Clear,Cue::Rewind,Cue::Win,Cue::Finish,Cue::Ready,Cue::PB,Cue::Shutter]{
            if events&(1<<(cue as u32))!=0{self.cue(cue);}
        }
        self.update_motion(&scene);
        // One contact produces two telemetry records. Avoid doubling that transient.
        let stable=scene.continuous(&self.state);
        let special=self.battle(&scene,stable);
        let hit=|i:usize|stable&&!special[i]&&(scene.cars[i].hits>self.cars[i].hits||scene.cars[i].crash>self.state.cars[i].crash+0.28);
        let mut fired:[bool;GRID]=std::array::from_fn(hit);
        for (i,c) in scene.cars.iter().enumerate(){
            if fired[i]&&!c.rail&&c.close{
                for (j,b) in scene.cars.iter().enumerate(){
                    if i!=j&&!b.rail&&b.gain>0.11&&(b.crash-c.crash).abs()<0.028{fired[j]=false;}
                }
            }
        }
        for (i,c) in scene.cars.iter().enumerate(){
            let prev=self.cars[i];
            self.cars[i].heat=if scene.live&&c.close{
                let elapsed=(scene.surface.time-self.state.surface.time).clamp(0.,0.075);
                let fill=(c.rpm/crate::car::SPECS[c.model].redline).clamp(0.,1.)*c.gas;
                prev.heat+(fill-prev.heat)*(elapsed*5.3).min(1.)
            }else{0.};
            self.cars[i].shot=(prev.shot-(scene.surface.time-self.state.surface.time).clamp(0.,0.5)).max(0.);
            if stable&&c.gain>0.03{
                if fired[i]{
                    let factor=(0.247+c.crash*0.94+c.grind*0.14)*c.gain;
                    let k=(c.hits as usize+i+((self.noise>>23)as usize))%3;
                    let speed=1.042+0.12*self.noise()-0.19*c.crash;
                    let id=match (c.rail,c.crash){
                        (true,x) if x<0.08=>[13,12,13][k],
                        (true,_)=>[0,1,2][k],
                        (false,x) if x>0.63=>[9,9,11][k],
                        _=>[11,10,1][k],
                    };
                    self.one_shot(id,factor,c.pan,speed);
                    if c.close&&factor>0.31{
                        let top=if c.rail{12+k%2}else{[12,13,2][k]};
                        self.one_shot(top,factor*if c.rail{0.79}else{0.41},c.pan*0.57,1.32-0.34*c.crash);
                        if c.rail&&c.crash>0.38{self.one_shot(9,factor*0.54,c.pan*0.28,speed*0.9);}
                        self.duck=factor.min(1.);
                    }
                }
                if c.close&&c.gas<0.22&&prev.heat>0.54&&prev.shot==0.&&c.speed>21.&&c.shift<0.012{
                    let strength=(prev.heat*0.441).min(0.397)*scene.motor;
                    let grain=self.noise();
                    self.one_shot(7,strength,0.18*grain,1.+0.27*grain);
                    if matches!(c.model,1|3){
                        self.one_shot(21,strength*0.43,-0.12,1.14+0.22*grain);
                    }
                    self.cars[i].shot=0.831;
                }
                if c.shift>0.052&&prev.shift<=0.022&&c.gas>0.41{
                    let pressure=(c.rpm/7500.).clamp(0.2,1.1)*c.gas;
                    let timbre=1.206+0.121*self.noise();
                    self.one_shot(7,0.15*c.gain,c.pan,timbre);
                    if c.model==1||c.model==3{
                        let release=1.48+self.noise()*0.21;
                        self.one_shot(20,0.105*pressure*c.gain,c.pan,release);
                        if c.model==3{self.one_shot(21,0.087*pressure*c.gain,c.pan,release*1.48);}
                    }
                    if c.close{self.tone(125.,44.,0.13,0.142,0.27);}
                }
            }
            self.cars[i].hits=c.hits;self.cars[i].shift=c.shift;
        }
        self.state=scene;
    }

    fn noise(&mut self)->f32{
        let mut n=self.noise;n^=n<<13;n^=n>>17;n^=n<<5;self.noise=n;(n as i32)as f32/2147483648.
    }
    pub fn playhead(&self)->Option<NowPlaying>{
        Some(self.bank.music.playhead(self.state.song))
    }
    fn songs(&mut self)->Vec2{
        let mut music=Vec2::ZERO;
        let step=48000.*self.dt as f64;
        for i in 0..TRACKS{
            let wanted=if i==self.state.song{1.}else{0.};
            let vol=&mut self.volume[i];
            if *vol<=0.0001&&wanted==0.{*vol=0.;continue}
            *vol+=(wanted-*vol)*(self.dt*3.6);
            music+=self.bank.music.sample(i,step)**vol;
        }
        music
    }
    pub fn sample(&mut self)->Vec2{
        let dt=self.dt;
        let gain=dt*59.;
        self.master+=(self.state.master-self.master)*gain;
        self.ambient+=(self.state.space-self.ambient)*(gain*0.37);
        self.levels.fx+=(self.state.fx-self.levels.fx)*gain;
        self.levels.motor+=(self.state.motor-self.levels.motor)*gain;
        self.levels.rivals+=(self.state.rivals-self.levels.rivals)*gain;
        self.levels.air+=(self.state.surround-self.levels.air)*gain;
        self.cheer+=(self.state.cheer-self.cheer)*gain*0.12;
        self.music+=(self.state.music-self.music)*gain;
        self.inside+=(self.state.inside-self.inside)*gain;
        self.wind+=(self.state.wind-self.wind)*gain;
        self.rain+=(self.state.rain-self.rain)*gain;
        self.tunnel+=(self.state.tunnel-self.tunnel)*(gain*0.25);
        self.duck=(self.duck-dt*2.12).max(0.);
        let mut environmental=Vec2::ZERO;let mut transients=Vec2::ZERO;
        let noise=vec2(self.noise(),self.noise());
        let dt48=(dt*48000.).min(2.);
        self.bass+=(noise-self.bass)*(0.021*dt48);
        self.hiss+=(noise-self.hiss)*(0.29*dt48);
        self.wash+=(noise-self.wash)*(0.069*dt48);
        let air=self.hiss.x+self.wash.y;
        if self.ambient>0.00001{
            for (car,source) in self.cars.iter_mut().zip(self.state.cars){
                environmental+=car.render(source,&self.bank,dt,self.inside,air,self.levels);
            }
            environmental+=self.motion.render(&self.bank,self.dt,self.state.surface,self.levels,self.inside,self.wind);
            environmental+=self.bed.render(&self.bank,dt,self.state.bed)*self.levels.air*(1.-self.inside*0.48);
            let bleachers=&self.bank.clips[22];
            let cheer=vec2(read(bleachers,&mut self.crowd[0],dt*48000.)*0.118,
                           read(bleachers,&mut self.crowd[1],dt*48000.)*0.047)*self.cheer;
            environmental+=(cheer+self.bass*(self.wind*0.455)+self.wash*(self.wind*self.wind*0.126)
                         +self.hiss*(0.042*self.wind+0.058*self.rain)+noise*(self.rain*0.031))*self.levels.air;
        }
        for v in &mut self.voices{if v.t<v.length{transients+=v.sample(&self.bank,dt,noise.x*0.73+noise.y*0.36);}}
        transients*=self.levels.fx;
        let sounds=environmental*(self.ambient*0.82);
        let echo=self.delay[self.echo];
        self.send+=(sounds+transients+vec2(echo.y,echo.x)*0.47-self.send)*(0.32*dt48);
        self.delay[self.echo]=self.send;self.echo=(self.echo+1)%self.delay.len();
        let reflection=echo*(0.036+self.tunnel*0.57);
        let fx=(sounds+reflection)*(1.-0.35*self.duck)+transients;
        let music=self.songs()*self.music*(1.32-self.duck*0.63);
        let mix=(fx+music)*self.master*1.53;
        let peak=mix.abs().max_element();
        let threshold=0.89/peak.max(0.89);
        self.limit=(self.limit+(1.-self.limit)*dt*6.).min(threshold);
        mix*self.limit
    }
    pub fn update(&mut self,g:&Game){
        let s=Scene::game(g);
        let mut events=0;
        for cue in &g.cues{events|=1u32<<(*cue as u32);}
        self.apply(s,events);
    }
    pub fn fill(&mut self,g:&Game,n:usize,out:&mut Vec<i16>){
        self.update(g);
        for _ in 0..n{let v=self.sample()*32767.;out.extend([v.x as i16,v.y as i16]);}
    }
}
