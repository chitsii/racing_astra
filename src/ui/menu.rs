use super::*;
use crate::game::{Row,weather_name};
impl Canvas{
    pub(super) fn optics(&mut self,g:&Game){
        let x=self.margin();let y=(self.h-1080.)*0.5;
        let rows=g.rows();
        self.shade(0.,0.,x+300.,self.h,a(INK,0.95),a(INK,0.72));
        self.shade(x+300.,0.,468.,self.h,a(INK,0.72),a(INK,0.));
        self.fade(0.,self.h-259.,self.w,259.,a(INK,0.),a(INK,0.92));
        self.text(Speed,"CAMERA",x,y+111.,76.,LIGHT,0.,1.);
        self.text(Jp,"カメラ調整",x+252.,y+128.,23.,SILVER,0.,1.);
        self.text(Bold,SPECS[if g.in_race{g.car().model}else{g.preview().players[0].model}].name,x+3.,y+196.,23.,MINT,0.,1.);
        for (i,r) in rows.iter().enumerate(){self.row(g,r,i,[x,y+283.+68.*i as f32,517.,59.]);}
        self.text(Jp,"画角と上下角度は視点ごとに保存されます。",x,y+933.,21.,LIGHT,0.,0.2);
        self.footer(g,&[("Q  E","LB  RB","視点"),("W  S","U  D","選択"),("A  D","L  R","調整"),("H","VIEW","全画面で見る"),("ESC","B","戻る")]);
    }
    pub(super) fn menu_base(&mut self,g:&Game){
        let home=g.screen==Screen::Home;
        let w=self.w;let h=self.h;
        if g.in_race&&g.screen!=Screen::Match||matches!(g.screen,Screen::Confirm){
            self.rect(0.,0.,w,h,a(INK,0.56));
        }
        let edge=if home{915.}else{1080.};
        self.shade(0.,0.,425.,h,a(INK,0.96),a(INK,0.82));
        self.shade(425.,0.,edge-425.,h,a(INK,0.82),a(INK,0.));
        self.fade(0.,0.,w,230.,a(INK,0.50),a(INK,0.));
        self.fade(0.,h-333.,w,333.,a(INK,0.),a(INK,0.63));
    }
    pub(super) fn menu(&mut self,g:&Game){
        self.menu_base(g);
        let home=g.screen==Screen::Home;
        let m=self.margin();
        let x=m-22.*(1.-ease(g.age/0.22));let y=(self.h-1080.)*0.5;
        let mut start=y+321.;let mut step=77.;
        let mut width=if home{521.}else{606.};
        let rows=g.rows();
        if home{
            self.titlemark(x,y+114.,88.);
            start=y+281.;step=62.;
            self.car_identity(g);
        }else{
            let (label,sub)=g.title();
            self.titlemark(x,y+68.,30.);
            self.text(Speed,label,x,y+191.,98.,LIGHT,0.,1.);
            let w=self.width(Speed,label,98.,1.);
            self.text(Jp,sub,x+w+30.,y+211.,23.,SILVER,0.,0.65);

            match g.screen{
                Screen::Event=>{if rows.len()>8{step=71.;start=y+302.;}self.course(g);}
                Screen::Match=>{step=65.;start=y+311.;self.next_race(g,self.w-m-517.,y+234.);}
                Screen::Garage=>{start=y+303.;step=72.;self.garage(g);}
                Screen::Design=>{start=y+287.;step=56.;self.garage(g);}
                Screen::Tune=>{start=y+302.;step=69.;}
                Screen::Duel=>{start=y+316.;self.explain(g);}
                Screen::Code|Screen::Wait=>{start=y+582.;step=67.;width=660.;self.password(g);}
                Screen::Options=>{start=y+282.;step=58.;self.helper(g);}
                Screen::Driving=>{start=y+295.;step=61.;self.helper(g);}
                Screen::Audio=>{step=73.;self.helper(g);self.now_playing(g);}
                Screen::Leave|Screen::Confirm=>start=y+434.,
                Screen::Pause=>self.pause(g),
                _=>()
            }
        }
        for (i,row) in rows.iter().enumerate(){
            let cy=start+i as f32*step;
            self.row(g,row,i,[x,cy,width,step-7.]);
        }
        if home{
            if g.selected==0{
                let tip=if g.profile.setup.rule==Rule::Circuit{"ルール変更　左でブレイクライン"}else{"ルール変更"};
                self.footer(g,&[("ENTER","A","決定"),("A  D","L  R",tip),("F1","Y","操作ガイド")]);
            }else{self.footer(g,&[("ENTER","A","決定"),("F1","Y","操作ガイド")]);}
            self.text(Bold,concat!(env!("CARGO_PKG_VERSION_MAJOR"), ".", env!("CARGO_PKG_VERSION_MINOR"), "   /   AIRBORNE"),self.w-m,self.h-58.,19.,a(SILVER,0.84),1.,2.);
        }else if g.screen==Screen::Design{
            self.footer(g,&[("A  D","L  R","変更"),("Q  E","LB  RB","ゼッケン ±10"),("マウス","RS","回転"),("C","Y","照明"),("SPACE",if g.profile.input.reverse{"LT"}else{"RT"},"空ぶかし"),("H","VIEW","表示"),("ESC","B","戻る")]);
        }else if g.screen==Screen::Garage{
            self.footer(g,&[("A  D","L  R","変更"),("Q  E","LB  RB","マシン"),("マウス","RS","回転"),("C","Y","照明"),("SPACE",if g.profile.input.reverse{"LT"}else{"RT"},"空ぶかし"),("H","VIEW","表示"),("ENTER","A","決定"),("ESC","B","戻る")]);
        }else if g.screen==Screen::Code||g.screen==Screen::Wait{
            self.footer(g,&[("ENTER","A","決定"),("ESC","B","キャンセル"),("F1","Y",if g.duel.masked{"パスワードを表示"}else{"パスワードを隠す"})]);
        }else{
            if g.screen==Screen::Tune{self.tuning(g);}
            let mut hints=vec![("ENTER","A","決定"),("ESC","B","戻る")];
            if g.screen==Screen::Event{
                hints.push(("Q  E","LB  RB",if g.mode==Mode::Cup{"ラウンド表示"}else{"コース"}));
                hints.push(("H","VIEW","全画面で見る"));
            }
            if rows.iter().any(|r|r.adjust){hints.push(("A  D","L  R","変更"));}
            if !matches!(g.screen,Screen::Leave|Screen::Confirm){hints.push(("F1","Y","操作ガイド"));}
            self.footer(g,&hints);
        }
    }
    pub(super) fn row(&mut self,g:&Game,row:&Row,id:usize,rect:[f32;4]){
        let [x,cy,w,h]=rect;
        let active=g.selected==id;
        let home=g.screen==Screen::Home;
        let high=if active{ease(g.cursor_age/0.14)}else{0.};
        let skew=h*0.081;
        let dx=x+10.*high;
        let y=cy-h*0.5;
        if active{
            self.skew(dx,y,w,h,skew,FIRE);
            self.skew(dx-12.,y,4.,h,skew,FIRE);
            let shade=a(LIGHT,0.12);
            self.skew(dx+w-53.,y,8.,h,skew,shade);
            self.skew(dx+w-39.,y,3.,h,skew,shade);
        }else if !home{
            self.skew(dx,y,w,h,skew,a(PANEL,0.74));
        }
        let ic=if active{0xffffff}else{SILVER};
        let left=if home{dx+74.}else{dx+26.};
        if home{self.tiny_icon(if id==5{10}else if id>5{id-1}else{id},dx+35.,cy,1.,if id==5&&!active{ICE}else{ic});}
        let txt=if home{28.}else if h<60.{23.}else{25.};
        self.text(Jp,row.name,left,cy,txt,if active{LIGHT}else{0xe7eef5},0.,0.9);
        if !row.value.is_empty(){
            let size=if row.value.is_ascii(){27.}else{22.};
            let center=dx+w-164.;
            self.text(if row.value.is_ascii(){Bold}else{Jp},&row.value,center,cy,size,if active{LIGHT}else{SILVER},0.5,0.);
            if row.adjust{
                for s in [-1.,1.]{
                    let k=vec2(center+126.*s,cy);
                    self.path(&[k+vec2(-6.*s,-7.),k+vec2(1.*s,0.),k+vec2(-6.*s,7.)],2.5,if active{LIGHT}else{GREY});
                }
            }
        }else if home&&id==0{
            let mid=dx+w-117.;
            let h=(161./self.width(Bold,row.alt,18.,1.26)).min(1.)*18.;
            self.text(Bold,row.alt,mid,cy,h,if active{LIGHT}else{SILVER},0.5,1.26);
            for side in [-1.,1.]{
                let c=vec2(mid+side*96.,cy);
                self.path(&[c+vec2(-side*5.,-6.),c+vec2(side*1.,0.),c+vec2(-side*5.,6.)],2.4,if active{LIGHT}else{GREY});
            }
        }else if !row.alt.is_empty(){
            self.text(Bold,row.alt,dx+w-25.,cy,if home{18.}else{19.},if active{LIGHT}else{GREY},1.,1.8);
        }
        self.hits.push(Hit{rect:[dx,y,w,h],row:id,adjust:row.adjust});
        if home&&id==0{
            self.hits.push(Hit{rect:[dx+w-230.,y,226.,h],row:id,adjust:true});
            self.hits.push(Hit{rect:[dx+w-189.,y,145.,h],row:id,adjust:false});
        }
    }
    fn car_identity(&mut self,g:&Game){
        let p=g.profile.setup.players[0];let spec=SPECS[p.model];
        let x=self.w-self.margin();let y=self.h-213.;
        self.text(Bold,spec.maker,x,y-48.,22.,SILVER,1.,4.);
        self.text(Speed,&spec.name.to_uppercase(),x,y+9.,82.,LIGHT,1.,1.2);
        let mut k=x;
        for info in [spec.drive.to_owned(),format!("{} KG",spec.mass),format!("{} KW",spec.kw)]{
            let v=self.width(Bold,&info,21.,1.5);
            self.text(Bold,&info,k,y+78.,21.,LIGHT,1.,1.5);
            k-=v+19.;self.skew(k,y+70.,2.,16.,2.,a(SILVER,0.66));k-=19.;
        }
        self.skew(k-26.,y+71.,24.,14.,1.5,PAINTS[p.paint].0);
    }
    fn garage(&mut self,g:&Game){
        self.car_identity(g);
        let p=g.profile.setup.players[0];
        let x=self.margin()+8.;let y=(self.h-1080.)*0.5+744.;
        for (i,&(col,_)) in PAINTS.iter().enumerate(){
            let x=x+(i%10)as f32*60.;let y=y+(i/10)as f32*47.;
            if i==p.paint{self.skew(x-4.,y-4.,56.,39.,3.,LIGHT);self.skew(x-1.5,y-1.5,51.,34.,3.,INK);}
            self.skew(x,y,48.,31.,3.,col);
        }
        let s=SPECS[p.model];
        let v=format!("{}   /   {} CYL     {} RPM",s.maker,s.cyl,s.redline);
        self.text(Bold,&v,x,y+136.,21.,SILVER,0.,1.6);
        if g.bench.visible>0.{
            let rpm=g.bench.rpm/s.redline;
            for j in 0..26{
                let v=(j as f32+0.45)/26.;
                let colour=if v>rpm{a(SILVER,0.24)}else if v<0.87{MINT}else{FIRE};
                self.skew(x+j as f32*15.3,y+173.,12.3,15.,2.,colour);
            }
            self.text(Bold,&format!("{:4.0} RPM",g.bench.rpm),x+435.,y+181.,22.,LIGHT,0.,1.);
        }else{
            self.text(Bold,crate::car::FINISH[p.mods.finish as usize],x,y+181.,21.,LIGHT,0.,1.);
        }
        let theme=["HALO","PORCELAIN","VIOLET","COAST"][g.profile.studio];
        self.shade(self.w-self.margin()-438.,54.,502.,64.,a(INK,0.),a(INK,0.65));
        self.text(Bold,&format!("{}      /      {:02}   –   {:02}",theme,p.model+1,SPECS.len()),self.w-self.margin(),86.,22.,LIGHT,1.,2.);
    }
    fn explain(&mut self,g:&Game){
        let x=self.margin();let y=(self.h-1080.)*0.5;
        self.skew(x+3.,y+696.,6.,23.,2.,FIRE);
        self.text(Bold,"P2P    /    1 VS 1",x+23.,y+707.,23.,LIGHT,0.,2.);
        let guide=match g.profile.network{
            crate::link::Network::Auto=>"直接通信を優先し、必要に応じて中継します。",
            crate::link::Network::Lan=>"同じ LAN 内で探索し、直接通信だけを使います。",
            crate::link::Network::Relay=>"直接つながらないときのための中継専用モードです。",
        };
        self.text(Jp,guide,x,y+759.,22.,SILVER,0.,0.);
        self.text(Jp,"二人とも同じ接続方式と対戦パスワードを使います。",x,y+796.,22.,SILVER,0.,0.);
        self.car_identity(g);
    }
    fn password(&mut self,g:&Game){
        let x=self.margin();let y=(self.h-1080.)*0.5;let host=g.duel.sync.me==0;
        let enter=g.screen==Screen::Code;
        self.text(Bold,if host{"HOST    /    01"}else{"GUEST    /    02"},x,y+304.,23.,SILVER,0.,2.);
        self.text(Jp,g.profile.network.label(),x+660.,y+304.,22.,SILVER,1.,0.);
        self.rect(x,y+336.,660.,93.,a(PANEL,0.94));
        self.rect(x,y+427.,660.,3.,if enter{FIRE}else{MINT});
        let s=Self::print_code(g);
        if s.is_empty(){
            self.text(Jp,"対戦パスワードを入力",x+24.,y+382.,26.,GREY,0.,1.);
        }else{
            let sz=39f32.min(581.*39./self.width(Bold,&s,39.,2.));
            let right=self.text(Bold,&s,x+24.,y+382.,sz,LIGHT,0.,2.);
            if enter&&(g.clock*6.).sin()>-0.4{self.rect(right+7.,y+361.,2.,43.,FIRE);}
        }
        if enter{
            self.text(Jp,"半角英数字 8 ～ 24 文字。大文字と小文字は区別しません。",x,y+472.,21.,SILVER,0.,0.);
            self.text(Jp,"この対戦だけのパスワードを使ってください。",x,y+510.,21.,SILVER,0.,0.);
        }else{
            self.text(Jp,g.duel.status,x,y+485.,25.,LIGHT,0.,0.);
            self.text(Bold,&format!("{:02}:{:02}",g.duel.since as u32/60,g.duel.since as u32%60),x+660.,y+485.,24.,SILVER,1.,2.);
        }
    }
    fn print_code(g:&Game)->String{
        if g.duel.masked{"*".repeat(g.duel.code.len())}else{g.duel.code.clone()}
    }
    pub(super) fn keypad(&mut self,g:&Game){
        let x=(self.w-939.)*0.5;let y=(self.h-1080.)*0.5;
        self.rect(0.,0.,self.w,self.h,a(INK,0.82));
        self.text(Speed,"PASSWORD",x,y+162.,76.,LIGHT,0.,1.);
        self.text(Jp,"対戦パスワード",x+938.,y+170.,25.,SILVER,1.,0.);
        let pass=Self::print_code(g);
        self.rect(x,y+231.,938.,100.,PANEL);
        self.rect(x,y+328.,938.,3.,MINT);
        if pass.is_empty(){self.text(Jp,"半角英数字 8 ～ 24 文字",x+28.,y+281.,25.,GREY,0.,0.);}
        else{
            let sz=43f32.min(742.*43./self.width(Bold,&pass,43.,2.));
            self.text(Bold,&pass,x+28.,y+281.,sz,LIGHT,0.,2.);
        }
        self.text(Bold,&format!("{:02} / 24",pass.len()),x+904.,y+281.,23.,SILVER,1.,1.);
        for id in 0..39{
            let active=g.selected==id;
            let (u,v,w,s)=if id<36{
                (x+(id%9)as f32*105.,y+370.+(id/9)as f32*94.,98.,&Game::KEYS[id..id+1])
            }else{
                (x+(id-36)as f32*315.,y+763.,308.,["1 文字削除","貼り付け","入力完了"][id-36])
            };
            self.skew(u,v,w,85.,4.,if active{FIRE}else if id==38{0x186b66}else{0x1e2b39});
            self.text(if id<36{Bold}else{Jp},s,u+w*0.5,v+42.,if id<36{36.}else{24.},LIGHT,0.5,0.);
            self.hits.push(Hit{rect:[u,v,w,85.],row:id,adjust:false});
        }
        self.footer(g,&[("ENTER","A","入力"),("BACKSPACE","X","削除"),("F1","Y","表示"),("TAB","RB","完了"),("ESC","B","戻る")]);
    }
    fn course(&mut self,g:&Game){
        let s=g.preview();let m=self.margin();let w=576.;
        let x=self.w-m-w;let y=(self.h-1080.)*0.5+217.;
        self.rect(x,y,w,630.,a(INK,0.82));
        let top=if s.mode==Mode::Cup{format!("GRAND TOUR   /   {} ROUNDS",g.rounds().len())}else{format!("{}   /   {:02}",s.rule.heading(),s.track+1)};
        self.text(Bold,&top,x+34.,y+48.,20.,MINT,0.,2.);
        if s.mode==Mode::Cup{
            let best=g.profile.cup[g.profile.series*crate::game::LEVELS.len()+s.difficulty];
            let limit=g.rounds().len()as i32*crate::race::POINTS[0];
            self.text(Bold,&format!("BEST   {best} / {limit}  PT"),x+w-34.,y+48.,19.,if best==limit{SUN}else{SILVER},1.,0.5);
            let short=g.rounds().len()==3;
            for (i,&(id,weather,_)) in g.rounds().iter().enumerate(){
                let t=&g.tracks[id];
                let accent=if i==g.preview_round{MINT}else{LIGHT};
                let mid=y+if short{169.+i as f32*168.}else{105.+i as f32*59.};
                self.route(t,vec2(x+122.,mid),150.,if short{116.}else{49.},if short{4.}else{2.6},accent);
                self.text(Speed,&COURSES[id].to_uppercase(),x+if short{234.}else{204.},mid-if short{14.}else{4.},if short{46.}else{32.},accent,0.,1.);
                if short{self.text(Jp,&format!("{}    {:0.3} km",weather_name(id,weather),t.len*0.001),x+234.,mid+31.,22.,SILVER,0.,0.);}
                else{self.text(Jp,weather_name(id,weather),x+w-32.,mid-3.,20.,SILVER,1.,0.);}
            }
            return
        }
        let t=&g.tracks[s.track];
        self.text(Speed,&COURSES[s.track].to_uppercase(),x+33.,y+112.,74.,LIGHT,0.,1.);
        if s.mode==Mode::Trial{return self.trial_course(g,x,y,w)}
        self.route(t,vec2(x+w*0.5,y+301.),w-120.,245.,7.,LIGHT);
        if t.extreme()||g.profile.guide{
            let text=if t.wings(){"上の金リングで補給、下の青リングで加速"}
                else if t.magnetic(){"天井でも同じ操作でジャンプ。青い加速帯を狙おう"}
                else if t.gravel(){"空中で左右どちらかを２回。着地ドリフトで砂利を駆け抜けよう"}
                else if t.extreme(){"ジャンプ台で飛び出して、空中技で燃料を補給"}
                else if s.mode==Mode::Duel{"相手の屋根に着地してスピン。下から跳べば迎撃"}
                else{match (s.track+g.profile.races as usize)%6{
                    0=>"相手の屋根を踏むと加速。下からジャンプすれば迎撃",
                    1=>"ブレーキで燃料回収。ジャンプ１回分の 15% を残そう",
                    2=>"アクセルを２回、２回目を押し続けるとニトロ",
                    3=>"空中で曲がる側を２回。着地してハンドルを戻すと加速",
                    4=>"迎撃されそうなら、空中で横にずらして抜こう",
                    _=>"相手の背面ランプはジャンプの燃料。青は２回以上、オレンジは１回分",
                }};
            self.rect(x,y+637.,w,64.,a(INK,0.826));
            let fit=((w-48.)/self.width(Jp,text,22.,0.03)).min(1.);
            self.text(Jp,text,x+w*0.5,y+669.,22.*fit,MINT,0.5,0.03);
        }
        self.rect(x+35.,y+468.,w-70.,1.,a(LIGHT,0.23));
        if s.rule!=Rule::Circuit{
            self.rule_card(s.rule,t,x,y,w);
            return
        }
        let key=Profile::key(&s);
        let best=if s.mode==Mode::Trial{g.profile.ghost[key]}else{g.profile.best[key]};
        for (i,(cap,val)) in [("LENGTH",format!("{:0.3} km",t.len*0.001)),("BEST LAP",stamp(best))].iter().enumerate(){
            let u=x+37.+i as f32*264.;
            self.text(Bold,cap,u,y+512.,18.,GREY,0.,1.6);
            self.text(Bold,val,u,y+563.,36.,LIGHT,0.,0.);
        }
    }

