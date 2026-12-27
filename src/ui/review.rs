//! A single, optional debrief of a real collision. It opens an ordinary
//! replay, so pausing, seeking or following the other car works immediately.
use super::*;
use crate::{car::action::{COST,Clash},controls::bindings::Action::*};

impl Canvas {
    fn review_box(&self,g:&Game)->[f32;4]{
        let w=if g.field.count==2{512.}else{462.};
        [self.w-self.margin()-w,(self.h-1080.)*0.5+411.,w,136.]
    }

    pub fn on_review(&self,g:&Game,x:f32,y:f32)->bool{
        let [l,t,w,h]=self.review_box(g);
        (l..l+w).contains(&(x/self.px))&&(t..t+h).contains(&(y/self.px))&&g.exchange().is_some()
    }

    pub(super) fn review(&mut self,g:&Game){
        let [x,y,w,h]=self.review_box(g);
        let key=|k|g.key_name(k);
        let fit=|ui:&mut Self,msg:&str|22.*((w-50.)/ui.width(Jp,msg,22.,0.3)).min(1.);
        let Some(event)=g.exchange()else{
            if !g.profile.guide||g.field.count==2{return}
            let c=g.car();
            let msg=if c.act.hops==0{
                format!("１台分後ろで {} ＋ {}。屋根を狙おう",key(Gas),key(Jump))
            }else if c.drift.exits==0{
                let side=if g.pad{"LS".to_owned()}else{format!("{} か {}",key(Left),key(Right))};
                format!("空中で {side} を２回。着地してドリフト")
            }else{return};
            self.skew(x,y+48.,w,h-48.,7.,a(INK,0.8));
            self.text(Bold,"NEXT RUN",x+24.,y+73.,18.,ICE,0.,2.);
            let size=fit(self,&msg);
            self.text(Jp,&msg,x+24.,y+109.,size,LIGHT,0.,0.3);
            return
        };
        let (title,tone,advice)=match event.result{
            Clash::Stomp=>("踏みつけ成功",SUN,format!("跳ね返ったら {} でさらに空中加速",key(Gas))),
            Clash::Upper=>("ジャンプ迎撃成功",ICE,"攻撃を跳ね返して加速。次も燃料を 15% 残そう".into()),
            Clash::Crushed if event.airborne=>("空中で踏まれた",FIRE,"相手の影から横に抜けて着地しよう".into()),
            Clash::Crushed if event.fuel<COST=>("踏まれた",FIRE,format!("横にかわすか {} で減速して回避加速を狙おう",key(Brake))),
            Clash::Crushed=>("踏まれた",FIRE,format!("オレンジの影に重ねて {} で迎撃",key(Jump))),
            Clash::Launched=>("迎撃された",FIRE,"相手も跳んだら、横にずらして抜こう".into()),
            Clash::None=>return
        };
        self.skew(x,y,w,h,7.,a(INK,0.84));
        self.skew(x-5.,y,4.,h,7.,tone);
        self.text(Jp,title,x+26.,y+29.,23.,tone,0.,0.5);
        self.text(Jp,&format!("接触の 0.5 秒前　燃料 {}%",(100.*event.fuel).floor()as u32),
            x+w-23.,y+28.,18.,SILVER,1.,0.4);
        let size=fit(self,&advice);
        self.text(Jp,&advice,x+25.,y+69.,size,LIGHT,0.,0.3);
        self.skew(x+23.,y+94.,70.,28.,3.,LIGHT);
        self.text(Bold,if g.pad{"RS"}else{"TAB"},x+58.,y+108.,19.,INK,0.5,1.);
        self.text(Jp,"この攻防をスロー再生",x+109.,y+108.,20.,LIGHT,0.,0.6);
        self.text(Bold,"0.5 x",x+w-29.,y+108.,19.,tone,1.,1.);
    }

    pub(super) fn playback_data(&mut self,g:&Game,right:f32){
        let Some((speed,q))=g.replay.telemetry(g.focus,g.playhead)else{return};
        let tone=if q<COST{SUN}else{ICE};
        let y=127.;
        self.skew(right-298.,y-20.,298.,41.,4.,a(INK,0.75));
        self.text(Bold,&format!("{:.0} KM/H",speed),right-278.,y,19.,LIGHT,0.,0.6);
        self.text(Bold,&format!("FUEL   {}%",(q*100.).floor()as u32),right-13.,y,19.,tone,1.,0.6);
        self.skew(right-294.,y+22.,297.,5.,1.,a(INK,0.72));
        self.skew(right-294.,y+22.,297.*q.clamp(0.,1.),5.,1.,tone);
        self.rect(right-295.+297.*COST,y+20.,3.,10.,LIGHT);
        if g.review.is_some(){
            self.text(Jp,"攻防リプレイ",right,177.,20.,MINT,1.,0.6);
        }
    }
}

