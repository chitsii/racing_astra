//! Short, measured tests on the same roads as the races. A mission has a
//! standing start, a finish plane and one scoring rule. Absolute centreline
//! coordinates make a course that crosses the circuit lap line unambiguous.
use crate::{
    car::{Car,DT,GRID,tune::PRESETS},profile::Profile,
    race::{Choice,Field,Setup,Mode,stamp},track::{Track,angle_wrap},
};
use serde::{Serialize,Deserialize};
#[cfg(test)]mod tests;

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Kind{Speed,Slalom,Stage,Drift,Hunt,Strike,Air,Distance,Flux}
use Kind::*;
impl Kind{
    pub fn title(self)->&'static str{match self{
        Speed=>"SPEED TRAP",Slalom=>"GATE RUSH",Stage=>"SPRINT",Drift=>"DRIFT ZONE",Hunt=>"PURSUIT",Strike=>"ROOF RUSH",
        Air=>"AIR SHOW",Distance=>"LONG JUMP",Flux=>"MAGNETIC RUN"
    }}
    pub fn objective(self)->&'static str{match self{
        Speed=>"フィニッシュラインの通過速度を競います。",
        Slalom=>"光のゲートを連続で通過し、得点を稼ぎます。",
        Stage=>"コーナーを攻略し、区間タイムを縮めます。",
        Drift=>"着地ドリフトで稼ぎ、立ち上がりで加点。",
        Strike=>"踏みつけか迎撃を１回決めて上位に入ろう。",
        Hunt=>"最後尾からライバルを抜いて上位を目指します。",
        Air=>"空中技をつなぎ、着地で得点を獲得します。",
        Distance=>"最も遠くまで飛んだジャンプの距離を競います。",
        Flux=>"反転区間での高速走行とパッド通過で加点。",
    }}
    pub fn advice(self,gas:&str,pad_boost:Option<&str>,slide:&str)->String{match self{
        Speed=>if let Some(boost)=pad_boost{format!("直線で {gas} と {boost} を長押し。")}else{format!("{gas} を２回、２回目は長押しでニトロ。")},
        Slalom=>"ゲート中央を高速で通過。連続成功で加点。".into(),
        Stage=>"接触は 1 回につき 2 秒加算。ラインの赤は減速の合図。".into(),
        Drift=>format!("{slide} で跳び、空中で左右どちらかを２回。"),
        Strike=>format!("相手の屋根を狙うか、真下から {slide} で迎撃。"),
        Hunt=>"前車の真後ろで加速。ニトロで一気に抜こう。".into(),
        Air=>format!("離陸後 {slide} を長押し。左右で技を変更。"),
        Distance=>if let Some(boost)=pad_boost{format!("ジャンプ台の手前から {boost} で加速。")}else{format!("台の手前で {gas} を２回、２回目は長押し。")},
        Flux=>"青い矢印を連続で踏んでボーナスを狙おう。".into(),
    }}
    pub fn value(self,x:f32)->String{
        if x<=0.{return "—".into()}
        match self{
            Speed=>format!("{x:0.1} km/h"),Distance=>format!("{x:0.1} m"),
            Stage=>stamp(x),Hunt|Strike=>format!("P{:02}",x as usize),
            _=>format!("{:0.0} PT",x.floor()),
        }
    }
    pub fn beats(self,a:f32,b:f32)->bool{
        a>0.&&(b==0.||if matches!(self,Stage|Hunt|Strike){a<b}else{a>b})
    }
}
#[derive(Clone,Copy)]
pub struct Mission{
    pub kind:Kind,pub title:&'static str,pub venue:usize,pub sky:usize,pub reverse:bool,
    pub model:usize,pub preset:usize,pub start:f32,pub length:f32,pub medals:[f32;3],
}
pub const PER_PAGE:usize=5;
pub const COUNT:usize=crate::track::TRACK_COUNT*PER_PAGE;
macro_rules! mission{
    ($kind:ident,$name:literal,$venue:literal,$sky:literal,$rev:literal,$model:literal,$tune:literal,$from:expr,$distance:literal,$a:literal,$b:literal,$c:literal)=>{
        Mission{kind:$kind,title:$name,venue:$venue,sky:$sky,reverse:$rev,model:$model,preset:$tune,start:$from as f32,length:$distance as f32,medals:[$a as f32,$b as f32,$c as f32]}
    }
}
pub const MISSIONS:[Mission;COUNT]=[
    mission!(Speed,"水平線へ",0,0,false,0,1,-164,574,290,350,395),
    mission!(Slalom,"波のリズム",0,1,false,1,0,-174,890,1280,1840,2180),
    mission!(Stage,"灯台を目指して",0,0,false,2,2,454,1250,21,17,15),
    mission!(Drift,"渚のダンス",0,1,false,2,0,623,1072,2400,6200,11800),
    mission!(Strike,"夕映えの追撃",0,1,false,0,1,-137,2230,3,2,1),

    mission!(Speed,"参道の疾走",1,3,false,1,1,-280,586,285,355,400),
    mission!(Slalom,"朱の回廊",1,1,false,3,2,152,962,1460,1960,2340),
    mission!(Stage,"霧の上り坂",1,2,false,3,4,569,1680,29,25,22.5),
    mission!(Drift,"峠の流儀",1,0,true,1,2,785,1610,3100,8400,15900),
    mission!(Hunt,"紅葉の下り",1,3,true,5,2,1836,2500,3,2,1),

    mission!(Speed,"埠頭のロケット",2,4,false,5,3,-133,698,320,380,420),
    mission!(Slalom,"光の航路",2,4,false,2,1,525,1170,1620,2360,2940),
    mission!(Stage,"真夜中の急行",2,5,true,1,4,800,1930,30,26,23.5),
    mission!(Drift,"雨のウォール",2,5,false,0,0,1315,1490,3000,7400,14700),
    mission!(Strike,"港の一番星",2,4,false,4,2,369,2590,3,2,1),

    mission!(Speed,"熱風",3,0,false,4,1,-145,391,270,315,345),
    mission!(Slalom,"砂岩のラビリンス",3,1,true,1,2,170,1010,1350,2040,2490),
    mission!(Stage,"赤い稜線",3,0,true,4,2,517,1700,25.5,22,19.8),
    mission!(Drift,"陽炎のヘアピン",3,1,false,5,2,208,1520,3820,9060,17400),
    mission!(Hunt,"峡谷の決闘",3,1,false,3,1,3,2350,3,2,1),

    mission!(Speed,"氷河を貫く矢",4,2,false,3,4,-271,589,300,385,445),
    mission!(Slalom,"極光の導き",4,4,false,0,2,565,1215,1710,2600,3090),
    mission!(Stage,"雪煙を越えて",4,5,false,1,4,1380,2100,31.5,27,24.5),
    mission!(Drift,"氷上のワルツ",4,2,true,3,4,1298,1685,3760,9690,18200),
    mission!(Hunt,"頂上への挑戦",4,0,true,4,2,-75,3140,3,2,1),

    mission!(Speed,"音速の夜",5,4,false,5,3,-310,1120,325,390,430),
    mission!(Slalom,"流れるテールランプ",5,5,true,4,4,0,1390,1810,2630,3280),
    mission!(Stage,"首都の鼓動",5,4,false,0,3,828,3000,39,33,29.5),
    mission!(Drift,"環状ドリフター",5,5,false,2,1,4212,1875,3500,9900,17100),
    mission!(Strike,"ラスト・ミッドナイト",5,4,false,5,3,-87,4850,3,2,1),

    mission!(Distance,"雲を突き抜けて",6,0,false,0,1,229,606,243,274,282),
    mission!(Air,"蒼天の曲芸師",6,1,false,1,3,77,1980,800,1350,1850),
    mission!(Stage,"逆風を越えて",6,2,true,4,4,122,2935,36,31,28.5),
    mission!(Air,"スターゲイザー",6,4,true,5,0,-176,4900,1480,2200,3380),
    mission!(Hunt,"夕陽のエース",6,1,false,0,3,-128,4590,3,2,1),

    mission!(Distance,"ダート発射台",7,0,false,3,1,-204,705,125,144,160),
    mission!(Stage,"水煙の中へ",7,2,false,1,4,471,2030,34,29,26.3),
    mission!(Drift,"砂塵と閃光",7,1,false,2,2,472,1135,3800,8700,14600),
    mission!(Air,"宙を舞うラリー",7,0,false,3,0,2460,1850,360,590,860),
    mission!(Strike,"泥まみれの王座",7,3,true,3,4,301,3600,3,2,1),

    mission!(Speed,"星を駆ける",8,4,false,4,3,-235,1075,420,475,530),
    mission!(Flux,"極性反転",8,4,false,0,3,-112,2050,1200,1750,2210),
    mission!(Stage,"流星軌道",8,1,true,1,1,27,5130,54,47,43),
    mission!(Flux,"無重力の虹",8,5,true,2,4,96,6480,5610,7610,9190),
    mission!(Strike,"銀河の頂点",8,4,false,4,3,-55,6370,3,2,1),

    mission!(Air,"翼を広げて",9,0,false,0,1,-143,1205,600,850,1160),
    mission!(Stage,"天上の神殿",9,1,false,1,2,1191,3030,36,31,28),
    mission!(Air,"黄金の翼",9,2,true,4,4,-121,4430,1090,1840,2410),
    mission!(Speed,"雲海ダイブ",9,0,false,5,1,-203,854,430,470,510),
    mission!(Hunt,"風を制する者",9,1,false,0,3,-182,6670,3,2,1),

    mission!(Air,"噴火口を越えろ",10,0,false,3,1,-178,2825,400,650,900),
    mission!(Drift,"火山灰の閃光",10,1,false,5,0,627,1550,3600,9490,16300),
    mission!(Stage,"溶岩の逆流",10,3,true,3,4,267,2190,34,29.5,27),
    mission!(Distance,"灼熱の飛躍",10,4,false,2,3,-207,943,148,163,172),
    mission!(Strike,"黒煙の中から",10,4,false,3,1,-122,5250,3,2,1),

    mission!(Speed,"重力加速",11,4,false,4,3,-251,1170,385,480,545),
    mission!(Flux,"回転する世界",11,0,false,5,1,44,2840,2270,3260,4100),
    mission!(Stage,"衛星軌道",11,5,true,0,4,-17,5430,62,54,48),
    mission!(Flux,"星間飛行",11,4,true,4,3,-192,7500,4500,6950,8630),
    mission!(Hunt,"最後の光",11,1,false,1,1,-189,7370,3,2,1),

    mission!(Speed,"滝を駆けて",12,0,false,4,3,-176,1122,370,455,521),
    mission!(Stage,"峡谷の分岐",12,1,true,1,4,-159,3524,42,36,33),
    mission!(Drift,"水しぶき",12,2,false,0,1,4267,1689,3780,9260,17600),
    mission!(Distance,"飛沫の向こうへ",12,3,false,5,3,3635,1120,279,310,324),
    mission!(Strike,"大瀑布の決戦",12,0,false,2,3,-123,7835,3,2,1),

    mission!(Air,"船団を越えて",13,2,false,2,1,-164,1366,765,1200,1560),
    mission!(Speed,"風の回廊",13,1,true,5,3,-136,788,460,512,574),
    mission!(Stage,"荒波の分岐",13,5,false,1,2,1488,3745,39,33,30.5),
    mission!(Air,"嵐の航路",13,3,false,0,4,3842,3506,1320,2010,2460),
    mission!(Hunt,"鋼鉄の翼",13,4,false,4,3,-182,8640,3,2,1),

    mission!(Speed,"天空高速",14,1,false,0,3,-195,1290,415,520,590),
    mission!(Flux,"王冠のらせん",14,0,false,4,1,1164,2700,2500,3680,4630),
    mission!(Stage,"ターミナル急降下",14,3,false,2,1,6547,3664,40,35,31.5),
    mission!(Flux,"逆さの天頂",14,5,true,1,2,3619,5200,2020,2770,3550),
    mission!(Strike,"メリディアン決戦",14,4,false,5,4,-190,10813,3,2,1),
];

