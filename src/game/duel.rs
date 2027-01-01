use super::*;
use crate::track::angle_wrap;
impl Game{
    pub const KEYS:&'static str="ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    pub(crate) fn opposite_grid(&self)->bool{(self.duel.score[0]^self.duel.score[1])&1!=0}
    pub fn entering(&self)->bool{matches!(self.screen,Screen::Code|Screen::Keypad)}
    pub(super) fn keypad(&mut self,nav:Nav){
        let k=self.selected.min(38);
        let x=k%9;
        let next=match nav{
            Nav::Left|Nav::Right=>{
                let w=if k<36{9}else{3};
                k/w*w+(k%w+if nav==Nav::Left{w-1}else{1})%w
            }
            Nav::Up=>if k>=36{28+(k-36)*3}else if k<9{36+x/3}else{k-9},
            Nav::Down=>if k>=36{1+(k-36)*3}else if k>=27{36+x/3}else{k+9},
            Nav::Accept=>{
                self.cues.push(Cue::Accept);
                match k{
                    36=>self.erase_code(),
                    37=>self.paste_code(),
                    38=>{self.pop();self.select(0);}
                    _=>self.type_code(&Self::KEYS[k..k+1]),
                }
                return
            }
            Nav::Prev=>{self.erase_code();return}
            Nav::Next=>{self.pop();self.select(0);return}
            _=>return
        };
        self.select(next);
    }
    pub fn type_code(&mut self,text:&str){
        if !self.entering(){return}
        for k in text.chars().filter(char::is_ascii_alphanumeric){
            if self.duel.fresh{self.duel.code.clear();self.duel.fresh=false;}
            if self.duel.code.len()<24{self.duel.code.push(k.to_ascii_uppercase());}
        }
    }
    pub fn erase_code(&mut self){
        if self.entering(){if self.duel.fresh{self.duel.fresh=false;self.duel.code.clear();}else{self.duel.code.pop();}}
    }
    pub fn copy_code(&mut self){
        if !(self.entering()||self.screen==Screen::Wait)||self.duel.code.is_empty(){return}
        #[cfg(windows)]
        let copied=clipboard_win::set_clipboard_string(&self.duel.code).is_ok();
        #[cfg(target_os="macos")]
        let copied=crate::mac::copy_code(&self.duel.code);
        #[cfg(not(any(windows,target_os="macos")))]
        let copied=false;
        self.notify(if copied{"対戦パスワードをコピーしました"}else{"コピーできませんでした"});
    }
    pub fn paste_code(&mut self){
        if !self.entering(){return}
        #[cfg(windows)]
        let text=clipboard_win::get_clipboard_string().ok();
        #[cfg(target_os="macos")]
        let text=crate::mac::paste_code();
        #[cfg(not(any(windows,target_os="macos")))]
        let text:Option<String>=None;
        if let Some(s)=text{
            self.duel.fresh=true;self.type_code(&s);return
        }
        self.notify("貼り付けできませんでした");
    }
    pub fn room(&mut self,role:usize){
        self.duel=Duel{fresh:role==0,sync:Sync::new(role),code:if role==0{crate::link::new_password()}else{String::new()},..Default::default()};
        self.push(Screen::Code);
    }
    pub fn connect(&mut self){
        if self.duel.code.len()<8{self.notify("英数字で 8 文字以上の対戦パスワードを入力してください");return}
        let me=self.duel.sync.me;
        self.duel.link=Some(Link::open(self.duel.code.clone(),me,self.preview(),self.profile.network));
        self.duel.since=0.;self.duel.status="接続を準備しています";
        self.push(Screen::Wait);
    }
    pub fn poll_duel(&mut self,dt:f32,now:Instant){
        self.duel.since+=dt;self.duel.idle+=dt;
        let mut catchup=false;
        while let Some(update)=self.duel.link.as_ref().and_then(Link::read){
            match update{
                Update::Searching=>{self.duel.status=if self.duel.sync.me==0{"友達の参加を待っています"}else{"ルームを探しています"};}
                Update::Linked(s)=>{
                    let me=self.duel.link.as_ref().unwrap().me;
                    self.duel=Duel{link:self.duel.link.take(),sync:Sync::new(me),status:"スタートを同期中",
                        lobby:crate::link::Lobby::new(s),score:self.duel.score,..Default::default()};
                    self.go_grid(s,me);self.cues.push(Cue::Ready);
                }
                Update::Start(at)=>{self.duel.launch=Some(at);}
                Update::Info{ping,direct}=>{self.duel.ping=ping;self.duel.direct=direct;}
                Update::Input(mut bytes)=>{
                    if bytes.first()==Some(&0x42){self.duel.peer_done=true;bytes[0]=0x41;}
                    if self.duel.completed{continue}
                    if bytes.first()==Some(&crate::rollback::RESULT){
                        if let Some(end)=self.duel.sync.result(&bytes,&self.track,&self.event,&self.field){
                            self.duel.peer_done=true;
                            self.finish(end);catchup=false;
                        }
                    }else if self.duel.sync.receive(&bytes)||self.duel.sync.sideband(&bytes,&self.track,&self.event){catchup=true;}
                }
                Update::Offer(proposal)=>{
                    let l=&mut self.duel.lobby;
                    let locked=l.ready[self.me];
                    if l.apply(1-self.me,proposal){
                        if l.ready[1-self.me]{self.cues.push(Cue::Ready);}
                        if locked&&!l.ready[self.me]{
                            self.selected=0;
                            self.notify("次戦の条件が変わりました。再戦するにはもう一度決定してください");
                        }
                    }
                }
                Update::Left|Update::Failed=>{
                    self.duel.link=None;
                    if self.duel.completed{
                        self.duel.closed=true;
                        if self.is_replay(){
                            if let Some(row)=self.prev.iter_mut().find(|e|e.0==Screen::Results){row.1=0;}
                            self.notify("対戦相手が退室しました");
                            return
                        }
                        self.prev.clear();self.change(Screen::Results,0);return
                    }
                    if self.screen==Screen::Wait{
                        self.pop();self.notify("接続できません。対戦パスワードと通信環境を確認してください");
                    }else{
                        self.home();self.notify("対戦相手との接続が切れました");
                    }
                    return
                }
            }
        }
        if self.screen==Screen::Loading&&self.load_frame&&self.duel.launch.is_some_and(|at|now>=at){
            self.change(Screen::Run,0);
        }
        for (i,(ds,dx,da,dh)) in self.duel.correction.iter_mut().enumerate(){
            let decay=(-dt*if i==self.me{24.}else{14.}).exp();*ds*=decay;*dx*=decay;*da*=decay;*dh*=(-dt*24.).exp();
        }
        if catchup{
            let prior=self.field.cars;
            self.duel.sync.reconcile(&mut self.field,&self.track,&self.event);
            for (i,(ds,dx,da,dh)) in self.duel.correction.iter_mut().enumerate(){
                let c=&self.field.cars[i];let o=prior[i];
                if self.track.apart(c.s,c.lane,o.s,o.lane){
                    *ds=0.;*dx=0.;*da=0.;*dh=0.;
                    continue
                }
                *ds=(*ds+o.s-c.s).clamp(-4.,4.);
                *dx=(*dx+o.lane-c.lane).clamp(-1.3,1.3);
                *da=(*da+angle_wrap(o.yaw-c.yaw)).clamp(-0.41,0.41);
                *dh=(*dh+o.road_height(&self.track)-c.road_height(&self.track)).clamp(-0.84,0.48);
            }
        }
        if self.duel.sync.waiting()&&self.live(){self.duel.wait+=dt;}else{self.duel.wait=0.;}
        if self.duel.completed&&self.duel.idle>if self.duel.peer_done{0.32}else{0.114}||
            self.live()&&self.duel.idle>0.042{self.packet();}
    }
    /// Barrier choices are shared and visible from the switch more than a
    /// second out. Do not guess a side or shatter a wall on a predicted hit.
    pub(crate) fn lines(&self)->Option<(&crate::race::breakline::Lines,i32)>{
        if self.is_replay()&&self.attempt().is_none(){return self.replay.lines_at(self.playhead);}
        let f=if self.live()&&self.duel.link.is_some()&&!self.duel.completed{
            self.duel.sync.known(&self.field)
        }else{self.driving_field()};
        f.special.lines.as_ref().map(|l|(l,f.tick))
    }

