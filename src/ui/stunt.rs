//! Pacenotes and feedback for the extreme series, in the driver's current
//! input language. Countdown, rewind, air tricks and a pass share one lane.
use super::*;
use crate::{car::flight::Rush,controls::bindings::Action,track::stunt::{Jump,ZoneType}};

fn next_lip(g:&Game)->Option<(f32,Jump)>{
    let c=g.car();
    g.track.features.jumps.iter().filter_map(|j|{
        let d=g.track.delta(j.at,c.s);
        (d>=0.&&d<(c.speed()*3.15).clamp(90.,225.)).then_some((d,*j))
    }).min_by(|a,b|a.0.total_cmp(&b.0))
}
impl Canvas{
    pub(super) fn stunt_advice(&mut self,g:&Game)->bool{
        let t=&g.track;
        if !t.extreme(){return false}
        let c=g.car();
        if c.flying(){return true}
        let x=self.w*0.5+if g.show_mirror(){394.}else{0.};
        let y=78.;
        if self.route_advice(g,x,y){return true}
        let mut note=next_lip(g).map(|(d,_)|("JUMP",d,SUN));
        if note.is_none(){
            for z in &t.features.zones{
                let d=t.delta(z.a,c.s);
                if !(0.0..(c.speed()*2.18).clamp(64.,148.)).contains(&d){continue}
                note=Some(match z.kind{
                    ZoneType::Loop=>("LOOP",d,MINT),
                    ZoneType::Water=>("WATER",d,ICE),
                    ZoneType::Magnetic=>("ROLL",d,0xff86bb)
                });
            }
        }
        let Some((text,d,hue))=note else{return false};
        self.skew(x-106.,y-27.,212.,54.,5.,a(INK,0.83));
        self.skew(x-109.,y-27.,4.,54.,4.,hue);
        self.text(Speed,text,x-86.,y,32.,hue,0.,0.9);
        self.text(Bold,&format!("{:0.0} m",d),x+89.,y,23.,LIGHT,1.,0.);
        true
    }
    pub(super) fn drift_hud(&mut self,g:&Game)->bool{
        let c=g.car();
        let d=c.drift;
        if c.flying()||c.invuln>0.||g.field.time()<0.83{return false}
        let x=self.w*0.5;
        let y=self.h*0.839;
        let tone=[LIGHT,ICE,MINT,SUN];
        if d.charge>0.113{
            let level=d.tier()as usize;
            let color=tone[level];
            self.skew(x-149.,y-26.,298.,54.,5.,a(INK,0.85));
            self.text(Speed,"DRIFT",x-126.,y-1.,36.,color,0.,1.8);
            self.text(Speed,&format!("{:02.0}°",c.slip_angle().abs()),x+120.,y-1.,37.,LIGHT,1.,0.8);
            for i in 0..3{
                let left=x-151.+99.*i as f32;
                let t=(d.charge-i as f32).clamp(0.,1.);
                self.skew(left,y+25.,97.,9.,2.,a(INK,0.86));
                self.skew(left,y+25.,97.,9.,2.,a(LIGHT,0.27));
                if t>0.015{self.skew(left,y+25.,97.*t,9.,2.,tone[i+1]);}
            }
            if level>0&&g.profile.guide&&g.profile.hud!=1{
                self.skew(x-144.,y+40.,288.,34.,3.,a(INK,0.77));
                
                self.text(Jp,"ハンドルを戻して加速",x,y+56.,20.,LIGHT,0.5,0.4);
            }
            return true
        }
        if d.release>0.158{
            let color=tone[d.awarded as usize];
            let desc=format!("DRIFT  BOOST   {}",["","I","II","III"][d.awarded as usize]);
            let boost=(d.release-0.956).max(0.)*1.95;
            self.glow(vec2(x,y),183.,a(color,0.29*boost),a(color,0.));
            self.skew(x-149.,y-24.,298.,48.,6.,a(INK,0.84));
            self.skew(x-155.,y-24.,6.,48.,6.,color);
            self.text(Speed,&desc,x,y,34.+boost*3.,color,0.5,1.34);
            return true
        }
        false
    }
    pub(super) fn stunt_hud(&mut self,g:&Game)->bool{
        let t=&g.track;
        if !t.extreme()||g.field.time()<0.86||g.car().recovery>0.{return false}
        let c=g.car();
        let q=&c.arc;
        let compact=g.profile.hud==1;
        let hint=g.profile.guide&&!compact&&g.field.time()>=g.rewind.hint_until;
        let (x,y)=(self.w*0.5,self.h*0.84);
        if c.flying(){
            let turns=q.turns+u8::from(q.trick!=0);
            let label=if t.wings()&&turns==0{"GLIDE".to_owned()}else if turns<2{Rush::trick_name(q.last).to_owned()}else{format!("{}   x{}",Rush::trick_name(q.last),turns)};
            let badge=if q.chain>0{SUN}else{ICE};
            let air=q.airborne;
            let swell=if q.trick!=0{(1.-ease(q.phase*5.))*9.}else{0.};
            let sz=50.+swell;
            let w=(self.width(Speed,&label,sz,1.3)+75.).max(if t.wings(){395.}else{333.});
            let y=y+19.*(1.-ease(air*5.));
            self.skew(x-w*0.5,y-38.,w,71.,8.,a(INK,0.84));
            self.text(Speed,&label,x,y-4.,sz,LIGHT,0.5,1.3);
            let v=if q.chain>0{"RING  CLEAR"}else if t.aerial(){"AIR  TIME"}else{"JUMP"};
            let data=if t.wings()&&q.chain==3&&q.turns>0{"SKY BURST   /   READY".to_owned()}
                else if t.wings(){format!("RINGS   {} / 3      {:0.0} m",q.hoop_hits(),q.distance)}
                else{format!("{v}     {:0.2} s     {:0.0} m",air,q.distance)};
            self.skew(x-w*0.5-5.,y+33.,w,33.,3.,badge);
            self.text(Bold,&data,x-5.,y+50.,20.,INK,0.5,0.8);
            if q.trick!=0{
                self.skew(x-w*0.5+4.,y-42.,w*q.phase.min(1.),5.,1.,badge);
            }
            if t.wings(){
                for i in 0..3{
                    let first=x-w*0.5-9.;
                    let cap=w/3.-2.;
                    self.skew(first+i as f32*w/3.,y+66.,cap,6.,1.,if i<q.chain{SUN}else{a(INK,0.84)});
                }
            }
            if hint&&q.turns==0&&q.trick==0{
                self.flight_hint(g,x,y-77.);
            }
            return true
        }
        if q.land>0.22&&q.distance>0.&&q.bounty>0{
            let y=y+17.*(1.-ease((2.-q.land)*5.));
            let glow=(q.land-1.54).max(0.)*2.23;
            let color=if q.chain>0{SUN}else{MINT};
            let name=if q.sky_burst()>0.{"SKY BURST"}else if q.turns>1{"COMBO"}else if q.turns>0{"TRICK"}else if q.chain>0{"RING CLEAR"}else{"LANDED"};
            let desc=format!("{}    {:0.0} m    +{}% FUEL",name,q.distance,q.bounty);
            let w=self.width(Speed,&desc,36.,1.26)+57.;
            self.glow(vec2(x,y),198.,a(color,0.36*glow),a(color,0.));
            self.skew(x-w*0.5,y-27.,w,54.,6.,a(INK,0.86));
            self.skew(x-w*0.5-4.,y-27.,6.,54.,6.,color);
            self.text(Speed,&desc,x,y,36.,color,0.5,1.26);
            return true
        }
        if hint&&next_lip(g).is_some(){
            self.flight_hint(g,x,y+27.);
            return true
        }
        if let Some(zone)=t.zone(c.s){
            let r=t.frame_at(c.s,c.lane);
            let upside=r.u.y< -0.28;
            let label=match zone{
                ZoneType::Magnetic if upside=>"INVERTED",
                ZoneType::Magnetic if r.u.y.abs()<0.28=>"WALL RIDE",
                ZoneType::Loop=>"VERTICAL  LOOP",
                ZoneType::Water=>"SPLASH",
                _=>"ANTI-GRAVITY"
            };
            if !compact{
                let at=vec2(self.w-self.margin()*0.85-142.,self.h-375.);
                let hue=if upside{SUN}else{ICE};
                self.skew(at.x-114.,at.y-18.,228.,36.,3.,a(INK,0.73));
                self.text(Bold,label,at.x,at.y,19.,hue,0.5,1.65);
            }
        }
        false
    }
    fn flight_hint(&mut self,g:&Game,x:f32,y:f32){
        let key=g.key_name(Action::Jump);

        let dir=if g.pad{"LS".to_string()}else{format!("{} / {}",g.key_name(Action::Left),g.key_name(Action::Right))};
        let msg=if g.track.wings(){
            format!("{}  上昇    {}  下降    {dir}  左右    {key}  トリック",g.key_name(Action::Gas),g.key_name(Action::Brake))
        }else{format!("空中で  {key}  前転     {key} + {dir}  横回転")};
        let w=self.width(Jp,&msg,22.,0.)+57.;
        self.skew(x-w*0.5,y-23.,w,46.,5.,a(INK,0.84));
        self.text(Jp,&msg,x,y,22.,LIGHT,0.5,0.);
    }
}