impl Mission{
    pub fn count(&self)->usize{if matches!(self.kind,Hunt|Strike){GRID}else{1}}
    pub fn end(&self)->f32{self.start+self.length}
    pub fn stars(&self,value:f32)->usize{
        if value<=0.{return 0}
        self.medals.iter().filter(|&&par|!self.kind.beats(par,value)).count()
    }
    pub fn gate_count(&self)->usize{if self.kind==Slalom{(self.length/89.).round() as usize}else{0}}
    /// (absolute distance, centre offset, half width)
    pub fn gate(&self,i:usize,t:&Track)->(f32,f32,f32){
        let n=self.gate_count();
        let s=self.start+(i+1)as f32*self.length/(n+1)as f32;
        let side=[1.,-1.,1.,1.,-1.,-1.,1.,-1.][(i+2*self.venue)%8];
        let line=t.at(s).line*0.22;
        let delta=(1.62+self.venue as f32*0.19).min(t.half-3.1);
        (s,(line+side*delta).clamp(3.-t.half,t.half-3.),2.64-self.venue as f32*0.071)
    }
    pub fn place(&self,t:&Track,field:&mut Field){
        for i in 0..field.count{
            let offset=if i==0{0.}else{11.+(field.count-i-1)as f32*11.2};
            let lane=if i==0{0.}else{if i%2==0{2.17}else{-2.17}};
            field.cars[i].set_pose(t,self.start+offset,lane,0.);
            field.clock[i].start=0.;
        }
        field.sort();
    }
    pub fn value(&self,f:&Field)->f32{
        let a=f.challenge;
        match self.kind{
            Stage=>((f.clock[0].finish+a.penalty)*1000.).round()/1000.,
            Speed=>(a.speed*10.).round()/10.,
            Slalom|Drift|Air|Flux=>a.points.floor(),
            Distance=>(a.best*10.).round()/10.,
            Strike if f.cars[0].act.stomps==0&&f.cars[0].act.uppers==0=>0.,
            Hunt|Strike=>(f.rank(0)+1)as f32,
        }
    }
}
pub fn configure(id:usize,p:&Profile)->Setup{
    let m=MISSIONS[id];
    let src=p.setup.players[0];
    let mut c=if src.model==m.model{src}else{p.garage[m.model].unwrap_or(Choice{
        model:m.model,paint:[0,16,3,2,5,10][m.model],livery:[1,6,4,2,6,7][m.model],..Default::default()})};
    c.assist=src.assist;
    c.mods.tune=PRESETS[m.preset].1;
    Setup{rule:crate::race::Rule::Circuit,mode:Mode::Mission(id as u8),track:m.venue,reverse:m.reverse,weather:m.sky,laps:1,
        players:[c,Choice::default()],difficulty:0}
}
#[derive(Clone,Copy,Default,Debug,Serialize,Deserialize)]
pub struct Progress{
    pub points:f32,pub speed:f32,pub penalty:f32,pub furthest:f32,
    pub chain:usize,pub gate:usize,pub hits:usize,pub latest:i32,pub feedback:f32,
    pub angle:f32,pub drifting:bool,pub hold:f32,pub best:f32,pub peak:f32,
    pub styles:u8,pub pads:u16,pub drift_exits:u16,pub contact:u32,pub fresh_jump:bool,
}
impl Progress{
    pub fn update(&mut self,m:&Mission,t:&Track,c:&mut Car,old:f32){
        self.feedback=(self.feedback-DT).max(0.);
        self.speed=c.speed()*3.6;
        if m.kind==Stage{
            self.penalty=c.hits as f32*2.;
        }
        if m.kind==Slalom&&self.gate<m.gate_count(){
            let (s,l,width)=m.gate(self.gate,t);
            if c.s>=s{
                self.gate+=1;
                self.feedback=0.89;
                let d=(c.lane-l).abs();
                if d<width{
                    self.hits+=1;self.chain+=1;
                    let speed_bonus=((self.speed-120.)/2.15).clamp(0.,70.)as i32;
                    self.latest=(if d<0.965{168}else{88})+7*(self.chain.min(8)as i32-1)+speed_bonus;
                    self.points+=self.latest as f32;
                    c.energy=(c.energy+0.037).min(1.);
                }else{self.chain=0;self.latest=-1;}
            }
        }
        if matches!(m.kind,Distance|Air|Flux){self.stunts(m,t,c,old);}
        if m.kind==Drift{
            let beta=angle_wrap(c.vel.y.atan2(c.vel.x)-c.yaw).abs();
            self.angle=beta.to_degrees();
            let old=old.max(self.furthest+m.start);
            self.drifting=c.act.drifting()&&c.act.spin==0&&!c.flying()&&c.s>old&&self.speed>=46.&&c.contact_age>0.39&&c.invuln==0.&&
                (7.0..=65.).contains(&self.angle)&&c.lane.abs()<t.half+0.56;
            if self.drifting{
                self.latest=0;
                self.hold+=DT;
                self.feedback=0.66;
                self.peak=self.peak.max(self.angle);
                self.best=self.best.max(self.hold);
                self.chain=c.drift.tier() as usize;
                let curve=(t.turn(c.s,c.lane)*c.act.slide as f32*177.).clamp(0.,1.);
                let mult=(1.+0.28*self.chain as f32)*(c.speed()/32.).clamp(0.69,1.96)*(0.31+0.83*curve);
                self.points+=(c.s-old)*self.angle.min(42.)*0.61*mult;
            }else if self.feedback<=0.||c.contact_age<0.1{
                self.chain=0;self.hold=0.;
            }
            if c.drift.exits>self.drift_exits{
                self.drift_exits=c.drift.exits;
                if c.s>old&&self.hold>0.&&c.act.spin==0{
                    self.latest=[0,260,690,1280][c.drift.awarded as usize];
                    self.feedback=1.;
                    self.points+=self.latest as f32;
                }
                self.hold=0.;self.chain=0;
            }
        }
        self.points=self.points.min(999_999.);
        self.furthest=self.furthest.max(c.s-m.start);
    }
}

