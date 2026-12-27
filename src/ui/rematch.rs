use super::*;
use crate::game::weather_name;

fn conditions(s:&crate::race::Setup)->String{
    format!("{}    /    {}    /    {} LAP{}",if s.reverse{"逆走"}else{"順走"},weather_name(s.track,s.weather),s.laps,if s.laps==1{""}else{"S"})
}

impl Canvas{
    fn driver_pair(&mut self,g:&Game,x:f32,y:f32,w:f32){
        let l=&g.duel.lobby;
        for i in 0..2{
            let who=g.me^i;
            let car=l.setup.players[who];
            let col=if l.ready[who]{MINT}else{SILVER};
            let at=y+i as f32*46.;
            self.text(Bold,if i==0{"YOU"}else{"RIVAL"},x,at,20.,LIGHT,0.,1.);
            self.skew(x+91.,at-9.,28.,17.,2.,PAINTS[car.paint].0);
            self.text(Bold,SPECS[car.model].name,x+138.,at,23.,LIGHT,0.,0.4);
            self.dot(vec2(x+w-93.,at),5.,col);
            self.text(Bold,if l.ready[who]{"READY"}else{"SETUP"},x+w-78.,at,20.,col,0.,1.);
        }
    }
    pub(super) fn next_race(&mut self,g:&Game,x:f32,y:f32){
        let s=g.duel.lobby.setup;
        let t=&g.tracks[s.track];
        self.rect(x,y,517.,578.,a(INK,0.84));
        self.text(Bold,if g.me==0{"HOST"}else{"GUEST"},x+31.,y+49.,22.,MINT,0.,1.8);
        self.text(Bold,&format!("ROUND   {:02}",g.duel.score.iter().sum::<u32>()+1),x+486.,y+49.,22.,LIGHT,1.,1.8);
        self.text(Bold,s.rule.heading(),x+258.,y+49.,20.,SILVER,0.5,1.);
        self.text(Speed,&COURSES[s.track].to_uppercase(),x+31.,y+114.,63.,LIGHT,0.,1.);
        self.route(t,vec2(x+258.,y+265.),397.,176.,5.,LIGHT);
        self.text(Jp,&conditions(&s),x+31.,y+404.,23.,LIGHT,0.,1.);
        self.rect(x+31.,y+444.,455.,1.,a(LIGHT,0.24));
        self.driver_pair(g,x+31.,y+486.,455.);
        if g.me==1{
            self.text(Jp,"コースとレース条件はホストが選びます。",self.margin(),y+527.,21.,SILVER,0.,0.2);
        }
    }
    pub(super) fn rematch_result(&mut self,g:&Game,x:f32,y:f32){
        let d=&g.duel;
        let f=&g.field;
        let scores=format!("YOU    {}    /    {}    RIVAL",d.score[g.me],d.score[1-g.me]);
        self.text(Bold,"SESSION",x+12.,y+537.,20.,GREY,0.,2.);
        self.text(Bold,&scores,x+146.,y+537.,25.,LIGHT,0.,2.);
        let gap=f.clock[0].finish-f.clock[1].finish;
        if f.finished(0)&&f.finished(1){
            self.text(Bold,&format!("GAP    {:0.3} s",gap.abs()),x+717.,y+537.,23.,MINT,1.,1.2);
        }
        if d.closed{self.text(Jp,"対戦相手が退出しました",x+16.,y+664.,25.,SILVER,0.,1.);return}
        let s=d.lobby.setup;
        self.rect(x,y+589.,741.,227.,a(PANEL,0.82));
        self.text(Bold,&format!("NEXT  /  {}",s.rule.heading()),x+24.,y+626.,20.,MINT,0.,1.);
        if d.lobby.ready[1-g.me]&&!d.lobby.ready[g.me]{
            self.text(Jp,"対戦相手が再戦を希望しています",x+717.,y+626.,21.,MINT,1.,0.2);
        }
        self.text(Jp,LOCATIONS[s.track],x+24.,y+674.,24.,LIGHT,0.,0.6);
        self.text(Jp,&conditions(&s),x+717.,y+674.,22.,LIGHT,1.,0.8);
        self.rect(x+24.,y+706.,693.,1.,a(LIGHT,0.2));
        self.driver_pair(g,x+24.,y+740.,693.);
    }
}