impl Canvas{
    pub(super) fn flight_guide(&mut self,g:&Game){
        use Action::*;
        let x=self.margin();
        let y=(self.h-1080.)*0.5;
        let r=self.w-x;
        let key=|a|g.key_name(a);
        let drift=key(Jump);
        let side=if g.pad{"LS  L / R".to_string()}else{format!("{} / {}",key(Left),key(Right))};
        self.shade(0.,0.,x+960.,self.h,a(INK,0.985),a(INK,0.));
        self.fade(0.,0.,self.w,258.,a(INK,0.78),a(INK,0.));
        self.fade(0.,self.h-290.,self.w,290.,a(INK,0.),a(INK,0.88));
        self.titlemark(x,y+75.,30.);
        self.text(Speed,"AIR SCHOOL",x,y+176.,92.,LIGHT,0.,1.1);
        self.text(Jp,"空中技の実演",x+412.,y+195.,23.,MINT,0.,0.5);
        let glide=g.selected>=4;
        let caption=if glide{"翼が開いたら、上下どちらのリングを通るか選べます。"}else{"ジャンプ台を離れてから、下の操作で回転します。"};
        self.text(Jp,caption,x+3.,y+251.,23.,LIGHT,0.,0.6);
        let command=[drift.into(),format!("{} + {}",drift,key(Brake)),
            format!("{drift} + {side}"),format!("{drift} + {side} + {}",key(Brake)),
            format!("{}  +  {side}",key(Gas)),format!("{}  +  {side}",key(Brake))];
        for (i,row) in g.rows().iter().enumerate(){
            let on=g.selected==i;
            let y=y+331.+80.*i as f32;
            let x=x+11.*if on{1.}else{0.};
            self.skew(x,y-36.,661.,73.,8.,if on{FIRE}else{a(INK,0.83)});
            if on{self.skew(x-14.,y-36.,5.,73.,7.,FIRE);}
            self.text(Jp,row.name,x+26.,y-13.,26.,LIGHT,0.,0.8);
            self.text(Bold,row.alt,x+27.,y+19.,18.,if on{LIGHT}else{GREY},0.,2.);
            let k=&command[i];
            let scale=(370./self.width(Bold,k,27.,0.74)).min(1.);
            self.text(Bold,k,x+632.,y,27.*scale,if on{LIGHT}else{MINT},1.,0.74);
            self.hits.push(Hit{rect:[x,y-36.,661.,72.],row:i,adjust:false});
        }
        let notes=if glide{["アクセルを踏むと上昇。金のリングで燃料補給。","アクセルを離してブレーキ。青のリングで急加速。","リング3個と空中技で、着地時に燃料全回復。"]}
            else{["長押しで連続技。着地が近づくと回転は止まります。","回転を始めたらボタンを離し、左右に進路を修正。","リング通過と技の成功で燃料が回復します。"]};
        for (j,label) in notes.iter().enumerate(){
            let v=y+830.+46.*j as f32;
            self.skew(x,v-7.,12.,14.,2.,MINT);
            self.text(Jp,label,x+31.,v,22.,LIGHT,0.,0.46);
        }
        let progress=g.lab_phase();
        let width=475.;
        let left=r-width;
        self.text(Bold,"SLOW MOTION",left,y+912.,20.,MINT,0.,1.8);
        self.text(Speed,g.rows()[g.selected.min(5)].alt,r,y+905.,44.,LIGHT,1.,0.65);
        self.skew(left,y+946.,width,7.,1.,a(GREY,0.61));
        self.skew(left,y+946.,width*progress,7.,1.,MINT);
        self.footer(g,&[("W  S","U  D","技を選択"),("ENTER","A","もう一度"),("Q  E","LB  RB","操作一覧"),("ESC","B","戻る")]);
    }
}
impl Canvas{
    fn route_advice(&mut self,g:&Game,x:f32,y:f32)->bool{
        let c=g.car();
        let t=&g.track;
        let range=(c.speed()*3.38).clamp(118.,332.);
        let Some((fork,d))=t.fork_cue(c.s,range)else{return false};
        if d< -57.{
            let distance=fork.len()+d;
            if distance>(c.speed()*2.42).clamp(78.,219.){return false}
            self.skew(x-102.,y-27.,203.,54.,5.,a(INK,0.83));
            self.skew(x-104.,y-27.,4.,54.,4.,SUN);
            self.text(Speed,"MERGE",x-84.,y,29.,SUN,0.,1.);
            self.text(Bold,&format!("{:0.0} m",distance),x+84.,y,22.,LIGHT,1.,0.);
            if let Some((lane,gap))=g.field.cars[..g.field.count].iter().enumerate()
                .filter(|(id,a)|*id!=g.me&&a.out_tick==0&&a.invuln<=0.&&t.apart(c.s,c.lane,a.s,a.lane))
                .map(|(_,a)|(a.lane,t.delta(a.s,c.s))).filter(|&(_,d)|d.abs()<76.)
                .min_by(|(_,a),(_,b)|a.abs().total_cmp(&b.abs())){
                let sign=lane.signum();
                let hue=if gap.abs()<11.{FIRE}else{ICE};
                self.skew(x-105.,y+30.,201.,37.,4.,a(INK,0.89));
                let at=vec2(x+72.*sign,y+48.);
                let tip=at+Vec2::X*sign*6.;
                for i in [-1.,1.]{self.path(&[tip+vec2(-8.*sign,i*8.),tip],4.,hue);}
                let dx=if gap.abs()<1.{"並走".to_owned()}else if gap>0.{format!("前方   {:0.0} m",gap)}else{format!("後方   {:0.0} m",-gap)};
                self.text(Jp,&dx,x-4.,y+48.,18.,LIGHT,0.5,1.);
            }
            return true
        }
        let choice=c.split_target(t,8.+c.speed()*0.54,Some(c.steer_cmd)).map_or(c.lane,|v|v.0);
        let x=x-if g.show_mirror(){-13.}else{0.};
        let extra=(fork.distance[1]-fork.distance[0]).abs().round();
        for side in [-1.,1.]{
            let high=side*fork.high>0.;
            let label=if high{"NITRO"}else{"SPRINT"};
            let line=if high{format!("+{:0.0} m",extra)}else{"最短".to_string()};
            let hue=if high{ICE}else{SUN};
            let selected=side*choice>0.;
            let x=x+side*69.;
            self.skew(x-65.,y-28.,131.,65.,6.,if selected{hue}else{a(INK,0.87)});
            let ink=if selected{INK}else{hue};
            let pos=vec2(x-41.,y-8.);
            let z=vec2(side*0.759,-0.651);
            let q=pos+z*17.;
            self.path(&[pos+Vec2::Y*14.,pos,q],4.,ink);
            self.tri(q+z*5.,q-z*5.+z.perp()*8.,q-z*5.-z.perp()*8.,ink);
            self.text(Speed,label,x+11.,y-9.,27.,ink,0.5,0.4);
            if high{self.text(Bold,&line,x,y+19.,17.,if selected{INK}else{LIGHT},0.5,0.4);}
            else{self.text(Jp,&line,x,y+18.,16.,if selected{INK}else{LIGHT},0.5,1.4);}
        }
        if d>0.{
            self.skew(x-46.,y+39.,92.,27.,2.,a(INK,0.82));
            self.text(Bold,&format!("{:0.0} m",d),x,y+52.,18.,LIGHT,0.5,0.23);
        }
        true
    }
}

