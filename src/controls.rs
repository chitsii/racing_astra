use crate::{game::{Game,Nav,Screen,CameraInput},car::Input};
pub mod bindings;
#[cfg(target_os="macos")]
mod apple;
mod pad;
use pad::PadState;
#[cfg(test)]mod tests;
use bindings::Action;
use std::collections::HashSet;
use winit::{event::{KeyEvent,ElementState},keyboard::{PhysicalKey,KeyCode as K}};

#[derive(Default)]
pub struct Controls{
    held:HashSet<K>,drive_keys:HashSet<K>,
    pad:Pad,
    menu_scroll:Option<(Screen,f32)>,
    pub pointer:(f32,f32),pub dragging:bool,
}
impl Controls{
    pub fn release(&mut self){self.held.clear();self.drive_keys.clear();self.dragging=false;self.menu_scroll=None;self.pad.motors(0.,0.);}
    fn transition(&self,g:&mut Game,k:K){
        if !g.focused||g.screen!=Screen::Run&&g.attempt().is_none(){return;}
        let map=g.profile.input;
        let down=|key|self.held.contains(&key);
        let active=|a|down(map.key(a))||(map.key(a)==K::ShiftLeft&&down(K::ShiftRight));
        use Action::*;
        let action=match k{
            K::ArrowLeft=>Left,K::ArrowRight=>Right,K::ArrowUp=>Gas,K::ArrowDown=>Brake,
            _=>match map.action(k){Some(a)=>a,None=>return},
        };
        let q=&mut g.input_edges;
        match action{
            Gas=>q.gas.note((active(Gas)||down(K::ArrowUp))as i8),
            Brake=>q.brake.note((active(Brake)||down(K::ArrowDown))as i8),
            Jump=>q.jump.note(active(Jump)as i8),
            Boost=>q.boost.note(active(Boost)as i8),
            Left|Right=>q.axis.note(((active(Right)as i8-active(Left)as i8)
                +(down(K::ArrowRight)as i8-down(K::ArrowLeft)as i8)).signum()),
            _=>{}
        }
    }
    pub fn key(&mut self,g:&mut Game,ev:KeyEvent){
        let PhysicalKey::Code(k)=ev.physical_key else{return};
        self.key_input(g,k,ev.state,ev.repeat,ev.text.as_deref());
    }
    fn key_input(&mut self,g:&mut Game,k:K,state:ElementState,repeat:bool,text:Option<&str>){
        if state==ElementState::Released{
            self.drive_keys.remove(&k);
            if self.held.remove(&k){self.transition(g,k);}
            return
        }
        if !g.focused{return}
        // Holding the throttle through the finish or the last lesson must
        // never cycle result actions when Windows repeats the same W key.
        if repeat&&self.drive_keys.contains(&k){return}
        if g.screen==Screen::Run||g.attempt().is_some(){self.drive_keys.insert(k);}
        g.pad=false;
        if g.bindings.waiting.is_some(){
            if !repeat{g.capture_key(k);}return
        }
        if self.held.insert(k){self.transition(g,k);}
        if k==K::Space&&!repeat&&g.begin_retry(){return}
        if g.attempt().is_some()&&!matches!(k,K::Escape|K::F11|K::F12){return}
        if g.screen==Screen::Run&&!matches!(k,K::Escape|K::F1|K::F11){
            if !repeat&&let Some(a)=g.profile.input.action(k){a.dispatch(g);}
            return
        }
        let shortcut=self.held.contains(&K::ControlLeft)||self.held.contains(&K::ControlRight)
            ||cfg!(target_os="macos")&&(self.held.contains(&K::SuperLeft)||self.held.contains(&K::SuperRight));
        if shortcut&&k==K::KeyC{if !repeat{g.copy_code();}return}
        if g.entering(){
            if shortcut&&k==K::KeyV{if !repeat{g.paste_code();}return;}
            if k==K::Backspace{g.erase_code();return;}
            if k==K::Tab&&g.screen==Screen::Keypad{g.act(Nav::Next);return}
            if let Some(s)=text&&s.chars().any(|c|c.is_ascii_alphanumeric()){
                g.type_code(s);return;
            }
        }
        let nav=match k{
            K::F11=>Nav::Quick,K::F12=>Nav::Save,K::F1=>Nav::Help,
            K::Tab if matches!(g.screen,Screen::Replay|Screen::Results)=>Nav::Moment(!self.held.contains(&K::ShiftLeft)&&!self.held.contains(&K::ShiftRight)),
            K::Escape=>Nav::Back,K::Enter|K::NumpadEnter=>Nav::Accept,
            K::Space if g.screen!=Screen::Run&&!g.inspecting()=>Nav::Accept,

            K::KeyC=>Nav::Camera,K::KeyH=>Nav::Toggle,K::KeyP=>Nav::Photo,
            K::KeyQ=>Nav::Prev,K::KeyE=>Nav::Next,
            K::ArrowLeft|K::KeyA=>Nav::Left,K::ArrowRight|K::KeyD=>Nav::Right,
            K::ArrowUp|K::KeyW=>Nav::Up,K::ArrowDown|K::KeyS=>Nav::Down,
            _=>return
        };
        if repeat&&!matches!(nav,Nav::Left|Nav::Right|Nav::Up|Nav::Down)&&
            !(g.screen==Screen::Photo&&matches!(nav,Nav::Prev|Nav::Next)){return}
        g.act(nav);
    }
    pub fn scroll(&mut self,g:&mut Game,dy:f32){
        if dy==0.{return}
        if g.screen==Screen::Photo {g.photo.dist=(g.photo.dist-dy*0.42).clamp(0.5,45.);}
        else {g.act(if dy>0.{Nav::Up}else{Nav::Down});}
    }
    pub fn scroll_pixels(&mut self,g:&mut Game,points:f32,started:bool){
        // Trackpads send a stream of small deltas, often including an inertial tail.
        if g.screen==Screen::Photo{
            self.menu_scroll=None;
            self.scroll(g,points*0.03);
            return
        }
        let previous=match self.menu_scroll{
            Some((screen,sum)) if !started&&screen==g.screen&&sum*points>=0.=>sum,
            _=>0.,
        };
        let sum=previous+points;
        self.menu_scroll=Some((g.screen,sum%32.));
        if sum.abs()>=32.{self.scroll(g,sum);}
    }
    pub fn drag(&mut self,g:&mut Game,x:f32,y:f32){
        g.pad=false;
        let (u,v)=self.pointer;
        if self.dragging{
            if matches!(g.screen,Screen::Garage|Screen::Design){g.rotate-=(x-u)*0.006;g.rise=(g.rise+(y-v)*0.011).clamp(-1.01,3.48);}
            if g.screen==Screen::Photo{
                g.photo.az-=(x-u)*0.006;g.photo.height=(g.photo.height+(y-v)*0.012).clamp(0.14,32.);
            }
        }
        self.pointer=(x,y);
    }
    pub fn poll(&mut self,g:&mut Game,dt:f32)->(Input,CameraInput){
        let (mut v,mut cam)=if g.focused{self.pad.poll(g,dt)}else{(Input::default(),CameraInput::default())};
        let on=|key:K|if self.held.contains(&key){1.0f32}else{0.};
        let axis=|a:K,b:K|on(b)-on(a);
        use Action::*;
        let map=g.profile.input;
        let held=|a|{let k=map.key(a);if k==K::ShiftLeft{on(k).max(on(K::ShiftRight))}else{on(k)}};
        let turn:f32=held(Right)-held(Left)+axis(K::ArrowLeft,K::ArrowRight);
        if turn!=0.{v.turn=turn.clamp(-1.,1.);v.analog=false;}
        v.gas=if g.inspecting(){v.gas.max(on(K::Space))}else{v.gas.max(held(Gas)).max(on(K::ArrowUp))};
        v.stop=v.stop.max(held(Brake)).max(on(K::ArrowDown));
        v.slide|=held(Jump)>0.;
        v.boost|=held(Boost)>0.;
        cam.rewind|=held(Rewind)>0.;
        if g.screen==Screen::Run{cam.spin+=held(LookRight)-held(LookLeft);}
        cam.back|=held(Rear)>0.||on(K::KeyB)>0.&&map.action(K::KeyB).is_none();
        if matches!(g.screen,Screen::Photo|Screen::Garage|Screen::Design){
            cam.spin+=if matches!(g.screen,Screen::Garage|Screen::Design){axis(K::KeyZ,K::KeyX)}else{axis(K::KeyA,K::KeyD)};
            cam.pitch+=axis(K::KeyS,K::KeyW);cam.dolly+=axis(K::KeyX,K::KeyZ);
            cam.tilt+=axis(K::ArrowLeft,K::ArrowRight);if !g.inspecting(){cam.zoom+=axis(K::ArrowDown,K::ArrowUp);}
            cam.aperture+=axis(K::KeyF,K::KeyG);cam.focus+=axis(K::KeyT,K::KeyY);
        }
        (v,cam)
    }
}
#[derive(Default)]
struct Pad{
    #[cfg(windows)]
    slot:Option<u32>,
    #[cfg(windows)]
    motor:[u16;2],
    #[cfg(target_os="macos")]
    apple:apple::Controller,
    search:f32,last:u16,direction:Option<Nav>,repeat:f32,refresh:f32,
}
impl Drop for Pad{fn drop(&mut self){self.motors(0.,0.);}}
#[cfg(windows)]
use windows_sys::Win32::UI::Input::XboxController::{XInputGetState,XInputSetState,XINPUT_STATE,XINPUT_VIBRATION};
#[cfg(windows)]
impl Pad{
    fn read(&mut self,g:&mut Game,dt:f32)->Option<PadState>{
        let mut state=XINPUT_STATE::default();
        // XInput queries for an empty slot can be slow on some USB drivers.
        if let Some(slot)=self.slot{
            if unsafe{XInputGetState(slot,&mut state)}==0{return Some(state.Gamepad.into())}
            self.slot=None;self.motor=[0;2];
            self.disconnected(g);
        }
        self.search-=dt;
        if self.search<=0.{
            self.search=1.5;
            for id in 0..4{
                if unsafe{XInputGetState(id,&mut state)}==0{
                    self.slot=Some(id);return Some(state.Gamepad.into())
                }
            }
        }
        None
    }
    fn motors(&mut self,large:f32,fine:f32){
        let Some(slot)=self.slot else{return};
        let value=[(large*58000.)as u16,(fine*58000.)as u16];
        if self.motor==value{return}
        let v=XINPUT_VIBRATION{wLeftMotorSpeed:value[0],wRightMotorSpeed:value[1]};
        unsafe{XInputSetState(slot,&v);}
        self.motor=value;
    }
}
#[cfg(not(any(windows,target_os="macos")))]
impl Pad {
    fn read(&mut self,_:&mut Game,_:f32)->Option<PadState>{None}
    fn motors(&mut self,_:f32,_:f32){}
}
impl Pad {
    fn disconnected(&mut self,g:&mut Game){
        self.last=0;self.direction=None;self.repeat=0.;self.refresh=0.;
        if g.pad&&g.screen==Screen::Run&&g.event.mode!=crate::race::Mode::Duel{g.act(Nav::Back);}
        g.pad=false;g.notify("コントローラーの接続が切れました");
    }
    fn poll(&mut self,g:&mut Game,dt:f32)->(Input,CameraInput){
        let Some(x)=self.read(g,dt) else{g.bindings.live=[0.;3];return Default::default()};
        self.apply(g,x,dt)
    }
    fn apply(&mut self,g:&mut Game,x:PadState,dt:f32)->(Input,CameraInput){
        let layout=g.profile.input;
        let buttons=x.buttons;
        let press=|bit:u16|buttons&bit!=0;
        let last=self.last;
        let edge=|bit|last&bit==0&&press(bit);
        self.last=buttons;
        let axis=|v:i16|{let x=v as f32/32768.;x.signum()*((x.abs()-0.166)/0.834).max(0.)};
        let (lx,ly,rx,ry)=(axis(x.lx),axis(x.ly),axis(x.rx),axis(x.ry));
        let turn=layout.axis(x.lx);
        let (mut gas,mut stop)=(layout.pedal(x.right_trigger),layout.pedal(x.left_trigger));
        if layout.reverse{std::mem::swap(&mut gas,&mut stop);}
        if last!=buttons||lx.abs().max(ly.abs()).max(rx.abs()).max(ry.abs())>0.34||gas.max(stop)>0.13{g.pad=true;}
        g.bindings.live=[turn,gas,stop];
        if let Some(i)=g.bindings.waiting{
            if edge(pad::START){g.act(Nav::Back);}
            else if g.bindings.page==1&&let Some(id)=bindings::DIGITAL.iter().position(|b|edge(b.0)){
                g.profile.input.button(i,id);g.finish_capture();
            }
            return Default::default()
        }
        let practice=g.attempt().is_some();
        let game=g.screen==Screen::Run||practice;
        let photo=g.screen==Screen::Photo;
        let replay=g.screen==Screen::Replay;
        if edge(pad::START){g.act(if replay||game||matches!(g.screen,Screen::Pause|Screen::Leave){Nav::Pause}else{Nav::Accept});}
        else if practice{/* Driving inputs are sampled below. START leaves the exercise. */}
        else if game{
            for a in bindings::BUTTONS{
                if edge(layout.bit(a)){a.dispatch(g);if g.screen!=Screen::Run{break}}
            }
        }
        else if edge(pad::B)&&!game{g.act(Nav::Back);}
        else if edge(pad::A)&&!game{if !g.begin_retry(){g.act(Nav::Accept);}}
        else if edge(pad::Y){g.act(if photo||game||replay||g.on_stand(){Nav::Camera}else{Nav::Help});}
        else if edge(pad::X){
            if game{g.reset=true;}
            else if replay{g.act(Nav::Photo);}
            else if g.screen==Screen::Keypad{g.erase_code();}
            else if g.entering(){g.paste_code();}
        }
        else if (replay||g.screen==Screen::Results)&&edge(pad::RIGHT_THUMB){g.act(Nav::Moment(true));}
        else if replay&&edge(pad::LEFT_THUMB){g.act(Nav::Moment(false));}
        else if edge(pad::LEFT_SHOULDER){g.act(Nav::Prev);}
        else if edge(pad::RIGHT_SHOULDER){g.act(Nav::Next);}
        else if edge(pad::BACK){g.act(Nav::Toggle);}
        let up=press(pad::DPAD_UP);let down=press(pad::DPAD_DOWN);
        let left=press(pad::DPAD_LEFT);let right=press(pad::DPAD_RIGHT);
        if !game&&!photo{
            let dir=if up||ly>0.59{Some(Nav::Up)}else if down||ly< -0.59{Some(Nav::Down)}
                else if left||lx< -0.59{Some(Nav::Left)}else if right||lx>0.59{Some(Nav::Right)}else{None};
            self.repeat-=dt;
            if let Some(n)=dir&&(self.direction!=dir||self.repeat<=0.){g.act(n);self.repeat=if self.direction!=dir{0.36}else{0.123};}
            self.direction=dir;
        }
        self.refresh-=dt;
        if game&&(!practice||g.playing)&&!g.rewind.active&&g.school.is_none_or(|d|d.moving())&&g.profile.rumble&&g.focused&&g.pad{
            if self.refresh<=0.{
                self.refresh=0.022;
                let c=g.feedback_car();
                let gain=layout.vibration as f32*0.1;
                let q=c.arc;
                let launch=if q.flight(){(q.launch*3.2-0.46).max(0.)}else{0.};
                let hit=(c.act.flash as f32-112.).clamp(0.,25.)*0.04;
                let strike=hit*hit;
                let rise=c.act.clash==crate::car::action::Clash::Upper;
                let slam=(q.land*5.-9.).max(0.).powi(2)*q.impact;
                let gravel=if g.track.gravel()&&!q.flight(){(c.speed()/42.).min(1.)*(0.082+0.038*(c.s*1.13).sin()+g.track.water(c.s)*0.27)}else{0.};
                let rail=if g.track.magnetic(){(c.speed()/99.).min(1.)*(1.-g.track.frame(c.s).u.y)*0.068}else{0.};
                self.motors(gain*(strike*if rise{0.53}else{1.}+slam*0.86+q.tap*0.63+launch*0.31+rail+gravel*0.62+c.impact*c.impact*1.16+c.scrape*0.36+c.shift*2.2+c.nitro()*0.156+c.skid*0.13),
                    gain*(strike*if rise{1.}else{0.48}+slam*0.55+launch*0.18+gravel+q.pulse()*0.11+c.impact*0.65+c.curb*0.36+c.scrape*0.51+c.skid*0.25+c.gas*(c.rpm/c.spec().redline).powi(7)*0.22));
            }
        }else if g.inspecting()&&g.profile.rumble&&g.focused&&g.pad{
            let k=layout.vibration as f32*0.1;
            self.motors(k*g.bench.pop*1.39,k*(g.bench.gas*0.123+g.bench.pop*2.61));
        }else{self.motors(0.,0.);}
        let v=Input{turn,analog:true,gas,stop,boost:press(layout.bit(Action::Boost)),slide:press(layout.bit(Action::Jump)),..Default::default()};
        let cam=CameraInput{
            rewind:game&&press(layout.bit(Action::Rewind)),back:press(layout.bit(Action::Rear))||ry< -0.69,
            spin:if photo{lx}else{rx},pitch:ly,dolly:if layout.reverse{stop-gas}else{gas-stop},zoom:ry,tilt:rx,
            aperture:(up as i32-down as i32)as f32,focus:(right as i32-left as i32)as f32,
        };
        (v,cam)
    }
}