    fn now_playing(&mut self,g:&Game){
        let Some(track)=g.listening else{return};
        let w=573.;
        let x=self.w-self.margin()-w;
        let y=(self.h-1080.)*0.5+95.;
        let clock=|s:f32|format!("{}:{:02}",s as u32/60,s as u32%60);
        self.skew(x,y,w,212.,8.,a(PANEL,0.88));
        self.skew(x,y,5.,212.,8.,FIRE);
        let label=if g.profile.music==0||g.profile.master==0{"MUTED"}else{"NOW PLAYING"};
        self.text(Bold,label,x+41.,y+40.,20.,MINT,0.,2.);
        self.text(Bold,&format!("{}   /   {}",clock(track.seconds),clock(track.end)),x+w-26.,y+40.,21.,LIGHT,1.,1.);
        self.text(Speed,&crate::audio::PLAYLIST[track.id+1].to_uppercase(),x+37.,y+93.,57.,LIGHT,0.,1.6);
        let progress=track.seconds/track.end;
        for (i,&v) in track.wave.iter().enumerate(){
            let h=6.+(v as f32)*0.222;
            let colour=if (i as f32+0.5)/80.<progress{FIRE}else{a(SILVER,0.65)};
            self.rect(x+32.+i as f32*6.4,y+156.-h*0.5,4.,h,colour);
        }
        self.rect(x+32.+progress*509.,y+124.,2.,63.,LIGHT);
    }
    fn helper(&mut self,g:&Game){
        let text=match g.screen{
            Screen::Options=>[
                "操作補助や視点、コース上の表示を変更します。","キーボードとゲームパッドのボタン配置。","エンジン音や音楽の音量を個別に調整します。",
                "高い設定ほど影や遠景が精細になります。","負荷が高いときは解像度を下げてください。","F11 キーでも切り替えられます。",
                "ディスプレイに描画のタイミングを合わせます。","走行情報の表示量を切り替えます。","高速走行時の周辺の流れを調整します。",
                "接触や縁石によるカメラの揺れを切り替えます。","TAA は過去のフレームを使い、輪郭のちらつきを抑えます。","設定は自動で保存されます。",
            ][g.selected.min(11)],
            Screen::Driving=>[
                "走行中は視点変更ボタンでも切り替えられます。","ガイドはコーナーでハンドル操作を補助します。","コーナーの手前で自動的に減速します。",
                "マニュアルでは自分でギアを選びます。","コース上に目標ラインと減速区間を表示します。","カーブの進入速度や、燃料・空中操作のヒントを表示します。",
                if cfg!(target_os="macos"){"振動に対応したゲームパッドで使用できます。"}else{"XInput 対応のゲームパッドで使用できます。"},"自動では、前方視点で対戦車を映します。標準 HUD で有効です。","画角や高さ、追従の強さをプレビューしながら調整します。","走行用のキーやボタンの配置とスティックの感度を設定します。","設定は自動で保存されます。",
            ][g.selected.min(10)],
            Screen::Audio=>[
                "すべての音量を調整します。","自車のエンジン音を調整します。","周囲の車のエンジン音と通過音を調整します。",
                "風や雨、観客の歓声を調整します。","接触音・タイヤ音・操作音を調整します。","メニューとレース中の音楽の音量を調整します。",
                "左右で曲を試聴・選択します。コース別では自動で選曲します。","設定は自動で保存されます。",
            ][g.selected.min(7)],
            _=>"設定は自動で保存されます。",
        };
        let x=self.w-self.margin();let y=self.h-169.;
        let w=self.width(Jp,text,22.,0.);
        self.shade(x-w-112.,y-30.,w+132.,60.,a(INK,0.),a(INK,0.85));
        self.text(Jp,text,x,y,22.,LIGHT,1.,0.);
    }
    fn pause(&mut self,g:&Game){
        let x=self.w-self.margin();let y=(self.h-1080.)*0.5+171.;
        self.text(Speed,&COURSES[g.track.id].to_uppercase(),x,y,62.,LIGHT,1.,1.);
        self.text(Jp,LOCATIONS[g.track.id],x,y+57.,25.,SILVER,1.,2.);
        self.text(Bold,&format!("LAP   {:02} / {:02}",g.field.clock[0].laps+1,g.event.laps),x,y+128.,25.,LIGHT,1.,2.);
    }
    pub(super) fn loading(&mut self,g:&Game){
        self.rect(0.,0.,self.w,self.h,a(INK,0.86));
        let x=self.margin();let y=self.h-213.;
        self.titlemark(x,83.,41.);
        let title=if g.school.is_some(){"BATTLE SCHOOL"}else if g.prev.last().is_some_and(|p|p.0==Screen::Library){"REPLAY"}else if g.event.rule!=Rule::Circuit{g.event.rule.heading()}else{g.event.mode.label()};
        self.text(Bold,title,x,y-95.,24.,FIRE,0.,3.);
        self.text(Speed,&COURSES[g.track.id].to_uppercase(),x,y,122.,LIGHT,0.,1.);
        let details=if g.school.is_some(){"バトル練習　／　踏みつけ・迎撃・ドリフト・ニトロ".to_owned()}else if g.event.mode==Mode::Cup&&g.stage>0{
            format!("第 {} 戦    ／    総合順位の逆順でスタート    ／    {} 番手",g.stage+1,g.field.rank(0)+1)
        }else if let Some(m)=g.event.mission(){
            format!("{}   /   {}   /   {} m",m.title,m.kind.title(),m.length)
        }else{format!("{}    /    {}    /    {} LAP{}",LOCATIONS[g.track.id],weather_name(g.track.id,g.event.weather),g.event.laps,if g.event.laps>1{"S"}else{""})};
        self.text(Jp,&details,x,y+96.,26.,SILVER,0.,0.);
        self.route(&g.track,vec2(self.w*0.69,self.h*0.43),650.,418.,7.,LIGHT);
        self.text(Jp,if g.load_frame{"スタートを同期中"}else{"コースを準備中"},self.w-x-67.,y+96.,21.,SILVER,1.,0.);
        self.arc(vec2(self.w-x-18.,y+96.),17.,g.clock*4.6,g.clock*4.6+4.5,3.2,FIRE);
    }
}