    /// Driving and the jump stay predictive. A confirmed hit owns the
    /// announcement, spin, sparks, transient sound and strong vibration.
    /// A late counter must not play a false victory and then a loss.
    pub fn present_hit(&self,i:usize,c:&mut Car){
        if self.duel.link.is_none()||self.duel.completed||!self.live()||i>=2{return}
        let base=self.duel.sync.known(&self.field);
        let known=&base.cars[i];
        if let (Some(p),Some(k))=(&self.field.special.lines,&base.special.lines)
            &&p.racers[i].outcome==crate::race::breakline::Outcome::Smash&&p.racers[i].next!=k.racers[i].next{
            c.impact=known.impact;c.scrape=known.scrape;c.rail=known.rail;
            c.touch=known.touch;c.hits=known.hits;
        }
        let (a,b)=(c.act,known.act);
        if (a.stomps,a.uppers,a.taken)!=(b.stomps,b.uppers,b.taken){
            c.impact=known.impact;c.scrape=known.scrape;c.rail=known.rail;
            c.touch=known.touch;c.hits=known.hits;
            // A speculative rebound also triggers pad, boost and lift FX.
            // Preserve the immediate local jump while deferring its reward.
            c.arc.tap=known.arc.tap;c.arc.pad=known.arc.pad;
            if a.clash!=crate::car::action::Clash::Upper{c.arc.launch=known.arc.launch;}
        }
        c.act.evade.burst=b.evade.burst;c.act.evade.count=b.evade.count;
        c.act.spin=b.spin;c.act.flash=b.flash;c.act.guard=b.guard;
        c.act.clash=b.clash;c.act.combo=b.combo;
        c.act.stomps=b.stomps;c.act.uppers=b.uppers;c.act.taken=b.taken;
    }
    pub fn feedback_car(&self)->Car{
        let mut c=self.driving_field().cars[self.me];self.present_hit(self.me,&mut c);c
    }
    pub(super) fn duel_rate(&self)->f32{
        if self.duel.link.is_none(){return 1.}
        let s=&self.duel.sync;
        let ahead=s.head as f32-s.last_remote as f32;
        let ideal=self.duel.ping.min(700)as f32*0.06+2.;
        if ahead< -1. {1.+((-ahead+ideal)*0.005).min(0.16)}
        else if ahead>ideal+5.{1.-((ahead-ideal-5.)*0.004).min(0.12)}
        else{1.}
    }
    pub(super) fn packet(&mut self){
        if let Some(link)=&self.duel.link{
            if self.duel.completed&&!self.duel.peer_done&&self.me==0{
                if let Some(summary)=self.duel.sync.result_packet(&self.field){
                    self.duel.bytes+=summary.len()as u64+1;link.send(summary);self.duel.idle=0.;return;
                }
            }else if !self.duel.completed&&let Some(msg)=self.duel.sync.maintenance(&self.field){
                self.duel.bytes+=msg.len()as u64+1;link.send(msg);
            }
            let mut packet=self.duel.sync.packet();
            if self.duel.completed{packet[0]=0x42;}
            self.duel.bytes+=packet.len()as u64+1;link.send(packet);self.duel.idle=0.;
        }
    }
    pub fn rematch(&mut self,next:Setup,ready:bool){
        let Some(link)=&self.duel.link else{self.home();return};
        if self.duel.lobby.ready[self.me]||!self.duel.completed{return}
        let offer=self.duel.lobby.propose(self.me,next,ready);
        if !link.offer(offer){self.notify("通信中です。もう一度お試しください");return}
        self.duel.lobby.apply(self.me,offer);
        if ready&&self.screen==Screen::Match{
            self.pop();self.selected=0;
        }
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn keyboard_and_controller_agree(){
        let mut g=Game::new(Profile::default(),false);
        g.room(0);
        assert_eq!(g.duel.code.len(),14);
        g.type_code(" a-bc dEf 1_2.");
        assert_eq!(g.duel.code,"ABCDEF12");
        g.act(Nav::Help);assert!(g.duel.masked);
        g.act(Nav::Back);assert!(g.duel.code.is_empty());
        g.room(1);g.act(Nav::Down);g.act(Nav::Accept);
        assert_eq!(g.screen,Screen::Keypad);
        for code in b"ABCDEF12" {
            let k=Game::KEYS.as_bytes().iter().position(|v|v==code).unwrap();
            g.select(k);g.act(Nav::Accept);
        }
        g.act(Nav::Prev);g.act(Nav::Accept);
        for id in 0..39 {
            for nav in [Nav::Up,Nav::Left,Nav::Down,Nav::Right]{
                g.select(id);g.act(nav);assert!(g.selected<39);
            }
        }
        g.act(Nav::Next);
        assert_eq!(g.screen,Screen::Code);assert_eq!(g.selected,0);
        assert_eq!(g.duel.code,"ABCDEF12");
        g.type_code(&"W".repeat(40));assert_eq!(g.duel.code.len(),24);
    }
}
