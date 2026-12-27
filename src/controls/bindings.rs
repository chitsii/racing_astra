//! Stable on-disk indices. Append new keys at the end.
use super::*;
use serde::{Serialize,Deserialize};

#[derive(Clone,Copy,PartialEq,Eq,Debug)]
#[repr(usize)]
pub enum Action{
    Gas,Brake,Left,Right,Jump,Boost,Downshift,Upshift,Recover,Camera,Rear,LookLeft,LookRight,Rewind,Hud,Photo,Shot,Radio
}
use Action::*;
pub const ACTIONS:[Action;18]=[Gas,Brake,Left,Right,Jump,Boost,Downshift,Upshift,Recover,Camera,Rear,LookLeft,LookRight,Rewind,Hud,Photo,Shot,Radio];
pub const BUTTONS:[Action;12]=[Jump,Boost,Downshift,Upshift,Recover,Camera,Rear,Rewind,Hud,Photo,Shot,Radio];
impl Action{
    pub fn label(self)->&'static str{
        ["アクセル","ブレーキ・後退","左ハンドル","右ハンドル","ジャンプ・迎撃","ニトロ","シフトダウン","シフトアップ","コースに復帰","視点変更","後方確認","左を見る","右を見る","巻き戻し","走行表示","フォトモード","撮影","次の曲"][self as usize]
    }
    pub fn dispatch(self,g:&mut Game){
        match self{
            Downshift=>g.act(Nav::Prev),Upshift=>g.act(Nav::Next),Recover=>g.reset=true,Camera=>g.act(Nav::Camera),
            Hud=>g.act(Nav::Toggle),Photo=>g.act(Nav::Photo),Shot=>g.act(Nav::Save),Radio=>g.next_song(),_=>()
        }
    }
}
const KEYS:&[(K,&str)]=&[
    (K::KeyW,"W"),
    (K::KeyS,"S"),
    (K::KeyA,"A"),
    (K::KeyD,"D"),
    (K::Space,"SPACE"),
    (K::ShiftLeft,"SHIFT"),
    (K::KeyQ,"Q"),
    (K::KeyE,"E"),
    (K::KeyR,"R"),
    (K::KeyC,"C"),
    (K::KeyV,"V"),
    (K::KeyZ,"Z"),
    (K::KeyX,"X"),
    (K::Backspace,"BACKSPACE"),
    (K::KeyH,"H"),
    (K::KeyP,"P"),
    (K::F12,"F12"),
    (K::KeyB,"B"),
    (K::KeyF,"F"),
    (K::KeyG,"G"),
    (K::KeyI,"I"),
    (K::KeyJ,"J"),
    (K::KeyK,"K"),
    (K::KeyL,"L"),
    (K::KeyM,"M"),
    (K::KeyN,"N"),
    (K::KeyO,"O"),
    (K::KeyT,"T"),
    (K::KeyU,"U"),
    (K::KeyY,"Y"),
    (K::Digit0,"0"),
    (K::Digit1,"1"),
    (K::Digit2,"2"),
    (K::Digit3,"3"),
    (K::Digit4,"4"),
    (K::Digit5,"5"),
    (K::Digit6,"6"),
    (K::Digit7,"7"),
    (K::Digit8,"8"),
    (K::Digit9,"9"),
    (K::Numpad0,"NUM 0"),
    (K::Numpad1,"NUM 1"),
    (K::Numpad2,"NUM 2"),
    (K::Numpad3,"NUM 3"),
    (K::Numpad4,"NUM 4"),
    (K::Numpad5,"NUM 5"),
    (K::Numpad6,"NUM 6"),
    (K::Numpad7,"NUM 7"),
    (K::Numpad8,"NUM 8"),
    (K::Numpad9,"NUM 9"),
    (K::NumpadAdd,"NUM +"),
    (K::NumpadSubtract,"NUM -"),
    (K::NumpadMultiply,"NUM *"),
    (K::NumpadDivide,"NUM /"),
    (K::NumpadDecimal,"NUM ."),
    (K::Tab,"TAB"),
    (K::Home,"HOME"),
    (K::End,"END"),
    (K::PageUp,"PAGE UP"),
    (K::PageDown,"PAGE DOWN"),
    (K::Insert,"INS"),
    (K::Delete,"DEL"),
    (K::Minus,"-"),
    (K::Equal,"="),
    (K::Comma,","),
    (K::Period,"."),
    (K::Slash,"/"),
    (K::Semicolon,";"),
    (K::BracketLeft,"["),
    (K::BracketRight,"]"),
    (K::F2,"F2"),
    (K::F3,"F3"),
    (K::F4,"F4"),
    (K::F5,"F5"),
    (K::F6,"F6"),
    (K::F7,"F7"),
    (K::F8,"F8"),
    (K::F9,"F9"),
    (K::F10,"F10"),
];
pub const DIGITAL:[(u16,&str);13]=[
    (XINPUT_GAMEPAD_B,"B"),(XINPUT_GAMEPAD_A,"A"),(XINPUT_GAMEPAD_LEFT_SHOULDER,"LB"),(XINPUT_GAMEPAD_RIGHT_SHOULDER,"RB"),
    (XINPUT_GAMEPAD_X,"X"),(XINPUT_GAMEPAD_Y,"Y"),(XINPUT_GAMEPAD_RIGHT_THUMB,"RS"),(XINPUT_GAMEPAD_DPAD_LEFT,"D-PAD L"),
    (XINPUT_GAMEPAD_BACK,"VIEW"),(XINPUT_GAMEPAD_DPAD_UP,"D-PAD U"),(XINPUT_GAMEPAD_DPAD_DOWN,"D-PAD D"),
    (XINPUT_GAMEPAD_LEFT_THUMB,"LS"),(XINPUT_GAMEPAD_DPAD_RIGHT,"D-PAD R"),
];
#[derive(Clone,Debug,Serialize,Deserialize,Copy)]
#[serde(default)]
pub struct Layout{
    #[serde(deserialize_with="load_keys")]
    keys:[u8;18],
    #[serde(deserialize_with="load_buttons")]
    buttons:[u8;12],
    pub reverse:bool,pub steering:usize,pub curve:usize,pub trigger:usize,pub vibration:usize,
}
// Preserve customized older profiles when extending the list.
fn restore<const N:usize>(mut slots:Vec<u8>,defaults:[u8;N],limit:usize)->[u8;N]{
    if slots.len()>N||!valid(&slots,limit){return defaults;}
    for &preferred in &defaults[slots.len()..]{
        slots.push(if slots.contains(&preferred){
            (0..limit as u8).find(|v|!slots.contains(v)).unwrap_or(preferred)
        }else{preferred});
    }
    slots.try_into().unwrap_or(defaults)
}
fn load_keys<'de,D:serde::Deserializer<'de>>(d:D)->Result<[u8;18],D::Error>{
    Ok(restore(Vec::deserialize(d)?,Layout::default().keys,KEYS.len()))
}
fn load_buttons<'de,D:serde::Deserializer<'de>>(d:D)->Result<[u8;12],D::Error>{
    Ok(restore(Vec::deserialize(d)?,Layout::default().buttons,DIGITAL.len()))
}
impl Default for Layout{
    fn default()->Self{Self{keys:std::array::from_fn(|i|if i==17{KEYS.iter().position(|v|v.0==K::KeyM).unwrap() as u8}else{i as u8}),
        buttons:std::array::from_fn(|i|if i==11{12}else{i as u8}),
        reverse:false,steering:8,curve:5,trigger:2,vibration:10}}
}
fn swap(slots:&mut [u8],i:usize,value:u8){
    if let Some(k)=slots.iter().position(|&c|c==value){slots.swap(i,k);}else{slots[i]=value;}
}
fn valid(slots:&[u8],max:usize)->bool{
    slots.iter().enumerate().all(|(i,&k)|usize::from(k)<max&&!slots[..i].contains(&k))
}
impl Layout{
    pub fn sanitize(&mut self){
        if !valid(&self.keys,KEYS.len()){self.keys=Default::default();self.reset(0);}
        if !valid(&self.buttons,DIGITAL.len()){self.reset(1);}
        self.steering=self.steering.min(15);self.curve=self.curve.min(10);
        self.trigger=self.trigger.min(10);self.vibration=self.vibration.min(10);
    }
    pub fn reset(&mut self,page:usize){
        let default=Self::default();
        match page{
            0=>self.keys=default.keys,1=>self.buttons=default.buttons,
            _=>*self=Self{keys:self.keys,buttons:self.buttons,..default}
        }
    }
    pub fn key(&self,a:Action)->K{KEYS[self.keys[a as usize]as usize].0}
    pub fn bit(&self,a:Action)->u16{
        BUTTONS.iter().position(|&v|v==a).map_or(0,|i|DIGITAL[self.buttons[i]as usize].0)
    }
    pub fn name(&self,a:Action,pad:bool)->&'static str{
        if !pad{return KEYS[self.keys[a as usize]as usize].1}
        match a{
            Gas=>if self.reverse{"LT"}else{"RT"},Brake=>if self.reverse{"RT"}else{"LT"},
            Left|Right=>"LS",LookLeft|LookRight=>"RS",
            _=>DIGITAL[self.buttons[BUTTONS.iter().position(|&v|v==a).unwrap()]as usize].1
        }
    }
    pub fn action(&self,k:K)->Option<Action>{
        let key=if k==K::ShiftRight{K::ShiftLeft}else{k};
        ACTIONS.iter().copied().find(|&a|self.key(a)==key)
    }
    pub fn capture(&mut self,i:usize,k:K)->bool{
        let k=if k==K::ShiftRight{K::ShiftLeft}else{k};
        let Some(code)=KEYS.iter().position(|v|v.0==k)else{return false};
        swap(&mut self.keys,i,code as u8);true
    }
    pub fn button(&mut self,i:usize,code:usize){swap(&mut self.buttons,i,code as u8);}
    pub fn cycle(&mut self,i:usize,d:i32){
        let n=self.buttons[i]as i32+d;
        self.button(i,n.rem_euclid(DIGITAL.len()as i32)as usize);
    }
    pub fn axis(&self,v:i16)->f32{
        let dead=self.steering as f32*0.02;
        let x=(v as f32/32767.).clamp(-1.,1.);
        let q=((x.abs()-dead)/(1.-dead)).max(0.);
        x.signum()*q.powf(0.55+0.09*self.curve as f32)
    }
    pub fn pedal(&self,v:u8)->f32{
        let zone=self.trigger as f32*0.02;
        ((v as f32/255.-zone)/(1.-zone)).max(0.)
    }
}
#[derive(Default)]
pub struct Editor{
    pub page:usize,pub waiting:Option<usize>,pub live:[f32;3],
}
impl Game{
    pub fn key_name(&self,a:Action)->&'static str{self.profile.input.name(a,self.pad)}
    pub fn finish_capture(&mut self){
        self.dirty=true;self.bindings.waiting=None;self.cues.push(crate::game::Cue::Accept);
    }
    pub fn capture_key(&mut self,k:K){
        let Some(slot)=self.bindings.waiting else{return};
        if k==K::Escape{self.act(Nav::Back);return}
        if self.bindings.page==0{
            if self.profile.input.capture(slot,k){self.finish_capture();}
            else{self.notify("そのキーは登録できません。他のキーを選んでください");}
        }
    }
}
