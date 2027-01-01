use super::*;
use crate::{car::{SPECS,PAINTS,LIVERIES as STYLES,FINISH,RIMS,WHEELS,BRAKES},track::LOCATIONS};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Nav{
    Up,Down,Left,Right,Accept,Back,Help,Camera,Photo,Toggle,Save,Prev,Next,Pause,Quick,Moment(bool),
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Cmd{
    Race,Cup,Trial,Online,Challenges,Practice,NextTest,Page,Open(Screen),Close,Exit,Home,Begin,Vehicle,Track,Direction,Weather,Series,Laps,Level,Start,Target,Format,
    Model,Paint,Livery,Finish,Rim,Wheel,Caliper,Number,Preset,SetupValue(usize),Stock,Apply,Host,Join,Code,Copy,Paste,Random,Cancel,Network,
    Bind(usize),Defaults,Devices,Dead,Curve,Pedal,Swap,Vibration,
    FieldAngle,Tilt,Near,Elevate,Seat,Reach,Response,Static,FocalReset,
    Camera,Steer,Brake,Gears,Line,Guide,Rumble,Mirror,Hud,Shake,Motion,Quality,Resolution,Sampling,Fullscreen,Vsync,
    Master,Music,Sound,Engine,Rivals,Ambience,Song,Restart,Continue,NextRound,Again,Playback,Watch,Save,Discard,
}
pub const WEATHERS:[&str;crate::race::SKIES]=["快晴","夕暮れ","雨","夜明け","夜","夜雨"];
pub fn weather_name(track:usize,weather:usize)->&'static str{
    match (track,weather){(4,2)=>"雪",(4,5)=>"夜雪",(11,0)=>"恒星光",(11,1)=>"夕照",(11,2)=>"人工雨",(11,3)=>"日の出",(11,4)=>"星夜",(11,5)=>"星夜・人工雨",_=>WEATHERS[weather]}
}
use crate::race::SERIES;
pub const LEVELS:[&str;4]=["ルーキー","スポーツ","プロ","エリート"];
pub const CAMERAS:[&str;5]=["追走・遠","追走・近","コックピット","ボンネット","バンパー"];
pub const HUD:[&str;3]=["標準","シンプル","非表示"];
pub const STEER:[&str;3]=["ダイレクト","安定化","ガイド"];

