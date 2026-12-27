use super::*;
use crate::profile::Highlight;
fn mark(h:Highlight)->(&'static str,u32){
    match h{Highlight::Pass=>("OVERTAKE",MINT),Highlight::Impact=>("CONTACT",SUN),
        Highlight::Stomp=>("STOMP",SUN),Highlight::Upper=>("COUNTER",ICE),
        Highlight::Spin=>("SPIN",FIRE),Highlight::Evade=>("DODGE",MINT),Highlight::Drift=>("DRIFT",MINT),
        Highlight::Jump=>("AIR TIME",SUN),Highlight::Boost=>("NITRO",ICE),Highlight::Finish=>("FINISH",LIGHT)}
}
impl Canvas{
    pub(super) fn library(&mut self,g:&Game){
        let x=self.margin();
        let y=(self.h-1080.)*0.5;
        self.rect(0.,0.,self.w,self.h,a(INK,0.84));
        self.text(Speed,"REPLAYS",x,y+139.,112.,LIGHT,0.,1.);
        self.text(Jp,"リプレイ",x+402.,y+158.,23.,SILVER,0.,2.);
        self.text(Jp,"直近 8 レースをこの PC に自動保存",self.w-x,y+161.,23.,SILVER,1.,1.);
        let list=&g.library.items;
        let Some(c)=list.get(g.selected).or_else(||list.first())else{
            self.text(Jp,"レースを完走すると、ここからリプレイを再生できます。",self.w*0.5,self.h*0.5,27.,SILVER,0.5,1.);
            self.footer(g,&[("ESC","B","戻る")]);return
        };
        let span=(self.w-x*2.-550.).min(1250.);
        for (caption,offset) in [("NO.",22.),("RACE",90.),("CIRCUIT",span*0.352),("MACHINE",span*0.643)]{
            self.text(Bold,caption,x+offset,y+275.,19.,GREY,0.,2.);
        }
        for (i,clip) in list.iter().enumerate(){
            let t=y+342.+78.*i as f32;
            let a0=i==g.selected;
            let s=clip.setup;let car=s.players[clip.me];let col=if a0{LIGHT}else{SILVER};
            self.skew(x,t-35.,span,70.,5.,if a0{FIRE}else{a(PANEL,0.92)});
            self.text(Bold,&format!("{:02}",i+1),x+22.,t,24.,col,0.,1.);
            self.text(Bold,s.mode.label(),x+90.,t,21.,col,0.,0.8);
            self.text(Bold,&COURSES[s.track].to_uppercase(),x+span*0.352,t,22.,col,0.,1.);
            let offset=x+span*0.643;
            self.skew(offset,t-9.,26.,18.,2.,PAINTS[car.paint].0);
            self.text(Bold,SPECS[car.model].name,offset+43.,t,24.,col,0.,0.8);
            self.hits.push(Hit{rect:[x,t-35.,span,70.],row:i,adjust:false});
        }
        let x=x+span+62.;let w=488.;
        let s=c.setup;
        self.rect(x,y+246.,w,679.,a(PANEL,0.9));
        let t=&g.tracks[s.track];
        self.text(Speed,&COURSES[s.track].to_uppercase(),x+31.,y+313.,65.,LIGHT,0.,1.);
        self.text(Jp,&format!("{}   /   {}   /   {} 周",if s.reverse{"逆走"}else{"順走"},crate::game::weather_name(s.track,s.weather),s.laps),x+35.,y+380.,22.,SILVER,0.,1.);
        self.route(t,vec2(x+w*0.5,y+529.),365.,189.,6.,LIGHT);
        let best=if c.best>0.{stamp(c.best)}else{"--:--.---".into()};
        let n=s.count();
        let position=if s.mode==Mode::Trial{"SOLO".into()}else if c.finish<=0.{"DNF".into()}else{format!("P{:02}    /    {:02}",c.place+1,n)};
        for (i,(name,v)) in [("POSITION",position),("BEST LAP",best),("DURATION",stamp(c.duration()))].iter().enumerate(){
            let cy=y+707.+i as f32*72.;
            self.rect(x+32.,cy-36.,w-64.,1.,a(LIGHT,0.21));
            self.text(Bold,name,x+34.,cy,19.,GREY,0.,1.3);
            self.text(Speed,v,x+w-33.,cy,39.,if i==0{MINT}else{LIGHT},1.,1.);
        }
        self.footer(g,&[("ENTER","A","再生"),("W  S","UP   DN","選択"),("ESC","B","戻る")]);
    }
    pub(super) fn markers(&mut self,g:&Game,x:f32,y:f32,w:f32){
        let k=w/g.replay.len().max(0.01);
        let at=if g.pad{"LS / RS 押し込み     見どころ"}else{"SHIFT + TAB  /  TAB     見どころ"};
        self.text(Jp,at,x+245.,y-44.,19.,SILVER,0.,0.3);
        let mut active=None;
        for &(t,kind) in &g.replay.moments{
            let (caption,col)=mark(kind);
            let mid=x+k*t;
            self.skew(mid-4.,y-7.,8.,18.,1.,INK);
            self.skew(mid-2.,y-5.,4.,14.,1.,col);
            if (t-0.48..t+0.96).contains(&g.playhead){active=Some((caption,col));}
        }
        if let Some((label,col))=active{
            self.skew(self.w*0.5-94.,62.,188.,46.,4.,a(INK,0.79));
            self.text(Bold,label,self.w*0.5,85.,21.,col,0.5,1.);
        }
        if g.duel.link.is_some()&&g.duel.lobby.ready[1-g.me]{
            self.text(Jp,"相手が再戦を希望しています",x,151.,22.,MINT,0.,1.);
        }
    }
    pub fn timeline(&self,x:f32,y:f32,drag:bool)->Option<f32>{
        let m=self.margin();
        let u=(x/self.px-m)/(self.w-2.*m);
        if drag||((-0.02..1.02).contains(&u)&&(y/self.px-(self.h-149.)).abs()<31.){Some(u.clamp(0.,1.))}else{None}
    }
}
