use super::*;
use crate::race::special::GATES;

impl Canvas{
    pub(super) fn rule_card(&mut self,rule:Rule,t:&Track,x:f32,y:f32,w:f32){
        let (lines,col)=if rule==Rule::Breakline{
            (["先頭が通った側に壁が立つ。","壁を跳ぶと加速。青い路面を走ると給油。"],SUN)
        }else if rule==Rule::Knockout{
            (["ゲートに最後に着いた１台が脱落。","２台になったらゴールまで一騎打ち。"],SUN)
        }else if rule==Rule::Battle{
            (["各ゲートの先着で１点。ゴールは２点。","同点なら先に完走したドライバーの勝利。"],FIRE)
        }else{
            (["光るレーンを通って燃料を補給。","３回連続で満タン。ブーストをつなげ！"],ICE)
        };
        self.text(Bold,if rule==Rule::Breakline{"JUMP   /   REFUEL"}else if rule==Rule::Knockout{"8 CARS    /    6 CUTS"}else if rule==Rule::Battle{"1 v 1    /    7 GATES"}else{"RUSH   x 3"},x+35.,y+503.,21.,col,0.,1.5);
        self.text(Bold,&format!("{:0.3} km",t.len*0.001),x+w-36.,y+503.,21.,SILVER,1.,1.);
        for (i,l) in lines.iter().enumerate(){
            self.text(Jp,l,x+35.,y+549.+i as f32*38.,22.,LIGHT,0.,0.45);
        }
    }
    fn flag_row(&mut self,g:&Game,x:f32,y:f32,w:f32,h:f32,lap:u8){
        let s=&g.field.special;
        let dx=w/(GATES as f32+1.);
        for j in 0..GATES{
            let i=lap*GATES+j;
            let col=if i<s.passed{if s.owner(i)==g.me{MINT}else{FIRE}}else if i==s.passed{LIGHT}else{0x475569};
            let n=if j==GATES-1{2.}else{1.};
            let x=x+dx*j as f32;
            self.skew(x,y,dx*n-5.,h,2.,col);
            if n>1.{self.skew(x+dx-4.,y,2.,h,2.,INK);}
        }
    }
    pub(super) fn gate_report(&mut self,g:&Game,x:f32,y:f32){
        let s=&g.field.special;
        if g.event.mode==Mode::Duel{
            self.flag_row(g,x+8.,y+489.,725.,6.,s.passed.saturating_sub(1)/GATES);return
        }
        self.text(Bold,"YOU",x+13.,y+548.,20.,MINT,0.,2.);
        self.text(Bold,"RIVAL",x+651.,y+548.,20.,FIRE,1.,2.);
        self.text(Bold,"GATE HISTORY",x+330.,y+548.,19.,SILVER,0.5,2.);
        for i in 0..g.event.laps{
            let y=y+594.+i as f32*25.;
            self.text(Bold,&format!("L{:02}",i+1),x+12.,y,18.,SILVER,0.,0.8);
            self.flag_row(g,x+80.,y-6.,578.,12.,i as u8);
        }
        if s.points[0]==s.points[1]{
            self.text(Jp,"同点のためフィニッシュ順で決定",x+8.,y+840.,21.,MINT,0.,0.6);
        }
    }
    /// A small lane diagram stays still while the car steers. Colours and
    /// symbols match the road signs. The distance is to the physical wall.
    pub(super) fn line_sign(&mut self,g:&Game)->bool{
        if g.event.rule!=Rule::Breakline||g.lookback{return false}
        let Some((lines,_))=g.lines()else{return false};
        let c=g.car();
        let Some(stage)=lines.gate(&g.track,lines.racers[g.me].next,g.event.laps)else{return false};
        let d=stage.at-c.s;
        let x=self.w*0.5;
        let y=if g.show_mirror(){209.}else{77.};
        if !stage.armed(){
            let left=stage.switch()-c.s;
            if left>c.speed().max(43.)*1.91||left<0.{return false}
            let msg=format!("先着した側に壁　{:.0} m",left);
            let w=self.width(Jp,&msg,22.,0.42)+64.;
            self.skew(x-w*0.5,y-24.,w,48.,5.,a(INK,0.86));
            self.text(Jp,&msg,x,y,22.,LIGHT,0.5,0.42);
            return true
        }
        if d<1.||d>291.{return false}
        let low=c.energy<crate::car::action::COST&&!c.flying();
        let orange=0xff7428;
        self.skew(x-225.,y-27.,450.,54.,5.,a(INK,0.9));
        for side in [-1.,1.]{
            let wall=side==stage.side;
            let (name,ink)=if !wall{("給油",ICE)}else if stage.broken{("開通",MINT)}
                else if low{("燃料不足",FIRE)}else{("ジャンプ",orange)};
            let ax=x+side*142.;
            let mine=(c.lane>=0.)==(side>0.);
            if mine{self.skew(ax-78.,y-23.,156.,46.,3.,a(ink,0.22));}
            self.skew(ax-77.,y+22.,154.,if mine{5.}else{2.},1.,ink);
            let pos=vec2(ax-53.,y);
            if wall{
                for k in [-4.,4.]{
                    let q=pos+Vec2::Y*(k-3.);
                    self.path(&[q+vec2(-9.,6.),q,q+vec2(9.,6.)],3.6,ink);
                }
            }else{
                self.tri(pos+vec2(5.,-14.),pos+vec2(-11.,2.),pos+vec2(2.,2.),ink);
                self.tri(pos+vec2(-5.,14.),pos+vec2(11.,-2.),pos+vec2(-2.,-2.),ink);
            }
            self.text(Jp,name,ax+10.,y-1.,22.,if mine{LIGHT}else{ink},0.5,0.6);
        }
        self.text(Bold,&format!("{:.0} m",d),x,y,22.,LIGHT,0.5,0.25);
        true
    }