impl Progress{
    fn stunts(&mut self,m:&Mission,t:&Track,c:&Car,old:f32){
        let q=c.arc;
        let high=self.furthest+m.start;
        if m.kind==Flux{
            if self.contact!=c.hits{
                self.chain=0;self.contact=c.hits;
            }
            for pad in &t.features.pads{
                if t.delta(old,pad.at)<0.&&t.delta(c.s,pad.at)>=0.&&high<c.s{
                    self.gate+=1;
                    self.feedback=0.89;
                    if q.pads!=self.pads{
                        self.hits+=1;self.chain+=1;
                        self.latest=140+41*(self.chain as i32).min(6);
                        self.points+=self.latest as f32;
                    }else{
                        self.latest=-1;self.chain=0;
                    }
                }
            }
            self.pads=q.pads;
            let score=((self.speed-150.)/170.).clamp(0.,1.62);
            let upside=(0.53-t.frame_at(c.s,c.lane).u.y).clamp(0.,1.38);
            let dist=(c.s-high.max(old)).max(0.);
            self.drifting=score*upside>0.01&&dist>0.;
            if self.drifting{
                self.points+=dist*upside*score*(1.+0.08*self.chain.min(6)as f32);
                self.best+=dist;
            }
            return
        }
        if c.act.hop{return}
        if q.flight(){
            if q.launch>0.434{self.styles=0;self.fresh_jump=high<q.start+1.25;}
            let trick=q.trick;
            if trick!=0{self.styles|=1<<(trick+3);}
            self.peak=self.peak.max(q.max);
        }
        if q.land>1.997&&self.fresh_jump{
            self.fresh_jump=false;
            self.best=self.best.max(q.distance);
            self.chain=self.chain.max(q.turns as usize);
            self.gate+=1;
            if q.chain>0{self.hits+=1;}
            self.feedback=0.89;
            let n=q.turns as i32;
            let variety=(self.styles.count_ones()as i32-1).max(0).min((n-1).max(0));
            self.latest=n*151+n*n*27+if q.chain>0{210}else{0}+variety*77+(q.distance*0.43).floor()as i32;
            self.points+=self.latest as f32;
            self.styles=0;
        }
    }
}

