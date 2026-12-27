use super::*;
use crate::{race::{DRIVERS,POINTS},game::LEVELS};
impl Canvas{
    pub(super) fn results(&mut self,g:&Game){
        let x=self.margin();let y=(self.h-1080.)*0.5;
        let f=&g.field;let id=g.me;let timer=f.clock[id];
        let cup=g.event.mode==Mode::Cup;let trial=g.event.mode==Mode::Trial;let duel=g.event.mode==Mode::Duel;
        let race_rule=g.event.rule!=Rule::Circuit;
        let cuts=g.event.rule==Rule::Knockout;
        let winner=f.rank(id)==0&&!trial;
        let final_cup=cup&&g.last_round();
        let label=if g.car().out_tick>0{"KNOCKED OUT"}else if final_cup{"GRAND TOUR"}else if winner{"VICTORY"}else if trial&&g.record{"NEW RECORD"}else{"RESULTS"};
        self.shade(0.,0.,913.,self.h,a(INK,0.97),a(INK,0.82));
        self.shade(913.,0.,410.,self.h,a(INK,0.82),a(INK,0.));
        self.fade(0.,0.,self.w,210.,a(INK,0.62),a(INK,0.));
        self.fade(0.,self.h-280.,self.w,280.,a(INK,0.),a(INK,0.63));
        let top=if cup{format!("ROUND   0{} / 0{}     {}",g.stage+1,g.rounds().len(),LEVELS[g.event.difficulty])}else if race_rule{format!("{}    /    {}",g.event.mode.label(),g.event.rule.heading())}else{g.event.mode.label().to_owned()};
        self.text(Bold,&top,x,y+83.,22.,SILVER,0.,1.6);
        self.text(Speed,label,x-4.,y+174.,if cuts&&g.car().out_tick>0{116.}else{137.},if winner||final_cup&&g.cup_order[0]==0{FIRE}else{LIGHT},0.,2.);
        let mut order=f.order;
        if final_cup{order=g.cup_order;}
        let mut pos=order.iter().position(|&who|who==id).unwrap_or(0);
        if trial{pos=0;}
        let sub=if final_cup{"シリーズ総合順位".to_string()}else{
            format!("{}     /     {} LAP{}",LOCATIONS[g.event.track],g.event.laps,if g.event.laps==1{""}else{"S"})
        };
        self.text(Jp,&sub,x,y+273.,23.,LIGHT,0.,1.);
        if trial{
            self.trial_report(g,x,y);
        }else{
            for (tag,dx) in [("POS",5.),("DRIVER",96.),("MACHINE",320.),(if final_cup{"FINAL"}else{"TIME"},591.)]{
                self.text(Bold,tag,x+dx,y+345.,18.,GREY,0.,2.);
            }
            if cup||race_rule{self.text(Bold,if cuts{"CUT"}else if g.event.rule==Rule::Breakline{"JUMP"}else if g.event.rule==Rule::Rush{"GET"}else{"PTS"},x+763.,y+345.,18.,GREY,0.,2.);}
            for (i,&who) in order.iter().take(f.count).enumerate(){
                let y=y+398.+56.*i as f32;
                let me=who==id;let col=if me{LIGHT}else{SILVER};
                let car=f.cars[who];let tm=f.clock[who].finish;
                let time=if car.out_tick>0{stamp(car.out_tick as f32*crate::car::DT)}else if cuts&&tm<=0.&&g.car().out_tick>0{"IN RACE".into()}else if tm>0.{stamp(tm)}else if duel{"DNF".into()}else{format!("+ {:0.0} m",(g.event.laps as f32*g.track.len-car.s).max(0.))};
                let name=if duel{if me{"YOU"}else{"RIVAL"}}else{DRIVERS[who]};
                self.skew(x,y-24.,if cup||race_rule{831.}else{740.},48.,4.,if me{FIRE}else{a(PANEL,0.76)});
                self.text(Bold,&format!("{:02}",i+1),x+18.,y,24.,col,0.,0.);
                self.text(Bold,name,x+96.,y,23.,col,0.,1.);
                let chip=PAINTS[car.paint].0;
                self.skew(x+320.,y-8.,24.,16.,2.,chip);
                self.text(Book,SPECS[car.model].name,x+356.,y,24.,col,0.,0.);
                self.text(Bold,&time,x+713.,y,23.,col,1.,0.8);
                if cup{
                    self.text(Bold,&format!("{}",if final_cup{g.points[who]}else{POINTS[i]}),x+805.,y,24.,col,1.,0.);
                }else if cuts{
                    let gate=if car.out_tick>0{format!("{:02}",f.count-i)}else{"–".into()};
                    self.text(Bold,&gate,x+805.,y,23.,col,1.,0.7);
                }else if race_rule{
                    let points=if let Some(l)=&f.special.lines{l.racers[who].vaults as u16}
                        else if g.event.rule==Rule::Battle{f.special.points[who]as u16}else{f.special.charges[who].hits};
                    self.text(Bold,&points.to_string(),x+805.,y,25.,col,1.,0.8);
                }
            }
            if g.event.rule==Rule::Battle{self.gate_report(g,x,y);}
            if duel{self.rematch_result(g,x,y);}
            if cup&&!final_cup{
                let place=g.cup_order.iter().position(|&v|v==0).unwrap();
                self.text(Jp,&format!("総合 {} 位    {} PT    ／    次戦 {} 番手スタート",place+1,g.points[0],g.cup_order.len()-place),x+830.,y+273.,21.,MINT,1.,0.);
            }
        }
        let right=self.w-x;
        if !trial{
            self.text(Speed,&format!("P{:02}",pos+1),right,y+122.,122.,LIGHT,1.,1.);
            self.battle_report(g,right,y);
            self.review(g);
        }
        if !trial&&timer.best<=0.&&g.best_speed>0.{
            self.text(Bold,"TOP SPEED",right,y+810.,21.,SILVER,1.,2.);
            self.text(Speed,&format!("{:.0} KM/H",g.best_speed),right,y+860.,62.,LIGHT,1.,1.);
        }else{
        self.text(Bold,if trial{"TOTAL TIME"}else if g.record{"NEW BEST LAP"}else{"BEST LAP"},right,y+810.,21.,if !trial&&g.record{MINT}else{SILVER},1.,2.);
        self.text(Speed,&stamp(if trial{timer.finish}else{timer.best}),right,y+860.,62.,LIGHT,1.,1.);
        }
        let rows=g.rows();
        let w=if duel&&rows.len()<3{440.}else if rows.len()==4{277.}else{314.};
        for (i,r) in rows.iter().enumerate(){
            let cx=x+i as f32*(w+18.);
            let cy=y+907.;
            let active=g.selected==i;
            self.skew(cx,cy-32.,w,64.,6.,if active{FIRE}else{a(PANEL,0.85)});
            self.text(Jp,r.name,cx+w*0.5,cy,24.,LIGHT,0.5,1.);
            self.hits.push(Hit{rect:[cx,cy-32.,w,64.],row:i,adjust:false});
        }
        self.footer(g,&[("ENTER","A","決定"),("ESC","B","メインメニュー")]);
    }