    pub(super) fn line_result(&mut self,g:&Game)->bool{
        if g.event.rule!=Rule::Breakline{return false}
        let Some((lines,tick))=g.lines()else{return false};
        let r=lines.racers[g.me];
        use crate::race::breakline::Outcome;
        let dt=tick-r.at;
        if !(0..131).contains(&dt)||g.feedback_car().act.flash>11{return false}
        let (action,jp,tint)=match r.outcome{
            Outcome::None=>return false,
            Outcome::Vault=>("VAULT","ジャンプ加速",SUN),
            Outcome::Charge=>("REFUEL","燃料補給",ICE),
            Outcome::Smash=>("BREAK","壁を破壊",FIRE),
        };
        let x=self.w*0.5;
        let y=self.h*0.848;
        let size=41.+(23.-dt as f32).max(0.)*0.34;
        let w=self.width(Speed,action,size,1.6);
        let full=w+self.width(Jp,jp,21.,0.6)+83.;
        let l=x-full*0.5;
        self.opacity=((131-dt)as f32/25.).min(1.);
        self.skew(l,y-27.,full,54.,6.,a(INK,0.88));
        self.skew(l-6.,y-27.,w+50.,54.,6.,tint);
        self.text(Speed,action,l+18.,y,size,INK,0.,1.6);
        self.text(Jp,jp,l+w+61.,y,21.,LIGHT,0.,0.6);
        self.opacity=1.;
        true
    }

