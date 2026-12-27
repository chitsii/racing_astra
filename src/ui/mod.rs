mod canvas;
mod menu;
mod hud;
mod action;
mod stunt;
mod special;
mod attack;
mod rematch;
mod tuning;
mod challenges;
mod bindings;
mod library;
mod scores;
mod review;
mod instruments;
pub use canvas::Canvas;
use canvas::{Face::*,Hit,a};
use crate::{game::{Game,Screen},race::{Mode,Rule,stamp},car::{SPECS,PAINTS},track::{Track,COURSES,LOCATIONS},profile::Profile};
use glam::{vec2,Vec2,Vec3Swizzles};

const INK:u32=0x060b14;
const PANEL:u32=0x0d1826;
const LIGHT:u32=0xffffff;
const SILVER:u32=0xd4dfe9;
const GREY:u32=0xaabcca;
const FIRE:u32=0xff5225;
const SUN:u32=0xffba55;
const MINT:u32=0x56f3cc;
const ICE:u32=0x56c9ff;

fn ease(x:f32)->f32{1.-(1.-x.clamp(0.,1.)).powi(3)}
impl Canvas{
    pub fn draw(&mut self,g:&Game,w:u32,h:u32){
        self.begin(w,h);
        if !g.hidden{match g.screen{
            Screen::Run=>self.hud(g),
            Screen::Loading=>self.loading(g),
            Screen::Missions=>self.missions(g),
            Screen::Optics=>self.optics(g),
            Screen::Bindings=>self.bindings(g),
            Screen::Results if g.event.mission().is_some()=>self.challenge_result(g),
            Screen::Results=>self.results(g),
            Screen::Replay=>self.replay(g),
            Screen::Photo=>self.photo(g),
            Screen::Controls=>self.controls(g),Screen::FlightGuide=>self.flight_guide(g),
            Screen::Keypad=>self.keypad(g),
            Screen::Stats=>self.records(g),
            Screen::Library=>self.library(g),
            _=>self.menu(g),
        }}
        if g.toast.1>0.{
            let txt=&g.toast.0;
            let cx=self.w*0.5;let y=self.h-143.;
            let w=self.width(Jp,txt,22.,0.)+62.;
            self.opacity=(g.toast.1*4.).min(1.);
            self.skew(cx-w*0.5,y-26.,w,52.,4.,a(INK,0.94));
            self.text(Jp,txt,cx,y,22.,LIGHT,0.5,0.);
            self.opacity=1.;
        }
        if g.hud_flash>0.{self.rect(0.,0.,self.w,self.h,a(LIGHT,0.36*g.hud_flash/0.16));}
    }
    fn margin(&self)->f32{(self.w*0.046).min(194.)}
    fn logo(&mut self,x:f32,y:f32,h:f32,cl:u32){
        let p=|i:f32,j:f32|vec2(x+i*h/74.,y+j*h/74.);
        self.quad([p(0.,74.),p(54.,0.),p(78.,0.),p(26.,74.)],[cl;4]);
        self.quad([p(43.,74.),p(79.,24.),p(76.,62.),p(68.,74.)],[cl;4]);
        self.quad([p(79.,24.),p(103.,74.),p(80.,74.),p(76.,62.)],[cl;4]);
    }
    fn titlemark(&mut self,x:f32,y:f32,h:f32){
        self.logo(x,y,h,FIRE);
        self.text(Speed,"ASTRA",x+h*1.65,y+h*0.50,h*1.43,LIGHT,0.,h*0.024);
    }
    fn key(&mut self,k:&str,tag:&str,x:f32,y:f32)->f32{
        let w=(self.width(Bold,k,19.,0.)+20.).max(32.);
        self.skew(x,y-15.,w,30.,2.,a(LIGHT,0.92));
        self.text(Bold,k,x+w*0.5,y,19.,INK,0.5,0.);
        self.text(Jp,tag,x+w+12.,y-1.,20.,LIGHT,0.,0.4)+35.
    }
    fn footer(&mut self,g:&Game,tags:&[(&str,&str,&str)]){
        let y=self.h-58.;
        self.fade(0.,y-89.,self.w,152.,a(INK,0.),a(INK,0.9));
        let mut x=self.margin();
        for &(key,pad,tag) in tags{
            x=self.key(if g.pad{pad}else{key},tag,x,y);
        }
    }
    fn route(&mut self,t:&Track,center:Vec2,w:f32,h:f32,weight:f32,col:u32)->(Vec2,f32){
        let mut min=Vec2::splat(f32::MAX);let mut max=-min;
        for r in t.points.iter().step_by(9){min=min.min(r.p.xz());max=max.max(r.p.xz());}
        for f in &t.forks{for v in f.lanes(){for j in 0..=18{let p=t.road(f.a+f.len()*j as f32/18.,v).p.xz();min=min.min(p);max=max.max(p);}}}
        let scale=(vec2(w,h)/(max-min)).min_element();
        let offset=center-(max+min)*(0.5*scale);
        let coord=|s:f32|t.road(s,t.fork_at(s).map_or(0.,|f|-f.high)).p.xz()*scale+offset;
        let n=(w*0.65).clamp(144.,430.)as usize;
        let line:Vec<Vec2>=(0..=n).map(|i|coord(i as f32/n as f32*t.len)).collect();
        self.path(&line,weight+4.,a(INK,0.64));
        self.path(&line,weight,col);
        for f in &t.forks{
            let path:Vec<_>=(0..=46).map(|i|t.road(f.a+f.len()*i as f32/46.,f.high).p.xz()*scale+offset).collect();
            self.path(&path,weight+2.,a(INK,0.63));
            self.path(&path,weight*0.86,ICE);
        }
        let start=coord(0.);
        self.dot(start,weight+2.,INK);self.dot(start,weight,FIRE);
        (offset,scale)
    }
    fn tiny_icon(&mut self,id:usize,x:f32,y:f32,k:f32,col:u32){
        let p=|u:f32,v:f32|vec2(x+u*k,y+v*k);
        let l=|c:&mut Self,a:f32,b:f32,d:f32,e:f32|c.line(p(a,b),p(d,e),2.15*k,col);
        let cir=|c:&mut Self,u:f32,v:f32,r:f32|c.arc(p(u,v),r*k,0.,std::f32::consts::TAU,2.1*k,col);
        match id{
            0=>{
                l(self,-12.,13.,-8.,-13.);
                for i in 0..4{for j in 0..3{
                    if (i+j)%2==0{
                        let a=-8.+5.*i as f32;let b=-12.+5.*j as f32;let a=a-j as f32;
                        self.quad([p(a,b),p(a+5.,b),p(a+4.,b+5.),p(a-1.,b+5.)],[col;4]);
                    }
                }}
            }
            1=>{
                self.path(&[p(-8.,-12.),p(-7.,-2.),p(-4.,2.),p(0.,4.),p(4.,2.),p(7.,-2.),p(8.,-12.),p(-8.,-12.)],2.25*k,col);
                for s in [-1.,1.]{self.path(&[p(8.*s,-9.),p(13.*s,-9.),p(11.*s,-2.),p(6.*s,0.)],2.*k,col);}
                l(self,0.,4.,0.,11.);l(self,-7.,11.,7.,11.);
            }
            2=>{cir(self,0.,2.,10.);l(self,-4.,-13.,4.,-13.);l(self,0.,-13.,0.,-8.);l(self,0.,2.,5.,-3.);l(self,8.,-6.,11.,-9.);}
            3=>{cir(self,-6.,-5.,5.);cir(self,6.,-4.,4.);self.arc(p(-6.,11.),8.*k,3.14,6.28,2.1*k,col);self.arc(p(6.,11.),7.*k,4.19,6.28,2.1*k,col);}
            4=>{
                for r in [12.,7.]{cir(self,0.,0.,r);}
                self.dot(p(0.,0.),2.2*k,col);
                l(self,1.,-1.,12.,-12.);l(self,7.,-7.,7.,-13.);l(self,7.,-7.,13.,-7.);
            }
            10=>{for y in [-11.,-1.]{self.path(&[p(-11.,y+8.),p(0.,y),p(11.,y+8.)],3.*k,col);}l(self,-12.,12.,12.,12.);}
            5=>{self.path(&[p(-12.,12.),p(-12.,-5.),p(0.,-12.),p(12.,-5.),p(12.,12.)],2.2*k,col);
                for j in 0..3{let b=j as f32*4.;l(self,-7.,b,7.,b);}}
            6=>{l(self,-12.,11.,12.,11.);for i in 0..3{let x=i as f32*8.-8.;l(self,x,7.,x,1.-i as f32*6.);}}
            7=>{cir(self,0.,0.,12.);self.quad([p(-3.7,-6.3),p(7.,0.),p(-3.7,6.3),p(-3.7,-6.3)],[col;4]);}
            8=>{for (i,z) in [3.,-5.,5.].into_iter().enumerate(){let b=-9.+9.*i as f32;l(self,-12.,b,z-3.,b);l(self,z+3.,b,12.,b);cir(self,z,b,3.);}}
            _=>{self.arc(p(0.,1.),10.5*k,-0.88,4.02,k*2.2,col);l(self,0.,-13.,0.,2.);}
        }
    }
}