    pub(super) fn records(&mut self,g:&Game){
        self.rect(0.,0.,self.w,self.h,a(INK,0.85));
        let p=&g.profile;let x=self.margin();let y=(self.h-1080.)*0.5;
        self.text(Speed,"RECORDS",x,y+141.,112.,LIGHT,0.,1.);
        let span=(self.w-x*2.).min(1850.);
        for (i,(label,val)) in [
            ("参戦数",p.races.to_string()),("優勝",p.wins.to_string()),
            ("走行距離",format!("{:0.1} km",p.km)),("最高速",format!("{:0.0} km/h",p.best_kph)),
            ("ツアー最高得点",format!("{} PT",p.cup.iter().max().unwrap()))
        ].iter().enumerate(){
            let l=x+span*i as f32/5.;
            self.text(Jp,label,l,y+262.,23.,SILVER,0.,1.);
            self.text(Speed,val,l,y+322.,61.,LIGHT,0.,1.);
        }
        self.text(Bold,&format!("{:02}  /  {:02}",g.record_page+1,Profile::PAGES),x+span,y+436.,24.,LIGHT,1.,2.);
        self.footer(g,&[("LEFT   RIGHT","LB  RB","ページ切替"),("ESC","B","戻る")]);
        if g.record_page==Profile::PAGES-1{return self.tour_table(g,x,y,span)}
        let trial=g.record_page>=Profile::LAP_PAGES;
        if trial{
            let mut count=[0;5];
            for track in 0..crate::track::TRACK_COUNT{
                for rev in [false,true]{
                    for weather in 0..crate::race::SKIES{
                        let v=p.ghost[Profile::record(track,rev,weather)];
                        count[crate::game::attack::medal(crate::game::attack::goals(track,rev,weather),v)]+=1;
                    }
                }
            }
            for k in 1..=4{
                let at=x+390.+(k-1)as f32*136.;
                self.medal(vec2(at,y+436.),21.,k);
                self.text(Bold,&format!("{:02}",count[k]),at+33.,y+436.,26.,LIGHT,0.,1.);
            }
        }
        self.text(Bold,if trial{"TIME ATTACK   /   MEDALS"}else{"PERSONAL BEST    /    LAP"},x,y+436.,24.,MINT,0.,2.);
        let dx=(span-262.)/crate::race::SKIES as f32;
        for (i,label) in crate::game::WEATHERS.iter().enumerate(){self.text(Jp,label,x+262.+dx*i as f32,y+501.,21.,SILVER,0.,2.);}
        for i in 0..6{
            let l=y+569.+i as f32*65.;
            let route=(g.record_page%Profile::LAP_PAGES)*3+i/2;
            if route>=crate::track::TRACK_COUNT{break}
            self.rect(x,l-33.,span,1.,a(LIGHT,0.22));
            let title=crate::track::per_course(["アズーラ海岸","霧雨峠","ルミア港","レッドメサ峡谷","ノールリス雪原","みらい環状線","スカイブレイク","ワイルドファイア","インバージョン","ゼファー","カルデラ","クエーサー","カスケード","タイフーン","メリディアン"])[route];
            self.text(Jp,title,x,l,22.,LIGHT,0.,1.);
            self.text(Jp,if i%2==0{"順走"}else{"逆走"},x+194.,l,19.,GREY,0.,1.);
            for k in 0..crate::race::SKIES{
                let key=Profile::record(route,i%2==1,k);
                let v=if trial{p.ghost[key]}else{p.best[key]};
                let tier=crate::game::attack::medal(crate::game::attack::goals(route,i%2==1,k),v);
                let at=x+262.+k as f32*dx;
                if trial&&tier>0{self.medal(vec2(at+11.,l),14.,tier);}
                self.text(Bold,&stamp(v),at+if trial{32.}else{0.},l,26.,if v>0.{LIGHT}else{GREY},0.,1.);
            }
        }
    }
    fn tour_table(&mut self,g:&Game,x:f32,y:f32,span:f32){
        use crate::race::SERIES;
        self.text(Bold,"GRAND TOUR    /    BEST POINTS",x,y+436.,24.,MINT,0.,2.);
        let dx=(span-440.)/LEVELS.len()as f32;
        self.text(Jp,"シリーズ",x,y+493.,20.,GREY,0.,1.);
        self.text(Jp,"満点",x+333.,y+493.,20.,GREY,0.,1.);
        for (k,name) in LEVELS.iter().enumerate(){
            self.text(Jp,name,x+440.+dx*k as f32,y+493.,20.,SILVER,0.,1.);
        }
        for (i,&(name,routes)) in SERIES.iter().enumerate(){
            let mid=y+549.+i as f32*53.;
            let max=routes.len()as i32*POINTS[0];
            self.rect(x,mid-26.,span,1.,a(LIGHT,0.2));
            self.text(Jp,name,x,mid,23.,LIGHT,0.,0.67);
            self.text(Bold,&format!("{max} PT"),x+333.,mid,21.,GREY,0.,0.6);
            for j in 0..LEVELS.len(){
                let v=g.profile.cup[i*LEVELS.len()+j];
                let s=if v==0{"–".to_owned()}else{format!("{v} PT")};
                let at=x+440.+dx*j as f32;
                if v==max{self.medal(vec2(at+13.,mid),13.,3);}
                self.text(Bold,&s,at+if v==max{33.}else{0.},mid,23.,if v==max{SUN}else if v>0{LIGHT}else{GREY},0.,0.7);
            }
        }
    }
    fn battle_report(&mut self,g:&Game,right:f32,y:f32){
        let c=&g.field.cars[g.me];
        let compare=g.field.count==2;
        let w=if compare{512.}else{462.};
        let x=right-w;
        let y=y+559.;
        self.skew(x,y,w,205.,7.,a(INK,0.79));
        self.skew(x-5.,y,4.,205.,7.,ICE);
        self.text(Bold,"BATTLE",x+30.,y+29.,20.,ICE,0.,2.);
        self.text(Bold,"YOU",right-if compare{137.}else{36.},y+29.,18.,LIGHT,1.,1.);
        if compare{self.text(Bold,"RIVAL",right-28.,y+29.,18.,SILVER,1.,1.);}
        let stats=|c:&crate::car::Car|[c.act.stomps,c.act.uppers,c.act.taken,c.act.evade.count,c.drift.exits as u16];
        let human=stats(c);
        let rival=stats(&g.field.cars[1-g.me.min(1)]);
        for (i,title) in ["踏みつけ","ジャンプ迎撃","スピンした回数","回避加速","ドリフト加速"].iter().enumerate(){
            let k=y+60.+i as f32*31.7;
            self.text(Jp,title,x+27.,k,22.,LIGHT,0.,0.6);
            let tint=if human[i]==0{SILVER}else if i==2{SUN}else{MINT};
            self.text(Bold,&human[i].to_string(),right-if compare{138.}else{37.},k,25.,tint,1.,0.7);
            if compare{self.text(Book,&rival[i].to_string(),right-29.,k,24.,SILVER,1.,0.7);}
        }
    }
    pub(super) fn controls(&mut self,g:&Game){
        self.rect(0.,0.,self.w,self.h,a(INK,0.88));
        let y=(self.h-1080.)*0.5;let m=self.margin();
        self.text(Speed,"CONTROLS",m,y+121.,102.,LIGHT,0.,1.);
        self.text(Jp,"操作ガイド",m+438.,y+142.,25.,SILVER,0.,1.);
        use crate::controls::bindings::Action::*;
        let key=|a|g.profile.input.name(a,false);
        let pad=|a|g.profile.input.name(a,true);
        let block=((self.w-2.*m)*0.5).min(1100.);
        let x2=m+block+34.;
        let row=|a,b|format!("{} / {}",key(a),key(b));
        for (x,name) in [(m,"RACE"),(x2,"EXTRAS")]{
            for (col,off) in [(name,0.),("KEYBOARD",0.39),("GAMEPAD",0.74)]{
                self.text(Bold,col,x+block*off,y+232.,21.,MINT,0.,2.);
            }
        }
        let main=[
            ("アクセル・空中加速",key(Gas).to_owned(),pad(Gas)),
            ("ブレーキ・後退・急降下",key(Brake).to_owned(),pad(Brake)),
            ("ハンドル",row(Left,Right),"LS"),
            ("ジャンプ・迎撃",key(Jump).to_owned(),pad(Jump)),
            ("着地ドリフト",format!("{}   x2",row(Left,Right)),"LS   x2"),
            ("ニトロ",format!("{}   x2",key(Gas)),pad(Boost)),
        ];
        for (i,(name,k,p)) in main.iter().enumerate(){
            let mid=y+285.+56.*i as f32;
            self.skew(m,mid-25.,block-35.,50.,4.,a(PANEL,0.91));
            self.text(Jp,name,m+17.,mid,23.,LIGHT,0.,0.27);
            let scale=(block*0.317/self.width(Bold,k,25.,0.67)).min(1.);
            self.text(Bold,k,m+block*0.39,mid,25.*scale,ICE,0.,0.67);
            self.text(Bold,p,m+block*0.74,mid,23.,LIGHT,0.,0.5);
        }
        for (i,(name,k,p)) in [
            ("視点変更",key(Camera).into(),pad(Camera).into()),
            ("後方確認",key(Rear).into(),pad(Rear).into()),
            ("左右を見る",row(LookLeft,LookRight),"RS".into()),
            ("コースに復帰",key(Recover).into(),pad(Recover).into()),
            ("巻き戻し",key(Rewind).into(),pad(Rewind).into()),
            ("走行表示",key(Hud).into(),pad(Hud).into()),
            ("次の曲",key(Radio).into(),pad(Radio).into()),
            ("フォト・撮影",row(Photo,Shot),format!("{} / {}",pad(Photo),pad(Shot))),
            ("手動シフト",row(Downshift,Upshift),format!("{} / {}",pad(Downshift),pad(Upshift))),
            ("ニトロ専用キー",key(Boost).into(),pad(Boost).into()),
            ("全画面切替","F11".into(),"-".into()),
            ("一時停止・退出","ESC".into(),"MENU".into())
        ].iter().enumerate(){
            let mid=y+282.+54.*i as f32;
            self.rect(x2,mid-27.,block-46.,1.,a(LIGHT,0.166));
            self.text(Jp,name,x2,mid,22.,SILVER,0.,0.5);
            for (str,off,w) in [(k,0.39,0.31),(p,0.74,0.209)]{
                let scale=(block*w/self.width(Bold,str,22.,0.45)).min(1.);
                self.text(Bold,str,x2+block*off,mid,22.*scale,LIGHT,0.,0.45);
            }
        }
        self.text(Bold,"BATTLE   /   FUEL",m,y+634.,20.,MINT,0.,2.);
        for (i,msg) in [
            "相手の屋根に着地してスピンさせよう。下から跳べば迎撃。",
            "空中で左右どちらかを２回。着地後にハンドルを戻すと加速。",
            "ニトロはアクセルを２回、２回目を長押し。燃料は共通。",
            "ブレーキで燃料を回収。次のジャンプに 15% 残そう。",
            "「バトル練習」で横移動とブレーキを使った回避も試せます。"
        ].iter().enumerate(){
            let mid=y+685.+49.*i as f32;
            let scale=((block-64.)/self.width(Jp,msg,23.,0.26)).min(1.);
            self.skew(m,mid-6.,10.,13.,1.,if i==4{MINT}else{ICE});
            self.text(Jp,msg,m+26.,mid,23.*scale,if i==4{MINT}else{LIGHT},0.,0.26);
        }
        for (i,label) in ["操作の割り当て","空中技の実演"].iter().enumerate(){
            let x=m+i as f32*331.;
            self.skew(x,y+939.,307.,56.,5.,if g.selected==i{FIRE}else{a(PANEL,0.93)});
            self.text(Jp,label,x+152.,y+966.,22.,LIGHT,0.5,0.5);
            self.hits.push(Hit{rect:[x,y+939.,307.,56.],row:i,adjust:false});
        }
        self.footer(g,&[("ENTER","A","決定"),("Q  E","LB  RB","空中技の実演"),("ESC","B","戻る")]);
    }
    pub(super) fn replay(&mut self,g:&Game){
        if let Some(attempt)=g.attempt(){self.practice_replay(g,attempt);return}
        let x=self.margin();let y=self.h-151.;let w=self.w-2.*x;
        self.fade(0.,0.,self.w,154.,a(INK,0.85),a(INK,0.));
        self.fade(0.,self.h-290.,self.w,290.,a(INK,0.),a(INK,0.84));
        self.text(Speed,"REPLAY",x,85.,63.,LIGHT,0.,1.);
        let who=if g.event.mode==Mode::Duel{if g.focus==g.me{"YOU"}else{"RIVAL"}}else{DRIVERS[g.focus]};
        self.text(Bold,who,x+224.,91.,23.,SILVER,0.,2.);
        let cameras=["DIRECTOR","CHASE   /   FAR","CHASE   /   NEAR","COCKPIT","HOOD","BUMPER","FRONT"];
        self.text(Bold,if g.review.is_some(){"BATTLE CAM"}else{cameras[g.replay_cam]},self.w-x,83.,24.,LIGHT,1.,2.);
        self.playback_data(g,self.w-x);
        self.text(Bold,if g.playing{"PLAY"}else{"PAUSE"},x,y-44.,21.,LIGHT,0.,1.5);
        self.text(Bold,&format!("{} x",Game::RATES[g.rate]),x+104.,y-44.,21.,MINT,0.,1.);
        self.text(Bold,&format!("{}     /     {}",stamp(g.playhead.max(0.001)),stamp(g.replay.len())),self.w-x,y-44.,23.,LIGHT,1.,2.);
        let end=g.playhead/g.replay.len().max(0.01);
        self.rect(x,y,w,4.,a(LIGHT,0.58));self.rect(x,y,w*end,4.,FIRE);
        self.markers(g,x,y,w);
        self.dot(vec2(x+w*end,y+2.),8.,LIGHT);
        if g.retry_available(){
            self.footer(g,&[("SPACE","A","この場面を走る"),("ENTER","START","一時停止"),("Q  E","LB  RB","対象"),("C","Y","視点"),("ESC","B","戻る")]);
            return
        }
        self.footer(g,&[("ENTER","A","再生"),("A  D","L  R","早送り"),("W  S","UP  DN","速度"),("Q  E","LB  RB","対象"),("C","Y","視点"),("P","X","写真"),("H","VIEW","表示"),("ESC","B","戻る")]);
    }
    pub(super) fn photo(&mut self,g:&Game){
        self.fade(0.,0.,self.w,181.,a(INK,0.8),a(INK,0.));
        self.fade(0.,self.h-222.,self.w,222.,a(INK,0.),a(INK,0.83));
        let x=self.margin();
        self.text(Speed,"PHOTO MODE",x,86.,56.,LIGHT,0.,1.);
        let p=&g.photo;
        self.text(Bold,&format!("FOV   {:0.0}       EV   {:+0.1}       DOF   {:0.0} %       FOCUS   {:+0.1} m",p.fov,p.exposure,p.aperture*100.,p.focus),self.w-x,88.,23.,LIGHT,1.,1.);
        self.text(Jp,if g.pad{"左スティック   回転・高さ     右スティック   画角     トリガー   距離     方向キー   絞り・焦点"}
            else{"A D   回転      W S   高さ      Z X   距離      ↑ ↓   画角      ← →   傾き      F G   絞り      T Y   焦点"},x,self.h-128.,20.,SILVER,0.,0.6);
        self.footer(g,&[("ENTER","A","撮影"),("Q  E","LB  RB","露出"),("C","Y","リセット"),("H","VIEW","表示"),("ESC","B","戻る")]);
    }
}