    pub(super) fn rule_hud(&mut self,g:&Game,x:f32,simple:bool){
        let f=&g.field;
        let s=&f.special;
        if s.rule==Rule::Circuit{return}
        let t=&g.track;
        let id=g.me;
        let c=g.car();
        let y=if simple&&g.event.mode!=Mode::Duel{165.}else if g.event.mode==Mode::Duel{296.}
            else if f.count==2{242.}else{282.};
        let w=275.;
        self.skew(x-4.,y-14.,w,89.,5.,a(INK,0.81));
        match s.rule{
            Rule::Breakline=>{
                if let Some((lines,_))=g.lines(){
                    let r=lines.racers[id];
                    let next=lines.gate(t,r.next,g.event.laps);
                    let status=next.map_or_else(||"FINISH".to_owned(),|v|format!("{:.0} m",(v.at-c.s).max(0.)));
                    self.text(Bold,"BREAKLINE",x+12.,y+10.,19.,SUN,0.,1.03);
                    self.text(Bold,&status,x+w-20.,y+10.,20.,LIGHT,1.,0.51);
                    self.text(Bold,&format!("JUMP  {}",r.vaults),x+13.,y+49.,19.,LIGHT,0.,0.8);
                    self.text(Bold,&format!("FUEL  {}",r.charges),x+w-21.,y+49.,19.,ICE,1.,0.8);
                }
            }
            Rule::Knockout=>{
                let last=f.remaining()-1;
                let rank=f.rank(id);
                let through=f.cuts.through(id);
                let final_pair=f.cuts.final_pair();
                let distance=(t.cut_at(f.cuts.round,g.event.laps)-c.s).max(0.);
                let just=f.cuts.at>0&&f.tick-f.cuts.at<238;
                let danger=!final_pair&&!through&&rank==last;
                let pulse=(g.clock*10.).cos()*0.5+0.5;
                let alert=danger&&distance<c.speed().max(29.)*5.2;
                let hue=if alert{FIRE}else if through||just{MINT}else{SUN};
                let name=if just{"OUT"}else if final_pair{"FINAL  2"}else if through{"SAFE"}else if danger{"DANGER"}else{"KNOCKOUT"};
                self.text(Bold,name,x+11.,y+10.,21.,hue,0.,0.66);
                let desc=if just{crate::race::DRIVERS[f.cuts.last].to_string()}
                    else if through{format!("{}/{}",f.cuts.safe.count_ones(),last)}else{format!("{distance:0.0} m")};
                self.text(Bold,&desc,x+w-22.,y+10.,20.,LIGHT,1.,0.7);
                for i in 0..8{
                    let color=if i>=f.remaining(){0x3b4654}else if i==rank{hue}
                    else if i==last&&!final_pair{FIRE}else{a(SILVER,0.87)};
                    self.skew(x+10.+i as f32*31.,y+32.,27.,9.,1.,color);
                }
                let desc=if just{format!("{} 台が残った",last+1)}else if final_pair{"先にゴールすれば勝利".into()}
                    else if through{"ゲート通過".into()}else if danger{format!("前の車まで {:0.0} m",(f.cars[f.order[last-1]].s-c.s).max(0.))}
                    else{format!("脱落ラインまで  {} 台",last-rank)};
                self.text(Jp,&desc,x+126.,y+58.,18.,LIGHT,0.5,0.7);
                if alert{
                    self.glow(vec2(self.w*0.5,self.h*0.038),281.,a(FIRE,0.16*pulse),a(FIRE,0.));
                    self.skew(self.w*0.5-151.,211.,302.,45.,5.,a(0x821e0d,0.94));
                    self.text(Jp,"１台抜いて生き残れ",self.w*0.5,233.,23.,LIGHT,0.5,1.);
                }
            },
            Rule::Battle=>{
                let you=s.points[id];let rival=s.points[1-id];
                let diff=(f.tick-s.at) as f32*crate::car::DT;
                let pop=if s.passed>0{1.-ease(diff/0.52)}else{0.};
                let won=s.passed>0&&s.owner(s.passed-1)==id;
                self.text(Speed,&format!("{you:02}"),x+14.,y+12.,43.+if won{14.*pop}else{0.},MINT,0.,1.);
                self.text(Speed,&format!("{rival:02}"),x+w-23.,y+12.,43.+if won{0.}else{14.*pop},FIRE,1.,1.);
                let goal=GATES*g.event.laps as u8;
                let d=(t.battle_gate(s.passed.min(goal-1))-c.s).max(0.);
                let alert=s.at!=0&&diff<1.75;
                let last=s.passed>=goal;
                let label=if last{"FINAL".to_owned()}else if alert{
                    if won{if s.passed%GATES==0{"YOU  +2"}else{"YOU  +1"}}else if s.passed%GATES==0{"RIVAL  +2"}else{"RIVAL  +1"}.to_string()
                }else{format!("{d:0.0} m")};
                self.text(Bold,&label,x+w*0.48,y+9.,21.,LIGHT,0.5,0.6);
                let lap=(s.passed/GATES).min(g.event.laps as u8-1);
                self.flag_row(g,x+10.,y+36.,w-27.,7.,lap);
                let (desc,hue)=if last{("FINISH",LIGHT)}
                    else if alert&&!won{("NITRO  +31%",ICE)}
                    else if alert{("NITRO  +7%",MINT)}
                    else if (s.passed+1)%GATES==0{("FINISH   x2",SUN)}
                    else{("GATE BATTLE",LIGHT)};
                self.text(Bold,desc,x+126.,y+60.,17.,hue,0.5,1.7);
            },
            Rule::Rush=>{
                let hit=&s.charges[id];
                let diff=(f.tick-hit.at)as f32*crate::car::DT;
                let glow=hit.at>0&&diff<1.08;
                let triple=glow&&hit.chain==0&&hit.gain>=0;
                let pickup=t.next_cell(hit.next,g.event.laps);
                let color=if triple||hit.chain==2{SUN}else{ICE};
                let (label,col)=if triple{("RUSH  x3",SUN)}else if glow&&hit.gain<0{("MISS",SILVER)}
                    else if glow{("CHARGE",MINT)}else{("NITRO RUSH",ICE)};
                self.text(Bold,label,x+12.,y+12.,20.,col,0.,0.6);
                if triple||glow&&hit.gain>0{
                    self.text(Bold,&if triple{"FULL".to_string()}else{format!("+{}%",hit.gain)},x+w-22.,y+11.,23.,col,1.,0.8);
                }else if let Some(cell)=pickup{
                    let d=(cell.s-c.s).max(0.);
                    let arrow=if cell.hit(c.lane){0.}else{(cell.target(c.lane)-c.lane).signum()};
                    if arrow!=0.{
                        let a=vec2(x+150.,y+10.);
                        self.tri(a-Vec2::Y*9.,a+Vec2::X*14.*arrow,a+Vec2::Y*9.,color);
                    }
                    self.text(Bold,&format!("{d:0.0} m"),x+w-24.,y+12.,21.,LIGHT,1.,0.2);
                }
                for i in 0..3{
                    let lit=triple||hit.chain>i;
                    let p=x+11.+i as f32*83.;
                    self.skew(p,y+35.,78.,9.,2.,if lit{color}else{0x475569});
                }
                self.text(Bold,&format!("GET    {:02}",hit.hits),x+8.,y+60.,17.,SILVER,0.,1.);
                self.text(Bold,"x3    FULL",x+w-25.,y+60.,17.,color,1.,1.);
            },
            _=>()
        }
    }
}
