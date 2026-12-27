use super::*;
use crate::{camera,params::Params};
use glam::Vec3;
#[derive(Default,Clone,Copy)]
pub struct CameraInput{
    pub rewind:bool,pub back:bool,pub spin:f32,pub pitch:f32,pub dolly:f32,pub zoom:f32,
    pub tilt:f32,pub aperture:f32,pub focus:f32,
}
impl Photo{
    pub fn start()->Self{Self{az:2.453,height:1.29,dist:7.6,fov:32.,..Default::default()}}
    pub fn move_camera(&mut self,cam:CameraInput,dt:f32){
        self.az+=cam.spin*dt*1.43;
        self.height=(self.height+cam.pitch*dt*(self.dist*0.45+1.)).clamp(0.14,32.);
        self.dist=(self.dist-cam.dolly*dt*(self.dist*0.78+1.)).clamp(0.5,45.);
        self.fov=(self.fov-cam.zoom*dt*24.).clamp(10.,85.);
        self.roll=(self.roll+cam.tilt*dt*0.58).clamp(-0.88,0.88);
        self.aperture=(self.aperture+cam.aperture*dt).clamp(0.,1.);
        self.focus=(self.focus+cam.focus*dt*5.).clamp(-15.,36.);
    }
}

pub struct View{
    pub p:Params,pub cars:[Car;GRID],pub n:usize,pub ghost:Option<Car>,pub focus:usize,
}
impl Game{
    pub fn dash_time(&self)->f32{
        if let Some(a)=self.attempt(){return a.elapsed}
        if self.is_replay(){return self.playhead}
        if self.screen==Screen::Optics{return self.preview_age}
        if self.event.mission().is_some(){return self.field.time().max(0.)}
        self.field.lap_time(self.me)
    }
    pub fn show_mirror(&self)->bool{
        self.screen==Screen::Run&&self.finish_age<=0.&&self.profile.hud==0&&!self.lookback&&!self.shot&&
            (self.profile.mirror==1||self.profile.mirror==0&&self.profile.camera>=2&&self.event.mode!=Mode::Trial)
    }
    pub fn is_replay(&self)->bool{
        self.screen==Screen::Replay||self.screen==Screen::Photo&&self.prev.last().is_some_and(|p|p.0==Screen::Replay)
    }
    pub fn lab_phase(&self)->f32{((self.cursor_age.rem_euclid(3.95)-0.386)/3.05).clamp(0.,1.)}
    pub fn view(&self,aspect:f32)->View{
        let mut field=*self.driving_field();
        let local=self.attempt().is_some();
        let mut ghost=None;
        let mut focus=self.me;
        let replay=self.is_replay()&&!local;
        let still=local&&!self.playing||self.school.is_some_and(|d|!d.moving());
        let extra=if still{0.}else if let Some(a)=self.attempt(){a.subtick()}
            else if self.live()&&!self.duel.sync.waiting(){(self.step as f32).clamp(0.,DT)}else{0.};
        let seconds=if local{field.time()+3.5+extra}else if replay{self.playhead+self.replay.start+3.5}else{self.time+extra};
        let mut p=camera::weather(if self.in_race{self.event.weather}else{1},crate::world::DAY_ORIGIN+seconds);
        let t=&self.track;
        if self.screen==Screen::FlightGuide{
            let choice=if self.in_race{self.event.players[self.me]}else{self.preview().players[0]};
            let mut c=Car::new(choice.model,choice.paint);c.livery=choice.livery;c.mods=choice.mods;
            c.set_pose(t,0.,0.,0.);
            let phase=self.lab_phase();
            let lift=1.-(phase*2.-1.).powi(2);
            c.heave=lift*2.78;
            c.arc.airborne=1.;
            let glide=self.selected>=4;
            c.arc.trick=[2,-2,1,-3,0,0][self.selected.min(5)];
            c.arc.phase=((phase-0.091)/0.818).clamp(0.,1.);
            if glide{
                let sign=if self.selected==4{1.}else{-1.};
                let smooth=phase*phase*(3.-2.*phase);
                c.arc.phase=(lift*2.25).min(1.);
                c.pitch=sign*lift*0.35;
                c.roll=sign*(phase*6.2831855).sin()*0.23;
                c.heave=0.1+1.17*(1.+sign*(smooth*2.-1.));
            }else{c.arc.orient();}
            c.axle=self.clock*6.;
            let az=[1.79,1.79,2.85,2.23,0.704,2.46][self.selected.min(5)]+0.156*(self.clock*0.94).sin();
            let h=if glide{if self.selected==4{6.4}else{4.8}}else if self.selected==3{4.5}else{2.42};
            p=camera::weather(0,crate::world::DAY_ORIGIN+self.clock);
            let dist=if glide{16.45}else if self.selected<2{14.16}else{12.18}*(1.76/aspect).max(1.);
            camera::orbit(&mut p,t,&c,az,dist,h,29.,-dist*(if glide{0.187}else{0.151}));
            p.clock=[c.heave,-4.,0.,dist];p.exposure=-0.16;
            p.weather[3]=[0.,1.,2.][self.profile.quality];
            field.cars[0]=c;
            return View{cars:field.cars,n:1,ghost:None,focus:0,p}
        }
        if !self.in_race{
            field.count=1;focus=0;
            let choice=if self.preview_drive(){self.preview().players[0]}else{self.profile.setup.players[0]};let c=&mut field.cars[0];
            *c=Car::new(choice.model,choice.paint);c.livery=choice.livery;c.mods=choice.mods;
            let garage=matches!(self.screen,Screen::Garage|Screen::Tune|Screen::Design);
            let beat=(seconds*0.15).sin();
            c.set_pose(t,if garage{359.}else{305.},0.,0.);
            let safe=(16./9./aspect).max(1.);
            let mut az=2.467+beat*0.086;
            let mut d=9.9+0.32*(seconds*0.17).cos();
            let mut shift=-1.31*safe;
            if garage{
                c.rpm=self.bench.rpm;c.shift=self.bench.pop;c.roll=self.bench.twist;
                c.gas=if self.bench.pop>0.{1.}else{self.bench.gas};
                az=0.838+self.rotate+beat*0.06;
                let k=[1.,1.,1.018,0.967,1.055,1.055][choice.model];
                d=k*(10.9+1.51*az.sin().abs());
                shift=-d*0.134*safe;
                if self.hidden{shift=0.;d=8.96;}
                p=camera::weather(0,p.time);p.sun_az=64.;p.sun_el=21.;
            }
            p.exposure+=0.34;
            camera::orbit(&mut p,t,c,az,d*safe,1.49+0.155*(seconds*0.23).sin()+if garage{self.rise}else{0.},24.,shift);
            p.clock=[9.,t.id as f32,0.65,d*safe];
            if garage&&self.profile.studio<3{
                p.clock=[self.bench.pop,-1.-self.profile.studio as f32,0.45,d*safe];
                p.exposure=-0.19;
                p.roll=-t.road(c.s,c.lane).r.y*az.cos()-t.road(c.s,c.lane).f.y*az.sin();
            }
            if self.preview_drive()&&!garage{
                // Use the active scene until the loader finishes. A fast scroll
                // through events must never mismatch a camera path and a road.
                let weather=self.scenery().weather;
                let elapsed=self.preview_age;
                let segment=(elapsed/12.)as usize;
                let phase=(elapsed/12.).fract();
                let speed=17.6;
                let mut at=crate::track::per_course([157.,532.,59.,1950.,3140.,93.,384.,231.,677.,383.,865.,742.,537.,586.,2024.])[t.id];
                if t.reverse{at=t.len-at-268.;}
                if let Some(m)=self.scenery().mission(){at=m.start+23.;}
                let s=(at+elapsed*speed).rem_euclid(t.len);
                let road=t.road(s,t.fork_at(s).map_or(0.,|f|f.high));
                c.set_pose(t,s,t.preview_lane(s,road.line*0.28),speed);
                preview_air(t,c);
                c.axle=(elapsed*speed/0.35).rem_euclid(std::f32::consts::TAU);
                c.steer=road.curve*2.68;
                c.omega=road.curve*speed;
                c.gas=0.26;
                p=camera::weather(weather,crate::world::DAY_ORIGIN+seconds);
                let safe=if self.hidden{1.}else{safe};
                let (angle,dist,h,fov)=match segment%3{
                    0=>(3.5-0.73*phase,11.25,1.19+1.61*phase,36.),
                    1=>(-0.351+0.72*phase,10.55+phase,1.57-0.51*phase,35.),
                    _=>(3.19+0.26*phase,12.1,2.97+1.38*phase,41.),
                };
                camera::orbit(&mut p,t,c,angle,dist*safe*(if self.hidden{0.73}else{1.}),h,fov,0.);
                p.exposure+=0.15;
                p.clock=[elapsed,t.id as f32,0.11,dist*safe];
                p.weather[2]=speed;
                p.velocity=camera::velocity(t,c).extend(c.omega).to_array();
            }
            if self.screen==Screen::Optics{
                p=camera::weather(self.scenery().weather,crate::world::DAY_ORIGIN+seconds);
                let speed=26.;
                let dist=147.+self.preview_age*speed;
                let road=t.road(dist,t.fork_at(dist).map_or(0.,|f|f.high));
                c.set_pose(t,dist,t.preview_lane(dist,road.line*0.32),speed);
                preview_air(t,c);
                c.axle=(dist/0.35).rem_euclid(std::f32::consts::TAU);
                c.steer=road.curve*2.7;c.omega=road.curve*speed;
                c.gas=0.33;
                camera::Rig::default().apply(&mut p,t,c,self.profile.camera,false,self.profile.optics);
                p.clock=[self.preview_age,t.id as f32,0.,0.];
            }
        }else if self.screen==Screen::Match{
            field.count=1;focus=0;
            let choice=self.duel.lobby.setup.players[self.me];
            let c=&mut field.cars[0];*c=Car::new(choice.model,choice.paint);c.livery=choice.livery;c.mods=choice.mods;
            c.set_pose(t,-9.,0.,0.);
            camera::orbit(&mut p,t,c,2.52+(self.age*0.21).sin()*0.41,8.72,1.28,30.,-0.54);
            p.clock=[self.time+self.age,t.id as f32,0.26,8.74];p.exposure+=0.22;
        }else{
            for car in &mut field.cars[..field.count]{car.predict_pose(t,extra);}
            if !local&&self.event.mode==Mode::Duel{
                for (i,&(ds,dx,da,dh)) in self.duel.correction.iter().enumerate(){
                    let c=&mut field.cars[i];
                    c.s+=ds;
                    // Lateral reconciliation must never put a car on the
                    // other bridge while smoothing the last few centimetres.
                    let old=c.lane;
                    c.lane+=dx;
                    if let Some(f)=t.fork_at(c.s){
                        let margin=f.divider(c.s.rem_euclid(t.len))*1.23;
                        c.lane=old.signum()*(c.lane*old.signum()).max(margin);
                    }
                    c.yaw+=da;
                    if c.flying(){c.arc.height=(c.arc.height+dh).max(0.);}
                    else{c.heave+=dh.clamp(0.,0.32);}
                    self.present_hit(i,c);
                }
            }
            if replay{self.replay.show(self.playhead,&mut field);focus=self.focus;}
            if self.event.mode==Mode::Trial&&!replay{
                let clock=field.clock[0];
                if clock.start>=0.&&clock.finish<=0.{
                    ghost=self.target().and_then(|r|r.show(field.time()+extra-clock.lap_start));
                }
            }
            let c=&field.cars[focus];
            p.clock=[field.time(),t.id as f32,0.,0.];
            if self.screen==Screen::Photo{
                let a=&self.photo;
                camera::orbit(&mut p,t,c,a.az,a.dist,a.height,a.fov,0.);
                p.exposure+=a.exposure;p.roll+=a.roll;
                p.clock[2]=a.aperture;
                p.clock[3]=(a.dist.hypot(a.height-0.6)+a.focus).max(0.25);
            }else if self.screen==Screen::Results{
                camera::orbit(&mut p,t,c,2.45+(self.age*0.21).sin()*0.1,9.3,1.48,27.,-1.51);
                p.clock[2]=0.62;p.clock[3]=9.2;
            }else if let Some(e)=self.review&&replay{
                camera::battle(&mut p,t,c,&field.cars[e.rival],e.side,self.playhead-e.at);
            }else if replay{
                match self.replay_cam{
                    0=>self.direct(&mut p,c),
                    6=>camera::orbit(&mut p,t,c,0.54+(seconds*0.41).sin()*0.4,7.5,1.65,29.,0.),
                    n=>camera::follow(&mut p,t,c,n-1,false),
                }
            }else if !local&&self.finish_age>0.&&self.finish_age<3.39{
                let a=self.finish_age;
                camera::orbit(&mut p,t,c,0.32+a*0.42,7.65+0.3*a,1.15+a*0.33,29.,0.);
                p.clock[2]=0.42;p.clock[3]=7.9;p.weather[2]=c.speed();
            }else{
                let mut camera_car=*c;
                camera_car.omega=self.filtered_turn;
                camera_car.boost=self.zoom;
                let rig=if self.screen==Screen::Optics{camera::Rig::default()}else{self.rig};
                rig.apply(&mut p,t,&camera_car,self.profile.camera,self.lookback,self.profile.optics);
                if self.profile.shake{
                    let a=(self.hit*self.hit*1.56+c.curb*0.087+c.scrape*0.11+c.nitro()*0.044+c.arc.tap*0.36+(c.arc.land-1.79).max(0.)*c.arc.impact*3.02).min(1.45);
                    p.pitch+=(seconds*99.).sin()*a*0.72;p.roll+=(seconds*67.).sin()*a*0.013;
                    p.yaw+=(seconds*56.4).cos()*a*0.54;
                }
            }
            if self.show_mirror(){p.lens[1]=1.;}
            if self.screen!=Screen::Photo{p.lens[0]=[0.,0.63,1.1][self.profile.motion];}
        }
        p.weather[3]=[0.,1.,2.][self.profile.quality];
        camera::location(&mut p);
        p.road=[t.len,t.half,if t.reverse{-1.}else{1.},p.weather[0]];
        if self.in_race{
            let c=&field.cars[focus];
            let vel=camera::velocity(t,c);
            p.velocity=if still{[0.;4]}else{vel.extend(if replay{c.omega}else{self.filtered_turn}).to_array()};
        }
        let c=&field.cars[focus];
        if t.id==crate::track::TYPHOON&&self.in_race&&self.profile.shake&&p.weather[0]>0.76{
            p.lightning=crate::world::storm::Strike::latest(field.time()+extra).light();
        }
        if t.covered(c.s,c.lane){p.weather[0]=0.;}
        else if t.id==crate::track::CASCADE&&self.in_race{
            p.spray=crate::world::mist(camera::eye(&p));
        }
        View{p,cars:field.cars,n:field.count,ghost,focus}
    }
    fn direct(&self,p:&mut Params,c:&Car){
        let t=&self.track;
        let shot=(c.s+30.)/134.;
        let phase=shot.fract();let n=(shot.floor()as i32).rem_euclid(5);
        let (pos,f,u,r)=camera::basis(t,c);
        let center=pos+u*0.57;
        match n{
            0|2|4=>{
                let station=shot.floor()*134.-30.+if n==4{136.}else{106.};
                let mut side=if n==2{-1.}else{1.};
                let on_leg=t.fork_at(station).is_some();
                if on_leg{side=c.lane.signum();}
                let at=t.frame_at(station,side);
                let eye=at.pos((t.wall-0.35)*side,[1.15,0.,2.25,0.,if t.covered(station,side){4.17}else{5.8}][n as usize]);
                let dist=center.distance(eye);
                camera::aim_up(p,eye,center+f*(0.37+0.015*dist),if t.magnetic(){at.u}else{Vec3::Y},(16.+84./dist.max(2.4)).clamp(14.,48.),0.);
                p.clock[2]=0.35;p.clock[3]=dist;
            }
            1=>camera::orbit(p,t,c,0.71+phase*1.4,9.2,2.05,25.,0.),
            _=>camera::aim_up(p,center-f*9.+u*3.6-r*2.6,center+f*1.58,u,40.,0.),
        }
        p.weather[2]=c.speed()*0.44;
    }
}
fn preview_air(t:&Track,c:&mut Car){
    if let Some(jump)=t.jump(c.s){
        let phase=t.delta(c.s,jump.at)/jump.span;
        let mut air=crate::car::flight::Rush::default();
        air.airborne=phase*jump.duration()+0.001;
        air.height=jump.climb+4.*jump.altitude()*phase*(1.-phase);
        air.vz=4.*jump.altitude()*(1.-2.*phase)*c.speed()/jump.span;
        let a=phase*std::f32::consts::TAU;
        if jump.across{air.angles[0]=a-a.sin();}
        c.arc=air;c.pitch=0.18-0.36*phase;
    }
}