impl Canvas{
    pub fn on_retry(&self,x:f32,y:f32)->bool{
        let left=self.margin();
        (left-8.0..left+261.).contains(&(x/self.px))&&((self.h-58.)-y/self.px).abs()<27.
    }
    pub(super) fn practice_replay(&mut self,g:&Game,trial:&crate::game::retry::Attempt){
        use crate::game::retry::Stage::*;
        let x=self.margin();
        let car=&trial.field.cars[g.me];
        let y=self.h-185.;
        let waiting=trial.stage!=Driving;
        let gas=g.key_name(Gas);
        self.fade(0.,0.,self.w,275.,a(INK,0.87),a(INK,0.));
        self.skew(x+3.,60.,8.,90.,1.,MINT);
        self.text(Speed,"PRACTICE",x+27.,84.,56.,LIGHT,0.,1.2);
        let hint=if g.duel.link.is_some()&&g.duel.lobby.ready[1-g.me]{"相手が再戦を希望しています"}
            else if g.event.mode==Mode::Duel{"対戦後の個人練習　戦績は変わりません"}
            else{"直前の攻防を練習　記録は変わりません"};
        self.text(Jp,hint,x+26.,137.,21.,MINT,0.,0.5);
        let end=self.w-x;
        self.text(Speed,&format!("{:.0} KM/H",car.speed()*3.6),end,80.,45.,LIGHT,1.,1.5);
        self.tank(g,end-143.,17.);
        self.roof_view(g);
        if !waiting{
            self.air_message(g);
            self.footer(g,&[("ESC","START","レース結果に戻る")]);
            return;
        }
        let (title,col)=if trial.stage==Ready{
            ("走り直す",MINT)
        }else{match trial.outcome{
            Clash::Stomp=>("踏みつけ成功",SUN),
            Clash::Upper=>("迎撃成功",ICE),
            Clash::Launched=>("迎撃された",FIRE),
            Clash::Crushed=>("踏まれた",FIRE),
            Clash::None if trial.dodged=>("回避加速成功",MINT),
            Clash::None if trial.passed=>("追い抜いた",MINT),
            Clash::None if g.review.is_some_and(|e|!e.result.scored())=>("攻撃を回避",ICE),
            Clash::None=>("接触なし",LIGHT),
        }};
        let msg=if trial.stage==Ready{
            let jump=g.key_name(Jump);
            match g.review.map(|v|v.result){
                Some(Clash::Crushed) if trial.fuel<COST=>format!("{} を短く踏んで相手を前に逃がそう",g.key_name(Brake)),
                Some(Clash::Crushed)|Some(Clash::Upper)=>format!("相手の影に重ねて {} で迎撃",jump),
                Some(Clash::Launched)=>"相手が跳んだら横に抜けよう".into(),
                _=>format!("{} で跳び、相手の屋根を狙おう",jump)
            }
        }else{
            let d=trial.difference;
            let change=if d.abs()<0.05{"本番と同じ位置".to_owned()}else{
                format!("本番より {:.1} m {}",d.abs(),if d>0.{"前"}else{"後ろ"})
            };
            format!("{change}　相手より {:.1} m {}",trial.gap.abs(),if trial.gap>=0.{"前"}else{"後ろ"})
        };
        self.fade(0.,y-235.,self.w,427.,a(INK,0.),a(INK,0.84));
        self.text(Jp,title,x,y-76.,47.,col,0.,1.);
        self.text(Jp,&msg,x,y-15.,24.,LIGHT,0.,0.3);
        let label=if trial.waiting_release{"離してからもう一度"}else if trial.stage==Ready{"スタート"}else{"もう一度"};
        self.footer(g,&[(gas,gas,label),("ESC","START","レース結果に戻る")]);
    }
}

/// Input annotation for the recorded demonstration, outside the game HUD.
#[cfg(test)]
impl Canvas{
    pub(crate) fn drive_caption(&mut self,trial:usize,label:&str,gas:bool,(key,down):(&str,bool),left:bool){
        let x=if left{self.margin()+523.}else{self.w-self.margin()};let y=self.h-66.;
        self.skew(x-523.,y-39.,523.,78.,6.,a(INK,0.91));
        self.skew(x-523.,y-39.,5.,78.,5.,FIRE);
        self.text(Speed,&format!("0{}",trial+1),x-500.,y,44.,LIGHT,0.,1.3);
        self.text(Jp,label,x-428.,y,26.,LIGHT,0.,0.4);
        for (s,l,w,on,cl) in [("W",x-203.,57.,gas,FIRE),(key,x-136.,114.,down,ICE)]{
            self.skew(l,y-24.,w,48.,4.,if on{cl}else{a(SILVER,0.21)});
            self.text(Bold,s,l+w*0.5,y,26.,if on{INK}else{SILVER},0.5,0.7);
        }
    }
}
