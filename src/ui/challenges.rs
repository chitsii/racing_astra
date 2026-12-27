use super::*;
use crate::controls::bindings::Action::{Gas,Boost,Jump};
use crate::{challenge::{Mission,MISSIONS,Kind},game::weather_name};
use attack::TINT;
const TIER:[&str;4]=["FINISH","BRONZE","SILVER","GOLD"];
impl Canvas{
    fn standards(&mut self,m:&Mission,best:f32,x:f32,y:f32,w:f32){
        let earned=m.stars(best);
        for j in 0..3{
            let tier=3-j;
            let v=y+54.*j as f32;
            self.rect(x,v-26.,w,1.5,a(GREY,0.24));
            self.medal(vec2(x+16.,v),16.,tier);
            self.text(Bold,TIER[tier],x+47.,v,21.,TINT[tier],0.,1.8);
            self.text(Bold,&m.kind.value(m.medals[tier-1]),x+w-47.,v,26.,LIGHT,1.,0.2);
            if earned>=tier{
                let p=vec2(x+w-18.,v);
                self.path(&[p+vec2(-10.,0.),p+vec2(-3.,6.),p+vec2(10.,-7.)],3.5,MINT);
            }
        }
    }
    fn totals(&mut self,g:&Game,x:f32,y:f32){
        let mut tally=[0;4];
        for (i,m) in MISSIONS.iter().enumerate(){tally[m.stars(g.profile.challenges[i])]+=1;}
        self.text(Bold,"MEDALS",x-362.,y,19.,GREY,1.,2.);
        for j in 0..3{
            let px=x-300.+111.*j as f32;
            self.medal(vec2(px,y),18.,3-j);
            self.text(Bold,&format!("{:02}",tally[3-j]),px+30.,y,28.,LIGHT,0.,0.6);
        }
    }
    pub(super) fn missions(&mut self,g:&Game){
        self.menu_base(g);let m=self.margin();
        let x=m-25.*(1.-ease(g.age/0.19));
        let y=(self.h-1080.)*0.5;
        let id=g.profile.selected_mission;
        let task=MISSIONS[id];let level=id/5;
        let right=self.w-x;
        self.titlemark(x,y+68.,30.);
        self.text(Speed,"CHALLENGES",x,y+173.,89.,LIGHT,0.,1.);
        self.text(Jp,"チャレンジ",x+458.,y+189.,22.,SILVER,0.,1.);
        self.shade(right-590.,y+48.,631.,83.,a(INK,0.),a(INK,0.813));
        self.totals(g,right-10.,y+90.);
        self.text(Bold,&format!("{:02}    /    {}",level+1,COURSES[level].to_uppercase()),x+3.,y+274.,25.,LIGHT,0.,2.);
        for i in 0..COURSES.len(){
            let step=255./COURSES.len()as f32;
            self.skew(x+351.+step*i as f32,y+270.,step-5.,7.,1.,if level==i{FIRE}else{a(GREY,0.84)});
        }
        let rows=g.rows();
        for (i,row) in rows[..5].iter().enumerate(){
            let k=level*5+i;let earned=MISSIONS[k].stars(g.profile.challenges[k]);
            let on=g.selected==i;
            let x=x+if on{ease(g.cursor_age/0.134)*11.}else{0.};
            let v=y+364.+88.*i as f32;
            self.skew(x,v-40.,610.,80.,6.,if on{FIRE}else{a(PANEL,0.83)});
            if on{self.skew(x-12.,v-40.,4.,80.,6.,FIRE);}
            self.text(Speed,&format!("{:02}",k+1),x+23.,v,42.,if on{LIGHT}else{GREY},0.,0.2);
            self.text(Jp,row.name,x+101.,v-11.,23.,LIGHT,0.,0.5);
            self.text(Bold,row.alt,x+103.,v+18.,16.,if on{LIGHT}else{GREY},0.,2.);
            if earned>0{
                self.medal(vec2(x+551.,v),26.,earned);
            }else{
                self.arc(vec2(x+551.,v),17.,0.,std::f32::consts::TAU,2.3,a(LIGHT,0.42));
            }
            self.hits.push(Hit{rect:[x,v-40.,610.,80.],row:i,adjust:false});
        }
        self.row(g,&rows[5],5,[x,y+817.,610.,59.]);
        self.row(g,&rows[6],6,[x,y+885.,610.,59.]);
        let w=577.;let h=555.;
        let p=right-w;let q=y+359.;
        self.skew(p,q,w,h,5.,a(INK,0.882));
        let l=p+34.;let r=right-34.;
        self.text(Speed,task.kind.title(),l,q+54.,53.,LIGHT,0.,0.1);
        self.text(Bold,&format!("{:0.2} KM",task.length*0.001),r,q+62.,22.,MINT,1.,0.6);
        self.text(Jp,task.kind.objective(),l,q+123.,20.,LIGHT,0.,0.2);
        self.text(Jp,&task.kind.advice(g.key_name(Gas),g.pad.then(||g.key_name(Boost)),g.key_name(Jump)),l,q+161.,19.,SILVER,0.,0.);
        let b=g.profile.challenges[id];
        self.standards(&task,b,l,q+231.,r-l);
        self.rect(l,q+367.,r-l,1.,a(GREY,0.46));
        self.text(Bold,"PERSONAL BEST",l,q+406.,21.,MINT,0.,1.1);
        self.text(Bold,&task.kind.value(b),r,q+405.,29.,LIGHT,1.,0.1);
        self.text(Bold,SPECS[task.model].name,l,q+473.,27.,LIGHT,0.,1.1);
        self.text(Jp,&format!("{}  /  {}",if task.reverse{"逆走"}else{"順走"},weather_name(task.venue,task.sky)),r,q+474.,21.,SILVER,1.,0.7);
        let memo=match task.kind{
            Kind::Speed=>"最後の 500 m は自動ブレーキ OFF",
            Kind::Slalom=>"ゲートの間をマシンの中心で通過",
            Kind::Stage=>"巻き戻しを使ってラインを磨こう",
            Kind::Drift=>"カーブに沿って滑り、ハンドルを戻して加速",
            Kind::Strike=>"攻撃を決めてからゴール。勝てばゴールド",
            Kind::Hunt=>"接触のない追い抜きで燃料回復",
            Kind::Distance=>"台の直前にある青いパッドを踏もう",
            Kind::Air if !matches!(task.venue,9|13)=>"ゆっくり飛ぶと回転できる時間が長くなる",
            Kind::Air=>"技の組み合わせとリング通過で加点",
            Kind::Flux=>"時速 150 km を超えて反転区間に進入",
        };
        self.text(Jp,memo,l,q+518.,19.,SUN,0.,0.4);
        self.footer(g,&[("ENTER","A","決定"),("W  S","U  D","選択"),("Q  E","LB  RB","エリア"),("H","VIEW","全画面で見る"),("ESC","B","戻る")]);
    }
    pub(super) fn challenge_hud(&mut self,g:&Game,x:f32){
        let m=g.event.mission().unwrap();
        let f=&g.field;
        let elapsed=f.time().max(0.);
        let status=f.challenge;
        let c=&f.cars[0];
        let value=if m.kind==Kind::Stage{elapsed+status.penalty}else{m.value(f)};
        let score=if m.kind==Kind::Strike{format!("P{:02}",f.rank(0)+1)}else{m.kind.value(value)};
        let w=339.;
        self.shade(x-16.,29.,w+74.,171.,a(INK,0.67),a(INK,0.));
        self.text(Bold,m.kind.title(),x,55.,23.,SILVER,0.,2.);
        self.text(Speed,&score,x-3.,106.,63.,LIGHT,0.,0.1);
        let extra=match m.kind{
            Kind::Speed=>format!("TOP    {:0.0}  km/h",g.best_speed),
            Kind::Distance=>format!("FLIGHT    {:0.1} m",c.arc.distance),
            Kind::Air=>format!("TRICKS    {}      RINGS    {}",c.arc.tricks,status.hits),
            Kind::Flux=>format!("PADS    {} / {}      CHAIN    {}",status.hits,status.gate,status.chain),
            Kind::Strike=>if value==0.{"HITS    0 / 1".into()}else{format!("HITS    {} / 1    OK",c.act.stomps.saturating_add(c.act.uppers))},
            Kind::Hunt=>format!("{}  /  {}    POSITION",f.rank(0)+1,f.count),
            Kind::Stage=>format!("PENALTY   +{:0.0} s",status.penalty),
            Kind::Slalom=>format!("GATES    {:02} / {:02}      CHAIN   {:02}",status.hits,m.gate_count(),status.chain),
            Kind::Drift=>format!("ANGLE   {:02}°    {:0.1} s    x{:0.2}",status.angle.min(99.)as u32,status.hold,1.+0.28*status.chain as f32),
        };
        self.text(Bold,&extra,x,164.,22.,if m.kind==Kind::Strike{if value>0.{MINT}else{SUN}}else if status.drifting||status.chain>0{MINT}else{SILVER},0.,0.9);
        let r=self.w-x;let l=r-w;
        let remaining=(m.end()-c.s).max(0.);
        self.shade(l-42.,30.,w+60.,124.,a(INK,0.),a(INK,0.69));
        self.text(Jp,m.title,r,49.,21.,LIGHT,1.,0.5);
        self.skew(l,79.,w,7.,2.,a(SILVER,0.47));
        self.skew(l,79.,w*(1.-remaining/m.length).clamp(0.,1.),7.,2.,FIRE);
        self.text(Bold,&format!("{:0.0} m",remaining),r,120.,25.,LIGHT,1.,0.5);
        self.text(Bold,"FINISH",l,119.,19.,GREY,0.,1.5);
        let tier=if m.kind==Kind::Stage{m.stars(value.max(0.1)).max(1)}else{(m.stars(value)+1).min(3)};
        self.skew(l+86.,151.,w-86.,53.,3.,a(INK,0.78));
        self.medal(vec2(l+118.,178.),17.,tier);
        self.text(Bold,&m.kind.value(m.medals[tier-1]),r-18.,178.,26.,TINT[tier],1.,0.56);
        if g.profile.hud==0{
            self.map(g,x);
            if g.profile.guide&&g.field.time()>0.5{self.note(g);}
            if !matches!(m.kind,Kind::Slalom|Kind::Drift){self.alerts(g);}else{self.air_message(g);}
        }
        if g.rewind.active{return}
        let cx=self.w*0.5;
        if matches!(m.kind,Kind::Air|Kind::Flux)&&status.feedback>0.{
            let label=if status.latest<=0{"MISS".to_string()}else{format!("+{} PT",status.latest)};
            let tint=if status.latest>0{MINT}else{SUN};
            self.opacity=(status.feedback*3.).min(1.);
            self.skew(x,195.,177.,46.,4.,a(INK,0.75));
            self.text(Speed,&label,x+88.,217.,32.,tint,0.5,1.);
            self.opacity=1.;
        }
        if m.kind==Kind::Slalom&&status.feedback>0.{
            self.opacity=(status.feedback*4.).min(1.);
            let msg=if status.latest<0{"MISS".to_owned()}else{format!("{}   +{}",if status.latest-7*(status.chain.min(8)as i32-1)>=168{"PERFECT"}else{"GATE"},status.latest)};
            self.skew(cx-148.,self.h*0.738,296.,57.,4.,a(INK,0.79));
            self.text(Speed,&msg,cx,self.h*0.738+28.,40.,if status.latest>0{MINT}else{SUN},0.5,1.);
            self.opacity=1.;
        }
        if m.kind==Kind::Drift&&status.feedback>0.{
            self.opacity=(status.feedback*4.).min(1.);
            let s=if status.drifting{"DRIFT".to_owned()}else if status.latest>0{format!("+{}",status.latest)}else{"LINK".into()};
            self.skew(cx-189.,self.h*0.755,378.,76.,5.,a(INK,0.83));
            self.text(Speed,&s,cx-158.,self.h*0.755+34.,48.,MINT,0.,1.);
            self.text(Speed,&format!("{:0.0} PT",status.points.floor()),cx+156.,self.h*0.755+34.,44.,LIGHT,1.,0.1);
            let progress=if status.latest>0{1.}else{c.drift.charge/3.};
            self.skew(cx-194.,self.h*0.755+76.,378.*progress,6.,1.,MINT);
            self.opacity=1.;
        }
        if elapsed<0.1&&f.time()< -0.8&&!g.profile.first_run{
            let txt=&m.kind.advice(g.key_name(Gas),g.pad.then(||g.key_name(Boost)),g.key_name(Jump));
            let w=self.width(Jp,txt,22.,0.4)+65.;
            self.skew(cx-w*0.5,self.h-143.,w,53.,4.,a(INK,0.86));
            self.text(Jp,txt,cx,self.h-117.,22.,LIGHT,0.5,0.4);
        }
    }
    pub(super) fn challenge_flag(&mut self,g:&Game,m:&Mission){
        let value=m.value(&g.field);let tier=m.stars(value);
        let cx=self.w*0.5;
        let k=ease(g.finish_age/0.248);self.opacity=k;
        self.rect(0.,0.,self.w,106.*k,INK);
        self.rect(0.,self.h-106.*k,self.w,106.*k,INK);
        let x=cx-20.*(1.-k);
        if tier>0{
            self.medal(vec2(x-134.,51.),33.,tier);
        }
        self.text(Speed,TIER[tier],x,50.,69.,TINT[tier],0.5,2.);
        self.text(Speed,&m.kind.value(value),cx,self.h-55.,57.,LIGHT,0.5,0.9);
        self.opacity=1.;
    }
    pub(super) fn challenge_result(&mut self,g:&Game){
        self.menu_base(g);
        let Mode::Mission(id)=g.event.mode else{return};
        let m=MISSIONS[id as usize];let f=&g.field;
        let x=self.margin();let y=(self.h-1080.)*0.5;
        let value=m.value(f);let tier=m.stars(value);
        self.text(Bold,&format!("CHALLENGE    {:02}    /    {}",id+1,m.kind.title()),x,y+89.,21.,SILVER,0.,2.);
        let title=if tier>0{TIER[tier]}else{"TRY AGAIN"};
        let col=if tier>0{TINT[tier]}else{LIGHT};
        let d=if tier>0{135.}else{0.};
        if tier>0{self.medal(vec2(x+52.,y+204.),61.*ease(g.age/0.29),tier);}
        self.text(Speed,title,x+d,y+192.,121.,col,0.,1.);
        self.text(Jp,m.title,x,y+319.,30.,LIGHT,0.,0.72);
        let score=if m.kind==Kind::Strike&&value==0.{format!("P{:02}",f.rank(0)+1)}else{m.kind.value(value)};
        self.text(Speed,&score,x,y+409.,94.,LIGHT,0.,0.3);
        let w=546.;
        self.skew(x-10.,y+488.,w+32.,190.,7.,a(PANEL,0.77));
        self.standards(&m,value,x+15.,y+529.,w-16.);
        self.text(Bold,if g.record{"NEW RECORD"}else{"PERSONAL BEST"},x,y+734.,24.,if g.record{MINT}else{SILVER},0.,1.);
        self.text(Bold,&m.kind.value(g.profile.challenges[id as usize]),x+w,y+734.,29.,LIGHT,1.,0.);
        let p=f.challenge;
        let stat=match m.kind{
            Kind::Stage=>format!("走行タイム   {}    /    ペナルティ  +{:0.0} 秒",stamp(f.time().min(f.clock[0].finish)),p.penalty),
            Kind::Strike if value==0.=>"踏みつけか迎撃を１回決めてからゴールしよう。".into(),
            Kind::Strike=>format!("踏みつけ   {} 回    /    迎撃   {} 回",g.car().act.stomps,g.car().act.uppers),
            Kind::Hunt=>format!("クリーンパス  {} 回    /    最高速度  {:0.0} km/h",f.skill[0].total,g.best_speed),
            Kind::Speed=>format!("通過タイム   {}    /    最高速度  {:0.0} km/h",stamp(f.clock[0].finish),g.best_speed),
            Kind::Slalom=>format!("ゲート通過  {} / {}    /    走行タイム   {}",p.hits,m.gate_count(),stamp(f.clock[0].finish)),
            Kind::Drift=>format!("最大角度   {:0.0}°    /    ドリフト加速   {} 回",p.peak,p.drift_exits),
            Kind::Distance=>format!("最高高度   {:0.1} m    /    最高速度   {:0.0} km/h",p.peak,g.best_speed),
            Kind::Air=>format!("最高連続技   {} 回    /    最長飛距離   {:0.1} m",p.chain,p.best),
            Kind::Flux=>format!("パッド   {} / {}    /    ボーナス区間   {:0.0} m",p.hits,p.gate,p.best),
        };
        self.text(Jp,&stat,x,y+804.,21.,SILVER,0.,0.58);
        self.totals(g,self.w-x,y+91.);
        for (i,r) in g.rows().iter().enumerate(){
            let px=x+291.*i as f32;
            self.skew(px,y+889.,274.,66.,5.,if i==g.selected{FIRE}else{a(PANEL,0.88)});
            self.text(Jp,r.name,px+137.,y+922.,23.,LIGHT,0.5,0.4);
            self.hits.push(Hit{row:i,rect:[px,y+889.,274.,66.],adjust:false});
        }
        self.footer(g,&[("ENTER","A","決定"),("A  D","L  R","選択"),("ESC","B","種目一覧")]);
    }
}