pub struct Row{
    pub name:&'static str,pub alt:&'static str,pub value:String,pub adjust:bool,cmd:Cmd,
}
fn item(cmd:Cmd,name:&'static str,alt:&'static str)->Row{Row{name,alt,value:String::new(),adjust:false,cmd}}
fn opt(cmd:Cmd,name:&'static str,v:impl Into<String>)->Row{Row{name,alt:"",value:v.into(),adjust:true,cmd}}
fn toggle(b:bool)->&'static str{if b{"ON"}else{"OFF"}}
fn cycle(v:usize,dir:i32,n:usize)->usize{(v as i32+dir).rem_euclid(n as i32)as usize}

impl Game{
    pub const RATES:[f32;5]=[0.25,0.5,1.,1.5,2.];
    pub fn rows(&self)->Vec<Row>{
        use Cmd::*;
        const COPY:&str=if cfg!(target_os="macos"){"CMD + C"}else{"CTRL + C"};
        const PASTE:&str=if cfg!(target_os="macos"){"CMD + V"}else{"CTRL + V"};
        let p=&self.profile;
        let setup=self.preview();
        let car=setup.players[0];let spec=SPECS[car.model];
        let a=car.assist;
        let driving=item(Open(Screen::Driving),"ドライビング設定","DRIVING");
        let controls=item(Open(Screen::Controls),"操作ガイド","CONTROLS");
        let sound=item(Open(Screen::Audio),"オーディオ","AUDIO");
        let garage=item(Open(Screen::Garage),"ガレージ","GARAGE");
        let home=item(Home,"メインメニュー","MAIN MENU");
        let back=item(Close,"戻る","BACK");
        let cancel=item(Cancel,"キャンセル","CANCEL");
        match self.screen{
            Screen::Home=>vec![
                item(Race,"シングルレース",p.setup.rule.heading()),
                item(Cup,"グランドツアー","GRAND TOUR"),
                item(Trial,"タイムアタック","TIME ATTACK"),
                item(Online,"フレンド対戦","DUEL   /   P2P"),
                item(Challenges,"チャレンジ","CHALLENGES"),
                item(Practice,"バトル練習","BATTLE SCHOOL"),
                garage,item(Open(Screen::Stats),"ドライバー記録","RECORDS"),
                item(Open(Screen::Library),"リプレイ","REPLAYS"),
                item(Open(Screen::Options),"設定・操作","OPTIONS"),item(Open(Screen::Confirm),"ゲーム終了","QUIT"),
            ],
            Screen::Missions=>{
                let i=p.selected_mission/5*5;
                let mut rows:Vec<_>=crate::challenge::MISSIONS[i..i+5].iter().map(|m|item(Start,m.title,m.kind.title())).collect();
                rows.push(driving);rows.push(opt(Page,"エリア",LOCATIONS[i/5]));rows
            }
            Screen::Event=>{
                let mut rows=vec![if self.mode==Mode::Duel{item(Code,"ルームを作成","PASSWORD")}else{item(Start,"レース開始","START")}, 
                    Row{cmd:Vehicle,name:"マシン",value:spec.name.to_string(),alt:"",adjust:false}];
                if self.mode==Mode::Cup{rows.push(opt(Series,"シリーズ",SERIES[p.series].0));}else{
                    rows.extend([opt(Track,"コース",LOCATIONS[setup.track]),opt(Direction,"走行方向",if setup.reverse{"逆走"}else{"順走"}),
                        opt(Weather,"天候・時間",weather_name(setup.track,setup.weather))]);
                }
                rows.push(opt(Laps,"周回数",format!("{} LAP{}",setup.laps,if setup.laps==1{""}else{"S"})));
                if matches!(self.mode,Mode::Race|Mode::Cup){rows.push(opt(Level,"ライバル",LEVELS[setup.difficulty]));}
                if matches!(self.mode,Mode::Race|Mode::Duel){rows.push(opt(Format,"ルール",setup.rule.label()));}
                if self.mode==Mode::Trial{rows.push(opt(Target,"ゴースト",attack::RIVALS[p.target]));}
                rows.push(driving);rows
            }
            Screen::Garage=>vec![opt(Model,"マシン",spec.name),opt(Paint,"ボディカラー",PAINTS[car.paint].1),
                opt(Livery,"リバリー",STYLES[car.livery]),item(Open(Screen::Design),"仕上げ・ゼッケン","DESIGN"),
                Row{cmd:Open(Screen::Tune),name:"チューニング",value:car.mods.tune.label().into(),alt:"",adjust:false},
                item(Apply,"このマシンで走る","SELECT")],
            Screen::Design=>vec![opt(Paint,"ボディカラー",PAINTS[car.paint].1),opt(Finish,"塗装仕上げ",FINISH[car.mods.finish as usize]),
                opt(Livery,"リバリー",STYLES[car.livery]),opt(Rim,"ホイールカラー",RIMS[car.mods.rim_color()]),
                opt(Number,"ゼッケン",if car.mods.number==0{"OFF".into()}else{format!("#{:02}",car.mods.number)}),
                opt(Wheel,"ホイール",WHEELS[car.mods.wheel()]),opt(Caliper,"キャリパー",BRAKES[car.mods.caliper()]),item(Apply,"完了","DONE")],
            Screen::Tune=>{
                let t=car.mods.tune;
                vec![opt(Preset,"プリセット",t.label()),
                    opt(SetupValue(0),"最終減速比",format!("{:.3} x",t.ratio())),
                    opt(SetupValue(1),"ダウンフォース",format!("{:.1} %",t.downforce(&spec)/spec.aero*100.)),
                    opt(SetupValue(2),"ブレーキ配分",format!("F  {:.1} %",t.front()*100.)),
                    opt(SetupValue(3),"旋回バランス",match t.balance{
                        0=>"ニュートラル".into(),1.. =>format!("回頭性  +{}",t.balance),_=>format!("安定性  +{}",-t.balance)
                    }),
                    opt(SetupValue(4),"ニトロ出力",format!("{:.0} kW",98.*t.boost())),
                    item(Stock,"標準に戻す","RESET"),item(Apply,"調整を完了","DONE")]
            }
            Screen::Duel=>vec![item(Host,"ルームを作る","HOST"),item(Join,"ルームに参加","JOIN"),garage,driving,
                opt(Network,"接続方式",p.network.label())],
            Screen::Code=>{
                let mut rows=vec![if self.duel.sync.me==0{item(Begin,"対戦相手を待つ","CREATE")}else{item(Begin,"接続する","JOIN")}];
                if self.duel.sync.me==0{rows.push(item(Copy,"パスワードをコピー",COPY));rows.push(item(Random,"自動生成","NEW CODE"));}
                rows.extend([item(Open(Screen::Keypad),"画面キーボード","KEYPAD"),item(Paste,"貼り付け",PASTE),back]);rows
            }
            Screen::Wait=>if self.duel.sync.me==0{vec![item(Copy,"パスワードをコピー",COPY),cancel]}else{vec![cancel]},
            Screen::Driving=>vec![
                opt(Camera,"視点",CAMERAS[p.camera]),opt(Steer,"ステアリング補助",STEER[a.steer as usize]),opt(Brake,"ブレーキ補助",toggle(a.brake)),
                opt(Gears,"シフト",if a.manual{"マニュアル"}else{"オート"}),opt(Line,"走行ライン",toggle(p.line)),
                opt(Guide,"走行ヒント",toggle(p.guide)),opt(Rumble,"振動",toggle(p.rumble)),
                opt(Mirror,"ルームミラー",["自動","常に表示","オフ"][p.mirror]),item(Open(Screen::Optics),"カメラ調整","CAMERA"),
                item(Open(Screen::Bindings),"操作の割り当て","INPUT"),back],
            Screen::Bindings=>{
                use crate::controls::bindings::{ACTIONS,BUTTONS};
                let mut rows=vec![];
                let page=self.bindings.page;
                if page<2{
                    let list=if page==0{&ACTIONS[..]}else{&BUTTONS[..]};
                    for (i,&a) in list.iter().enumerate(){
                        rows.push(Row{cmd:Bind(i),name:a.label(),value:p.input.name(a,page==1).into(),alt:"",adjust:page==1});
                    }
                }else{
                    let l=p.input;
                    rows.extend([opt(Dead,"スティック遊び",format!("{} %",l.steering*2)),
                        opt(Curve,"ステア応答",format!("{:.2}",0.55+0.09*l.curve as f32)),
                        opt(Pedal,"トリガー遊び",format!("{} %",l.trigger*2)),
                        opt(Swap,"アクセル",if l.reverse{"LT"}else{"RT"}),
                        opt(Vibration,"振動の強さ",if p.rumble{format!("{} %",l.vibration*10)}else{"OFF".to_owned()})]);
                }
                rows.push(item(Defaults,"このページを初期化","RESET"));
                rows.push(item(Devices,"次のページ","NEXT"));rows.push(back);rows
            }
            Screen::Optics=>{
                let o=p.optics;let v=p.camera;
                let model=if self.in_race{self.car().model}else if self.preview_drive(){car.model}else{p.setup.players[0].model};
                let mut rows=vec![opt(Camera,"視点",CAMERAS[v]),
                    opt(FieldAngle,"垂直画角",format!("{:.0}°",o.base_fov(model,v))),
                    opt(Tilt,"上下角度",format!("{:+}°",o.pitch[v]))];
                if v<2{
                    rows.extend([opt(Near,"追走距離",format!("{:+} cm",o.dist as i16*15)),
                        opt(Elevate,"高さ",format!("{:+.0} cm",o.height as f32*11.5)),
                        opt(Response,"追従",["ダイナミック","スムーズ","固定"][o.stiffness])]);
                }else if v==2{
                    rows.extend([opt(Seat,"目線の高さ",format!("{:+} cm",o.seat)),
                        opt(Reach,"前後位置",format!("{:+} cm",o.reach))]);
                }
                rows.extend([opt(Static,"速度連動の画角",toggle(!o.fixed)),item(FocalReset,"全視点を初期化","RESET"),back]);rows
            }
            Screen::Options=>vec![driving,controls,sound,
                opt(Quality,"画質",["軽量","高画質","ウルトラ"][p.quality]),
                opt(Resolution,"3D 解像度",["自動","100 %","80 %","65 %"][p.resolution]),
                opt(Fullscreen,"フルスクリーン",toggle(p.fullscreen)),opt(Vsync,"垂直同期",toggle(p.vsync)),
                opt(Hud,"レース表示",HUD[p.hud]),opt(Motion,"モーションブラー",["OFF","弱","強"][p.motion]),
                opt(Shake,"カメラ振動・雷光",toggle(p.shake)),opt(Sampling,"アンチエイリアス",["自動","TAA","OFF"][p.antialias]),back],
            Screen::Audio=>vec![opt(Master,"マスター",format!("{} %",p.master*10)),opt(Engine,"エンジン",format!("{} %",p.engine*10)),
                opt(Rivals,"ライバル車",format!("{} %",p.rivals*10)),opt(Ambience,"環境音",format!("{} %",p.ambience*10)),
                opt(Sound,"効果音",format!("{} %",p.fx*10)),
                opt(Music,"ミュージック",format!("{} %",p.music*10)),opt(Song,"レース BGM",crate::audio::PLAYLIST[p.radio]),back],
            Screen::Pause=>vec![item(Continue,"レースに戻る","RESUME"),item(Restart,"リスタート","RESTART"),
                item(Open(Screen::Photo),"フォトモード","PHOTO MODE"),item(Open(Screen::Options),"設定・操作","OPTIONS"),home],
            Screen::Leave=>vec![item(Continue,"対戦に戻る","RESUME"),item(Discard,"対戦から退出","LEAVE")],
            Screen::Match=>{
                let s=self.duel.lobby.setup;
                let c=s.players[self.me];
                let mut rows=vec![item(Again,"この条件で再戦","READY"),
                    opt(Model,"マシン",SPECS[c.model].name),opt(Paint,"ボディカラー",PAINTS[c.paint].1),
                    opt(Livery,"リバリー",STYLES[c.livery])];
                if self.me==0{
                    rows.extend([opt(Track,"コース",LOCATIONS[s.track]),opt(Direction,"走行方向",if s.reverse{"逆走"}else{"順走"}),
                        opt(Weather,"天候・時間",weather_name(s.track,s.weather)),opt(Laps,"周回数",format!("{} LAP{}",s.laps,if s.laps==1{""}else{"S"}))]);
                }
                rows.push(opt(Preset,"チューニング",c.mods.tune.label()));
                if self.me==0{rows.push(opt(Format,"ルール",s.rule.label()));}
                rows.push(back);rows
            }
            Screen::Confirm=>vec![cancel,item(Exit,"終了する","QUIT")],
            Screen::Results=>if self.event.mission().is_some(){
                vec![item(Restart,"もう一度走る","RETRY"),item(NextTest,"次の種目","NEXT"),item(Playback,"リプレイ","REPLAY"),item(Challenges,"種目一覧","CHALLENGES")]
            }else if self.event.mode==Mode::Duel{
                let replay=item(Playback,"リプレイ","REPLAY");
                if self.duel.closed{vec![replay,home]}
                else if self.duel.lobby.ready[self.me]{vec![item(Again,"相手の返答を待っています","WAITING"),home]}
                else{vec![item(Again,"再戦する","REMATCH"),item(Open(Screen::Match),if self.me==0{"次戦の設定"}else{"マシンを変更"},"SETUP"),replay,home]}
            }else{
                let mut rows=vec![];
                if self.event.mode==Mode::Cup {
                    if !self.last_round(){rows.push(item(NextRound,"次のラウンド","NEXT ROUND"));}else{rows.push(item(Home,"メインメニュー","MAIN MENU"));}
                }else{rows.push(item(Restart,"もう一度走る","RETRY"));}
                rows.push(item(Playback,"リプレイ","REPLAY"));
                if self.event.mode!=Mode::Cup||!self.last_round(){rows.push(home);}rows
            },
            Screen::Library=>if self.library.items.is_empty(){vec![back]}else{self.library.items.iter().map(|_|item(Watch,"再生","PLAY")).collect()},
            Screen::Stats=>vec![back],Screen::Controls=>vec![item(Open(Screen::Bindings),"操作の割り当て","INPUT"),item(Open(Screen::FlightGuide),"空中技の実演","AIR SCHOOL")],
            Screen::FlightGuide=>vec![item(Close,"前転","FRONT FLIP"),item(Close,"後転","BACK FLIP"),
                item(Close,"横回転","BARREL ROLL"),item(Close,"水平スピン","FLAT SPIN"),
                item(Close,"翼で上昇","POWER GLIDE"),item(Close,"急降下","DIVE")],
            Screen::Photo=>vec![item(Save,"撮影","CAPTURE"),back],
            _=>vec![]
        }
    }
    pub fn title(&self)->(&'static str,&'static str){
        match self.screen{
            Screen::Home=>("ASTRA",""),Screen::Missions=>("CHALLENGES","チャレンジ"),
            Screen::Duel=>("DUEL","フレンド対戦"), Screen::Code=>("PASSWORD","対戦パスワード"),
            Screen::Wait=>("LOBBY","フレンド対戦"),
            Screen::Match=>("NEXT RACE",if self.me==0{"次戦の設定"}else{"マシン変更"}),
            Screen::Event=>(self.mode.label(),match self.mode{Mode::Cup=>"シリーズ設定",Mode::Duel=>"ルーム設定",_=>"レース設定"}),
            Screen::Optics=>("CAMERA","カメラ調整"),
            Screen::Design=>("DESIGN","仕上げ・ゼッケン"),Screen::Tune=>("TUNING","チューニング"),
            Screen::Garage=>("GARAGE","ガレージ"),Screen::Driving=>("DRIVING","ドライビング設定"),
            Screen::Audio=>("AUDIO","オーディオ"),Screen::Options=>("OPTIONS","設定・操作"),
            Screen::Pause=>("PAUSED","一時停止"),Screen::Leave=>("LEAVE DUEL","走行中です"),
            Screen::Confirm=>("QUIT","ゲームを終了しますか？"),Screen::Stats=>("RECORDS","ドライバー記録"),
            Screen::Controls=>("CONTROLS","操作ガイド"),_=>("",""),
        }
    }
    pub fn change(&mut self,to:Screen,s:usize){
        if to==Screen::Home&&matches!(self.mode,Mode::Mission(_)){self.mode=Mode::Race;}
        if self.screen!=to{self.input_edges=Default::default();self.review=None;self.retry.attempt=None;self.retry.offered=false;}
        self.bindings.waiting=None;self.screen=to;self.selected=s;self.age=0.;self.cursor_age=0.;self.snap=true;
        self.hidden=false;self.lookback=false;self.toast.1=0.;
    }
    pub fn push(&mut self,to:Screen){
        self.prev.push((self.screen,self.selected));self.change(to,0);
        if to==Screen::Bindings{self.bindings.page=usize::from(self.pad);}
        if to==Screen::Garage{self.rotate=0.;self.rise=0.;self.bench=Default::default();}
        if to==Screen::Tune{self.test_setup(true);}
        if to==Screen::Optics{self.preview_age=0.;}
        if to==Screen::Event{self.preview_age=0.;self.preview_round=0;}
        if to==Screen::Photo{self.photo=Photo::start();}
    }
    pub fn pop(&mut self){
        if self.screen==Screen::Wait{self.duel.link=None;}
        if self.screen==Screen::Code{self.duel=Duel::default();}
        if let Some((screen,s))=self.prev.pop(){
            if screen==Screen::Library{
                self.in_race=false;self.me=0;self.time=0.;self.event=self.profile.setup;
            }
            self.change(screen,s);
        }else{self.home();}
        self.flush();
    }
    pub fn home(&mut self){
        self.school=None;self.retry=Default::default();
        self.duel=Duel::default();self.in_race=false;self.me=0;self.stage=0;self.prev.clear();
        self.preview_round=0;
        self.change(Screen::Home,match self.mode{Mode::Race=>0,Mode::Cup=>1,Mode::Trial=>2,Mode::Duel=>3,Mode::Mission(_)=>4});
        self.time=0.;self.flush();
    }
    pub fn missions(&mut self,id:usize){
        let id=id%crate::challenge::COUNT;
        self.duel=Duel::default();self.in_race=false;self.me=0;self.stage=0;
        self.mode=Mode::Mission(id as u8);self.preview_age=0.;
        self.prev=vec![(Screen::Home,4)];
        self.profile.selected_mission=id;self.dirty=true;
        self.change(Screen::Missions,id%5);
    }
    pub fn select(&mut self,n:usize){
        if self.screen==Screen::Missions&&n<5&&n!=self.selected{
            let id=self.profile.selected_mission/5*5+n;
            self.mode=Mode::Mission(id as u8);self.preview_age=0.;
            self.profile.selected_mission=id;self.dirty=true;
        }
        if n!=self.selected{self.selected=n;self.cursor_age=0.;self.cues.push(Cue::Move);}
    }
    pub fn test_setup(&mut self,both:bool){
        let v=self.profile.setup.players[0];
        if both{self.metrics[0]=crate::car::tune::Metrics::measure(&self.tracks[0],v.model,Default::default());}
        self.metrics[1]=crate::car::tune::Metrics::measure(&self.tracks[0],v.model,v.mods.tune);
    }
    fn adjust(&mut self,cmd:Cmd,d:i32){
        use Cmd::*;
        if self.screen==Screen::Match&&cmd!=Fullscreen{
            let mut s=self.duel.lobby.setup;
            let c=&mut s.players[self.me];
            match cmd{
                Model=>{
                    let model=cycle(c.model,d,SPECS.len());
                    *c=crate::race::Choice{model,assist:c.assist,..self.profile.garage[model].unwrap_or_default()};
                }
                Preset=>c.mods.tune.cycle(d),
                Paint=>c.paint=cycle(c.paint,d,PAINTS.len()),
                Livery=>c.livery=cycle(c.livery,d,STYLES.len()),
                Track=>s.track=cycle(s.track,d,crate::track::TRACK_COUNT),
                Format=>s.rule=s.rule.next_duel(d),
                Direction=>s.reverse=!s.reverse,
                Weather=>s.weather=cycle(s.weather,d,WEATHERS.len()),
                Laps=>s.laps=cycle(s.laps-1,d,9)+1,
                _=>return,
            }
            self.rematch(s,false);return
        }
        if matches!(cmd,Track|Direction|Series){self.preview_age=0.;self.preview_round=0;}
        let p=&mut self.profile;let s=&mut p.setup;let c=&mut s.players[0];
        let step=|v:&mut usize,n|*v=cycle(*v,d,n);
        let level=|x:&mut usize|*x=(*x as i32+d).clamp(0,10)as usize;
        match cmd{
            Network=>{
                use crate::link::Network::{Auto,Lan,Relay};
                let list=[Auto,Lan,Relay];
                let id=list.iter().position(|&n|n==p.network).unwrap_or(0);
                p.network=list[cycle(id,d,list.len())];
            }
            Model=>{
                p.garage[c.model]=Some(*c);
                let model=cycle(c.model,d,SPECS.len());
                *c=crate::race::Choice{model,assist:c.assist,..p.garage[model].unwrap_or_default()};
            }
            Paint=>step(&mut c.paint,PAINTS.len()),Livery=>step(&mut c.livery,STYLES.len()),
            Finish=>c.mods.finish=cycle(c.mods.finish as usize,d,FINISH.len())as u8,
            Wheel=>c.mods.wheels(cycle(c.mods.wheel(),d,WHEELS.len()),c.mods.rim_color(),c.mods.caliper()),
            Rim=>c.mods.wheels(c.mods.wheel(),cycle(c.mods.rim_color(),d,RIMS.len()),c.mods.caliper()),
            Caliper=>c.mods.wheels(c.mods.wheel(),c.mods.rim_color(),cycle(c.mods.caliper(),d,BRAKES.len())),
            Number=>c.mods.number=cycle(c.mods.number as usize,d,100)as u8,
            Preset=>c.mods.tune.cycle(d),SetupValue(i)=>c.mods.tune.adjust(i,d),Stock=>c.mods.tune=Default::default(),
            Format=>s.rule=if self.mode==Mode::Duel{s.rule.online().next_duel(d)}else{s.rule.next(d)},
            Series=>step(&mut p.series,SERIES.len()),Track=>step(&mut s.track,crate::track::TRACK_COUNT),Direction=>s.reverse=!s.reverse,Weather=>step(&mut s.weather,WEATHERS.len()),
            Target=>step(&mut p.target,attack::RIVALS.len()),Laps=>s.laps=cycle(s.laps-1,d,9)+1,Level=>step(&mut s.difficulty,4),
            Defaults=>p.input.reset(self.bindings.page),
            Bind(i) if self.bindings.page==1=>p.input.cycle(i,d),
            Dead=>p.input.steering=(p.input.steering as i32+d).clamp(0,15)as usize,
            Curve=>level(&mut p.input.curve),Pedal=>level(&mut p.input.trigger),
            Vibration=>{if !p.rumble{p.rumble=true;}else{level(&mut p.input.vibration);}},
            Swap=>p.input.reverse=!p.input.reverse,
            FieldAngle=>p.optics.fov[p.camera]+=d as i8,Tilt=>p.optics.pitch[p.camera]+=d as i8,
            Near=>p.optics.dist+=d as i8,Elevate=>p.optics.height+=d as i8,
            Seat=>p.optics.seat+=d as i8,Reach=>p.optics.reach+=d as i8,
            Response=>step(&mut p.optics.stiffness,3),Static=>p.optics.fixed=!p.optics.fixed,
            FocalReset=>p.optics=Default::default(),
            Camera=>step(&mut p.camera,5),Steer=>c.assist.steer=cycle(c.assist.steer as usize,d,3)as u8,Brake=>c.assist.brake=!c.assist.brake,
            Gears=>c.assist.manual=!c.assist.manual,Line=>p.line=!p.line,Guide=>p.guide=!p.guide,Rumble=>p.rumble=!p.rumble,Mirror=>step(&mut p.mirror,3),
            Hud=>step(&mut p.hud,3),Shake=>p.shake=!p.shake,Motion=>step(&mut p.motion,3),Quality=>step(&mut p.quality,3),
            Sampling=>step(&mut p.antialias,3),Resolution=>step(&mut p.resolution,4),Fullscreen=>p.fullscreen=!p.fullscreen,Vsync=>p.vsync=!p.vsync,
            Engine=>level(&mut p.engine),Rivals=>level(&mut p.rivals),Ambience=>level(&mut p.ambience),
            Song=>{self.radio=None;step(&mut p.radio,crate::audio::PLAYLIST.len());},Master=>level(&mut p.master),Sound=>level(&mut p.fx),Music=>level(&mut p.music),_=>return
        }
        p.optics.sanitize();
        if self.in_race&&self.event.mode!=Mode::Duel{self.event.players[0].assist=c.assist;}
        if matches!(cmd,Model|Paint|Livery|Finish|Rim|Wheel|Caliper|Number|Preset|SetupValue(_)|Stock){p.garage[c.model]=Some(*c);}
        if self.screen==Screen::Tune{self.test_setup(false);}
        self.dirty=true;
    }

    fn execute(&mut self,cmd:Cmd){
        use Cmd::*;
        match cmd{
            Race|Trial|Cup|Online=>{
                self.mode=match cmd{Cup=>Mode::Cup,Trial=>Mode::Trial,Online=>Mode::Duel,_=>Mode::Race};
                self.stage=0;self.points=[0;GRID];self.push(if self.mode==Mode::Duel{Screen::Duel}else{Screen::Event});
            }
            Open(screen)=>self.push(screen),
            Bind(i)=>{self.bindings.waiting=Some(i);self.toast.1=0.;}
            Devices|Page=>self.act(Nav::Next),
            Challenges=>self.missions(self.profile.selected_mission),
            Practice=>self.practice(0),
            NextTest=>{self.missions(self.profile.selected_mission+1);self.go_grid(self.preview(),0);}
            Apply|Close|Cancel|Continue=>self.pop(),
            Discard|Home=>self.home(),
            Exit=>{self.quit=true;}
            Start=>self.go_grid(self.preview(),0),Vehicle=>self.push(Screen::Garage),
            Host=>self.push(Screen::Event),Join=>self.room(1),Code=>self.room(0),
            Begin=>self.connect(),Copy=>self.copy_code(),Paste=>self.paste_code(),
            Random=>{self.duel.code=crate::link::new_password();self.duel.fresh=true;}
            Restart=>self.go_grid(self.event,0),NextRound=>{self.stage+=1;self.go_grid(self.preview(),0);}
            Again=>self.rematch(self.duel.lobby.setup,true),
            Playback|Watch=>{
                if cmd==Watch{
                    let Some((info,replay))=self.library.read(self.selected)else{self.notify("リプレイを読み込めません");return};
                    self.replay=replay;self.event=info.setup;self.me=info.me;
                    self.track=crate::track::Track::new(self.event.track,self.event.reverse);
                    self.field=Field::grid(&self.track,self.event);
                    self.in_race=true;self.load_frame=false;self.finish_age=0.;self.zoom=0.;
                    self.push(Screen::Loading);
                }else{self.push(Screen::Replay);}
                self.playhead=0.;self.playing=true;self.focus=self.me;self.rate=2;self.replay_cam=0;
            }
            Save=>{self.shot=true;}
            _=>self.adjust(cmd,1),
        }
    }
    pub fn exchange(&self)->Option<crate::profile::Exchange>{
        if self.screen!=Screen::Results||self.event.mission().is_some()||self.event.mode==Mode::Trial||
            self.event.mode==Mode::Duel&&self.duel.lobby.ready[self.me]{return None}
        self.replay.last_exchange(self.me,self.field.count)
    }
    pub fn act(&mut self,nav:Nav){
        if self.attempt().is_some()&&!matches!(nav,Nav::Quick|Nav::Save){
            if matches!(nav,Nav::Back|Nav::Pause){self.pop();self.cues.push(Cue::Back);}
            return
        }
        if let Nav::Moment(_)=nav&&let Some(event)=self.exchange(){
            self.push(Screen::Replay);
            self.playhead=(event.at-1.68).max(0.);
            self.review=Some(event);self.check_retry(event);
            self.playing=true;self.focus=self.me;self.rate=1;self.replay_cam=1;
            self.cues.push(Cue::Accept);
            return
        }
        if self.screen==Screen::Replay&&self.attempt().is_none()&&!matches!(nav,Nav::Toggle|Nav::Quick|Nav::Save){
            // Any manual playback control keeps the player in the full replay.
            self.review=None;
        }
        if self.school_nav(nav){return}
        let screen=self.screen;
        if screen==Screen::Bindings{
            if self.bindings.waiting.is_some(){
                if matches!(nav,Nav::Back|Nav::Pause){self.bindings.waiting=None;self.cues.push(Cue::Back);}
                return
            }
            if matches!(nav,Nav::Prev|Nav::Next){
                self.bindings.page=cycle(self.bindings.page,if nav==Nav::Next{1}else{-1},3);
                self.select(0);self.cues.push(Cue::Move);return
            }
            if matches!(nav,Nav::Left|Nav::Right)&&self.bindings.page==0{
                self.select(cycle(self.selected,10,20));return
            }
            if nav==Nav::Help{return}
        }
        if nav==Nav::Quick{self.adjust(Cmd::Fullscreen,1);return}
        if nav==Nav::Save{self.shot=true;return}
        if screen==Screen::Optics{
            if nav==Nav::Toggle{self.hidden=!self.hidden;return}
            if self.hidden&&matches!(nav,Nav::Back|Nav::Pause|Nav::Accept){self.hidden=false;return}
            if matches!(nav,Nav::Prev|Nav::Next|Nav::Camera){
                self.adjust(Cmd::Camera,if nav==Nav::Prev{-1}else{1});
                self.selected=0;self.snap=true;self.cues.push(Cue::Move);return
            }
            if self.hidden{return}
        }
        if screen==Screen::Missions{
            if nav==Nav::Toggle{self.hidden=!self.hidden;return}
            if self.hidden&&matches!(nav,Nav::Back|Nav::Pause|Nav::Accept){self.hidden=false;return}
            if matches!(nav,Nav::Left|Nav::Right|Nav::Next|Nav::Prev){
                let d=if matches!(nav,Nav::Left|Nav::Prev){-5}else{5};
                let hide=self.hidden;
                self.missions(cycle(self.profile.selected_mission,d,crate::challenge::COUNT));
                self.hidden=hide;self.cues.push(Cue::Move);return
            }
            if self.hidden{return}
        }
        if screen==Screen::Event{
            if nav==Nav::Toggle{self.hidden=!self.hidden;return}
            if self.hidden&&matches!(nav,Nav::Back|Nav::Pause|Nav::Accept){self.hidden=false;return}
            if matches!(nav,Nav::Next|Nav::Prev){
                let d=if nav==Nav::Next{1}else{-1};
                if self.mode==Mode::Cup{
                    self.preview_round=cycle(self.preview_round,d,self.rounds().len());
                    self.preview_age=0.;
                }else{self.adjust(Cmd::Track,d);}
                self.cues.push(Cue::Move);return
            }
            if self.hidden{return}
        }
        if screen==Screen::Loading{
            if nav==Nav::Back{if self.prev.last().is_some_and(|s|s.0==Screen::Library){self.pop();}else{self.home();}}
            return
        }
        if nav==Nav::Back||nav==Nav::Pause&&matches!(screen,Screen::Run|Screen::Pause|Screen::Leave){
            self.cues.push(Cue::Back);
            match screen{
                Screen::Home=>self.push(Screen::Confirm),
                Screen::Run if self.finish_age<=0.=>self.push(if self.event.mode==Mode::Duel{Screen::Leave}else{Screen::Pause}),
                Screen::Run=>{if self.event.mode==Mode::Duel{self.push(Screen::Leave)}},
                Screen::Results if self.event.mission().is_some()=>self.missions(self.profile.selected_mission),
                Screen::Results=>self.home(),
                _=>self.pop(),
            }
            return
        }
        if nav==Nav::Help&&(self.entering()||screen==Screen::Wait){
            self.duel.masked=!self.duel.masked;self.cues.push(Cue::Move);return
        }
        if screen==Screen::Keypad{self.keypad(nav);return}
        if screen==Screen::Controls&&matches!(nav,Nav::Prev|Nav::Next|Nav::Left|Nav::Right|Nav::Help){
            self.push(Screen::FlightGuide);self.cues.push(Cue::Move);return
        }
        if screen==Screen::FlightGuide{
            match nav{
                Nav::Up|Nav::Down=>self.select(cycle(self.selected,if nav==Nav::Up{-1}else{1},6)),
                Nav::Accept=>{self.cursor_age=0.387;self.cues.push(Cue::Accept);}
                Nav::Prev|Nav::Next|Nav::Left|Nav::Right|Nav::Help=>{self.pop();self.cues.push(Cue::Move);}
                _=>()
            }
            return
        }
        if screen==Screen::Stats&&matches!(nav,Nav::Left|Nav::Right|Nav::Prev|Nav::Next|Nav::Up|Nav::Down){
            self.record_page=cycle(self.record_page,if matches!(nav,Nav::Left|Nav::Prev|Nav::Up){-1}else{1},Profile::PAGES);self.cues.push(Cue::Move);return
        }
        if screen==Screen::Run{
            match nav{
                Nav::Camera=>{
                    self.adjust(Cmd::Camera,1);self.snap=true;
                    self.notify(CAMERAS[self.profile.camera]);
                }
                Nav::Toggle=>{self.adjust(Cmd::Hud,1);self.notify(HUD[self.profile.hud]);}
                Nav::Prev=>self.down=true,Nav::Next=>self.up=true,
                Nav::Photo if self.event.mode!=Mode::Duel&&self.finish_age==0.=>self.push(Screen::Photo),
                Nav::Help if self.event.mode!=Mode::Duel&&self.finish_age==0.=>{self.push(Screen::Pause);self.push(Screen::Controls);}
                _=>()
            }
            return
        }
        if screen==Screen::Replay{
            match nav{
                Nav::Moment(forward)=>{
                    self.playhead=self.replay.skip_to(self.playhead,forward);
                    self.playing=true;self.snap=true;self.cues.push(Cue::Move);
                }
                Nav::Accept|Nav::Pause=>{if self.playhead>=self.replay.len(){self.playhead=0.;}self.playing=!self.playing;}
                Nav::Toggle=>self.hidden=!self.hidden,
                Nav::Left|Nav::Right=>{
                    self.playhead=(self.playhead+if nav==Nav::Left{-5.}else{5.}).clamp(0.,self.replay.len());self.snap=true;
                }
                Nav::Prev|Nav::Next=>{self.focus=cycle(self.focus,if nav==Nav::Next{1}else{-1},self.field.count);self.snap=true;}
                Nav::Up|Nav::Down=>self.rate=(self.rate as i32+if nav==Nav::Up{1}else{-1}).clamp(0,4)as usize,
                Nav::Camera=>{self.replay_cam=(self.replay_cam+1)%7;self.snap=true;}
                Nav::Photo=>self.push(Screen::Photo),
                _=>()
            }
            return
        }
        if screen==Screen::Photo{
            match nav{
                Nav::Toggle=>self.hidden=!self.hidden,Nav::Accept=>self.shot=true,
                Nav::Prev=>self.photo.exposure=(self.photo.exposure-0.12).max(-2.5),
                Nav::Next=>self.photo.exposure=(self.photo.exposure+0.12).min(2.5),
                Nav::Photo=>self.pop(),Nav::Camera=>self.photo=Photo::start(),_=>()
            }
            return
        }
        if self.on_stand()&&nav==Nav::Camera{
            self.profile.studio=(self.profile.studio+1)%4;
            self.dirty=true;self.snap=true;self.cues.push(Cue::Move);return
        }
        if self.inspecting()&&self.hidden&&matches!(nav,Nav::Back|Nav::Pause|Nav::Accept){self.hidden=false;return}
        if nav==Nav::Help&&screen!=Screen::Controls&&screen!=Screen::Wait&&screen!=Screen::Code{self.push(Screen::Controls);return}
        if screen==Screen::Design{
            if nav==Nav::Toggle{self.hidden=!self.hidden;return}
            if matches!(nav,Nav::Next|Nav::Prev){
                self.adjust(Cmd::Number,if nav==Nav::Next{10}else{-10});self.select(4);return
            }
        }
        if screen==Screen::Garage{
            match nav{
                Nav::Prev|Nav::Next=>{self.adjust(Cmd::Model,if nav==Nav::Next{1}else{-1});self.cues.push(Cue::Move);return}
                Nav::Toggle=>{self.hidden=!self.hidden;return}
                _=>()
            }
        }
        let rows=self.rows();
        if rows.is_empty(){return}
        self.selected=self.selected.min(rows.len()-1);
        let row=&rows[self.selected];
        match nav{
            Nav::Left|Nav::Right if screen==Screen::Results=>self.select(cycle(self.selected,if nav==Nav::Left{-1}else{1},rows.len())),
            Nav::Up|Nav::Down=>self.select(cycle(self.selected,if nav==Nav::Up{-1}else{1},rows.len())),
            Nav::Accept=>{
                self.cues.push(Cue::Accept);
                if screen==Screen::Garage&&row.adjust{self.pop();}else{self.execute(row.cmd);}
            }
            Nav::Left|Nav::Right if screen==Screen::Home&&matches!(row.cmd,Cmd::Race)=>{
                let d=if nav==Nav::Left{-1}else{1};
                self.profile.setup.rule=self.profile.setup.rule.next(d);
                self.cues.push(Cue::Move);self.cursor_age=0.;self.dirty=true;
            }
            Nav::Left|Nav::Right if row.adjust=>{
                self.cues.push(Cue::Move);self.adjust(row.cmd,if nav==Nav::Left{-1}else{1});
            }
            _=>()
        }
    }
}
