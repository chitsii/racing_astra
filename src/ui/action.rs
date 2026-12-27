//! The tank is shared by propulsion, jumping and nitro. Its notch is a
//! real jump cost. No separate meter or timing prompt for the uppercut.
use super::*;
use crate::car::action::{COST,Clash};
use crate::controls::bindings::Action;

impl Canvas{
    pub(super) fn tank(&mut self,g:&Game,x:f32,y:f32){
        let c=g.feedback_car();
        let q=c.energy;
        let spent=q<COST;
        let full=c.arc.overdrive&&c.boost>0.13;
        let tone=if spent{FIRE}else if full{SUN}else if c.brake>0.26&&!c.flying(){MINT}else{c.fuel_color()};
        let start=x-127.;
        let length=254.;
        let y=y+107.;
        let h=16.;
        self.skew(start-13.,y-14.,length+26.,67.,7.,a(INK,0.83));
        self.skew(start,y,length,h,3.,a(SILVER,0.214));
        if q>0.002{
            self.skew(start,y,length*q,h,3.,tone);
            self.skew(start+2.,y,length*q,3.,1.,a(LIGHT,0.53));
        }
        for n in 1..=6{
            let at=start+n as f32*length*COST;
            if n==1{
                let tint=if spent{SUN}else{LIGHT};
                self.tri(vec2(at-3.,y-9.),vec2(at+9.,y-9.),vec2(at+3.,y),tint);
                self.skew(at-1.5,y-1.,3.,h+2.,3.,INK);
            }else{
                self.skew(at-4.,y+h-6.,2.7,6.,1.,a(INK,0.69));
            }
        }
        let mid=y+34.;
        let tag=if c.act.dry>0&&spent{"LOW"}else if full{"OVERDRIVE"}
            else if c.act.spin>0{"RECOVER"}else if c.act.hop&&c.act.arm!=0{"DRIFT"}
            else if c.act.thrust{"AIR"}else if c.boost>0.41{"NITRO"}else if c.brake>0.27&&c.speed()>6.{"REGEN"}else{"FUEL"};
        self.text(Bold,tag,start-3.,mid,19.,if spent{SUN}else{tone},0.,1.);
        let level=(q*100.).floor().clamp(0.,100.)as i32;
        self.text(Bold,&format!("{level}%"),start+length-4.,mid,21.,LIGHT,1.,0.59);
        if !full&&tag!="RECOVER"{
            let ready=c.can_jump();
            let col=if ready{LIGHT}else{a(SILVER,0.52)};
            let p=vec2(x-12.,mid);
            self.path(&[p+vec2(-7.,1.),p+vec2(0.,-6.),p+vec2(7.,1.)],3.,col);
            self.path(&[p+vec2(-7.,7.),p,p+vec2(7.,7.)],3.,col);
            self.text(Bold,"15",x+2.,mid,18.,col,0.,0.);
        }
    }

    pub(super) fn air_message(&mut self,g:&Game)->bool{
        let c=g.feedback_car();
        let z=c.act;
        let x=self.w*0.5;
        let y=self.h*0.848;
        if z.flash>11&&z.clash!=Clash::None||z.evade.burst>11{
            let dodge=z.flash<=11&&z.evade.burst>11;
            let time=if dodge{z.evade.burst+5}else{z.flash};
            let good=dodge||z.clash.scored();
            let flash=((time as f32-105.)/32.).clamp(0.,1.);
            let fade=((time as f32-11.)/21.).min(1.);
            let (label,tag,tone)=if dodge{("DODGE","回避加速",MINT)}else{match z.clash{
                Clash::Stomp=>("STOMP","踏みつけ",SUN),
                Clash::Upper=>("COUNTER","ジャンプ迎撃",ICE),
                Clash::Crushed=>("SPIN","踏まれた",FIRE),
                Clash::Launched=>("SPIN","迎撃された",FIRE),
                Clash::None=>unreachable!()
            }
            };
            let title=if !dodge&&z.combo>=2{format!("{label}  x{}",z.combo)}else{label.to_owned()};
            let h=42.+12.*flash;
            let width=self.width(Speed,&title,h,1.8);
            let w=width+self.width(Jp,tag,22.,0.5)+86.;
            let y=y+12.*flash;
            self.opacity=fade;
            if flash>0.04{
                self.glow(vec2(x,y),254.,a(tone,0.59*flash),a(tone,0.));
                if !good{
                    let q=0.245*flash;
                    self.shade(0.,0.,self.w*0.17,self.h,a(FIRE,q),a(FIRE,0.));
                    self.shade(self.w*0.83,0.,self.w*0.17,self.h,a(FIRE,0.),a(FIRE,q));
                }
            }
            let l=x-w*0.5;
            self.skew(l,y-29.,w,58.,7.,a(INK,0.88));
            self.skew(l-1.,y-29.,width+49.,58.,7.,tone);
            self.skew(l-12.,y-29.,5.,58.,7.,tone);
            self.text(Speed,&title,l+22.,y,h,INK,0.,1.8);
            self.text(Jp,tag,l+width+63.,y,22.,LIGHT,0.,0.5);
            self.opacity=1.;
            return true;
        }
        if z.dry>0&&c.energy<COST{
            let hint=if g.profile.guide{format!("{} を離して燃料回復",g.key_name(Action::Gas))}else{"FUEL  <  15%".to_owned()};
            let w=self.width(Jp,&hint,23.,0.6)+53.;
            self.skew(x-w*0.5,y-22.,w,44.,5.,a(INK,0.84));
            self.text(Jp,&hint,x,y,23.,SUN,0.5,0.6);
            return true;
        }
        if z.hop{
            if z.arm!=0&&z.spin==0{
                let y=self.h*0.9;
                self.skew(x-108.,y-21.,216.,42.,4.,a(INK,0.77));
                let dir=z.arm as f32;
                let p=vec2(x+dir*82.,y);
                self.path(&[p+vec2(-dir*8.,-10.),p,p+vec2(-dir*8.,10.)],4.,ICE);
                self.text(Speed,"DRIFT",x,y,31.,ICE,0.5,1.9);
            }
            return true
        }
        false
    }

