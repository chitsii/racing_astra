//! Live in-car telemetry on one render target, independent of the HUD.
use super::*;
use crate::car::Car;

impl Canvas{
    pub fn instruments(&mut self,t:&Track,car:&Car,time:f32){
        self.instrument_layer(|panel|{
            let shift=(car.rpm/car.spec().redline).clamp(0.,1.);
            const ACCENT:[u32;crate::car::CAR_COUNT]=[0x45eae8,0xff6941,0xffc437,0x3bbfff,0xa3fa47,0xffb569];
            let accent=ACCENT[car.model];
            let edge=if shift>0.94{0xff2314}else{accent};
            panel.fade(0.,0.,1088.,400.,0x1d2b39,0x080c16);
            panel.shade(0.,0.,1088.,84.,0x111921,0x070d15);
            let bars=43;
            for i in 0..bars{
                let x=24.+i as f32*24.25;
                let portion=(i as f32+1.)/bars as f32;
                let h=29.+portion*27.;
                let color=if portion>0.91{0xff2018}else if portion>0.82{0xffad1c}else{accent};
                panel.skew(x,72.-h,20.,h,h*0.124,if portion<shift{color}else{a(color,0.133)});
            }
            let last=(car.spec().redline/1000.) as i32;
            for i in 0..=last{
                let x=31.+i as f32*1028000./car.spec().redline;
                panel.rect(x,82.,4.,9.,LIGHT);
                panel.text(Bold,&format!("{i}"),x,113.,33.,SILVER,0.5,0.);
            }
            let gear=if car.gear<=0{"R".into()}else{car.gear.to_string()};
            panel.shade(30.,151.,196.,211.,edge,a(edge,0.25));
            panel.rect(35.,155.,187.,203.,0x08111e);
            panel.text(Bold,&gear,124.,256.,202.,edge,0.5,0.);
            panel.text(Bold,&format!("{:03}",(car.speed()*3.6).round()as i32),495.,220.,203.,LIGHT,0.5,0.);
            panel.text(Bold,"KM/H",495.,344.,39.,SILVER,0.5,3.);
            panel.rect(736.,148.,3.,200.,0x516074);
            panel.text(Bold,&format!("{:04}",car.rpm as i32),914.,181.,67.,LIGHT,0.5,0.);
            panel.text(Bold,"RPM",914.,245.,33.,SILVER,0.5,2.);
            for i in 0..17{
                let x=776.+i as f32*16.7;
                panel.skew(x,282.,13.,38.,4.,if car.energy*17.>i as f32{MINT}else{0x304456});
            }
            panel.text(Bold,if car.boost>0.1{"DEPLOY"}else{"ENERGY"},914.,353.,31.,MINT,0.5,3.);
            panel.radar_panel(t,car,time,accent);
        });
    }
    fn radar_panel(&mut self,t:&Track,c:&Car,time:f32,accent:u32){
        let x=1088.;
        self.fade(x,0.,448.,400.,0x132437,0x070e19);
        for i in 0..9{self.rect(x,46.+i as f32*37.,448.,1.,0x22313f);}
        for i in 0..12{self.rect(x+i as f32*39.,0.,1.,400.,0x22313f);}
        self.rect(x,0.,448.,65.,0x0c1824);
        self.text(Bold,&COURSES[t.id].to_uppercase(),x+224.,33.,42.,accent,0.5,2.);
        let (off,k)=self.route(t,vec2(x+224.,190.),377.,192.,11.,LIGHT);
        let center=t.road(c.s,c.lane).p.xz()*k+off;
        self.dot(center,24.,0x041221);self.dot(center,19.,accent);self.dot(center,8.,LIGHT);
        self.rect(x,313.,448.,87.,0x030b17);
        self.text(Bold,&stamp(time.max(0.)),x+224.,355.,62.,LIGHT,0.5,1.);
    }
}