    // A cockpit has no view through the roof or the floor. Map the
    // actual separation on a small overhead inset while the cars overlap.
    pub(super) fn roof_view(&mut self,g:&Game){
        if g.profile.camera<2&&!g.profile.optics.fixed||g.lookback||g.field.tick<=0{return}
        let c=g.feedback_car();
        let p=vec2(self.w*0.5-233.,self.h*0.727);
        let mut shown=false;
        let field=g.driving_field();
        for (j,mut rival) in field.cars[..field.count].iter().copied().enumerate(){
            g.present_hit(j,&mut rival);
            if j==g.me||rival.invuln>0.||!(c.act.hop||rival.act.hop)||rival.act.spin>0{continue;}
            let off=rival.lane-c.lane;
            let gap=g.track.delta(rival.s,c.s);
            if gap.abs()>13.||off.abs()>6.||g.track.apart(c.s,c.lane,rival.s,rival.lane){continue}
            if !shown{
                self.glow(p,126.,a(INK,0.78),a(INK,0.));
                self.rect(p.x-10.,p.y-17.,20.,34.,a(LIGHT,0.91));
                self.rect(p.x-7.,p.y-11.,14.,7.,INK);
                shown=true;
            }
            let hue=if rival.road_height(&g.track)>c.road_height(&g.track){FIRE}else{ICE};
            let q=p+vec2(off*9.,-gap*7.1);
            self.path(&[q+vec2(-11.,20.),q+vec2(-11.,-19.),q+vec2(11.,-19.),q+vec2(11.,20.),q+vec2(-11.,20.)],4.4,hue);
            self.rect(q.x-9.,q.y-16.,18.,33.,a(hue,0.31));
        }
    }
}

impl Canvas{
    pub(super) fn lesson(&mut self,g:&Game,d:crate::game::school::School){
        use crate::game::school::Step::*;
        use Action::*;
        let x=self.margin();
        let y=if g.show_mirror(){178.}else{65.};
        let gas=g.key_name(Gas);
        let hop=g.key_name(Jump);
        let left=if g.pad{"LS 左"}else{g.key_name(Left)};
        let start=if d.lesson==0||d.lesson==2{hop}else{gas};
        let title=["踏みつけ","ジャンプ迎撃","着地ドリフト","ニトロ加速","回避加速","壁を攻略"][d.lesson as usize];
        let role=["STOMP","COUNTER","DRIFT","NITRO","DODGE","BREAKLINE"][d.lesson as usize];
        let (goal,hint)=match d.lesson{
            0=>(format!("{gas} を押しながら {hop} でジャンプ"),"空中でもアクセルを踏み続け、前のマシンの屋根に着地しよう。".to_owned()),
            1=>(format!("{gas} を押すと相手が後ろからジャンプ"),format!("オレンジの影が近づいたら、真下から {hop} で跳ね返そう。")),
            2=>(format!("{gas} と {hop} で跳び、空中で {left} を２回"),format!("２回目は着地までキープ。{gas} を押したままハンドルを戻そう。")),
            4=>(format!("{gas} で開始。後ろからの踏みつけをかわせ"),format!("跳んできたら、横に逃げるか {} で一瞬ブレーキ。",g.key_name(Brake))),
            5=>(format!("{gas} で開始。オレンジの壁を {hop} で跳べ"),format!("跳び越えると加速。{left} で左の青い路面に移って給油してもクリア。")),
            _=>(if g.pad{format!("{gas} を引いて {} を長押し",g.key_name(Boost))}else{format!("{gas} を素早く２回押して、そのまま長押し")},
                "目標は 316 km/h。ジャンプもニトロも同じ燃料を使う。".to_owned()),
        };
        let accent=match d.stage{Won=>MINT,Miss=>SUN,_=>ICE};
        self.fade(0.,0.,self.w,y+309.,a(INK,0.84),a(INK,0.));
        self.shade(0.,0.,x+675.,y+234.,a(INK,0.51),a(INK,0.));
        self.text(Bold,"BATTLE SCHOOL",x,y,21.,accent,0.,2.2);
        self.text(Bold,&format!("{:02}   /   {:02}",d.lesson+1,crate::game::school::LESSONS),x+264.,y,20.,LIGHT,0.,1.);
        for i in 0..crate::game::school::LESSONS{
            let tint=if i<d.lesson||i==d.lesson&&d.stage==Won{MINT}else if i==d.lesson{accent}else{a(LIGHT,0.27)};
            self.skew(x+95.*i as f32,y+25.,90.,5.,1.,tint);
        }
        self.text(Speed,role,x,y+92.,77.,LIGHT,0.,1.2);
        let w=self.width(Speed,role,77.,1.2);
        self.text(Jp,title,x+w+26.,y+103.,33.,LIGHT,0.,1.2);
        if d.stage==Ready{
            let h=self.h-235.;
            self.fade(0.,h-101.,self.w,330.,a(INK,0.),a(INK,0.85));
            let width=(self.width(Jp,&goal,34.,0.4)+103.).max(self.width(Jp,&hint,24.,0.25)+105.).max(708.);
            self.skew(x,h-86.,width,174.,12.,a(INK,0.88));
            self.skew(x-8.,h-86.,6.,174.,12.,accent);
            self.text(Jp,&goal,x+35.,h-40.,34.,LIGHT,0.,0.4);
            self.text(Jp,&hint,x+32.,h+7.,24.,SILVER,0.,0.25);
            let extra=match d.notes{
                1=>"ニトロを使うと飛び越える。ここは通常のアクセルだけ。".into(),
                2=>"少し早い。影がもっと近づくまで待とう。".into(),
                3=>"アクセルを踏んだまま、影が重なる直前にジャンプ。".into(),
                4=>"着地したらハンドルを戻し、アクセルは押したまま。".into(),
                5=>if g.pad{format!("アクセルと {} を両方押し続けよう。",g.key_name(Boost))}
                    else{format!("{gas} を離したら、すぐに押し直そう。")},
                6=>"相手が真上に来る前に、先に動いておこう。".into(),
                7=>"壁に近づいてからジャンプしよう。早く跳ぶと着地してしまう。".into(),
                _=>if d.lesson==5{"先頭が白い線を通った側に壁が立つ。壊れたら後続は通り抜けられる。".into()}
                    else if d.lesson==4{"燃料ゼロからでも、回避に成功すればジャンプ１回分が戻る。".into()}
                    else if d.lesson==1{"練習中の相手のジャンプはスローモーション。".into()}
                    else if d.lesson==3{format!("{} でブレーキをかけると燃料を回収。",g.key_name(Brake))}
                    else if d.lesson==0{"相手の背面ランプが消えたらジャンプの燃料不足。踏みつけのチャンス。".into()}
                    else{"何度でも同じ位置から再挑戦できます。".into()},
            };
            self.text(Jp,&extra,x+28.,h+53.,20.,if d.retries>0{SUN}else{accent},0.,0.15);
            let lb=g.key_name(Downshift);let rb=g.key_name(Upshift);
            let shift=format!("{lb}  {rb}");
            let label=if d.waiting_release{"離してからスタート"}else{"スタート"};
            self.footer(g,&[(start,start,label),(&shift,&shift,"種目を切替"),("ESC","START","練習を終了")]);
        }else{
            let (msg,hue)=match d.stage{
                Won=>(if d.lesson+1==crate::game::school::LESSONS{"全種目クリア！"}else{"クリア！　次の種目へ"}.to_owned(),MINT),
                Miss=>("もう一度挑戦".to_owned(),SUN),
                _=>match d.lesson{
                    0=>(format!("{gas} をキープして相手の上に着地"),LIGHT),
                    1=>(format!("オレンジの影に {hop} で迎撃"),SUN),
                    2 if g.car().act.drifting()=>(format!("{gas} のままハンドルを戻す"),MINT),
                    2=>(format!("空中で {left} を２回"),ICE),
                    4=>(format!("横にかわすか {} で減速",g.key_name(Brake)),MINT),
                    5=>(format!("壁を {hop} で跳ぶか、左へ移動"),SUN),
                    _=>("316 km/h を超えよう".to_owned(),LIGHT),
                }
            };
            let size=self.width(Jp,&msg,25.,0.35)+56.;
            self.skew(x,y+158.,size,54.,4.,a(INK,0.82));
            self.text(Jp,&msg,x+26.,y+185.,25.,hue,0.,0.35);
            if d.rate()<1.{self.text(Bold,"SLOW MOTION",x+1.,y+243.,19.,ICE,0.,2.);}
        }
    }
}

