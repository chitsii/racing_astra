use crate::{gpu::{Gpu,Result,Scenery},track::Track,world::World,race::{Field,Setup},camera};
use std::time::Instant;
#[cfg(test)] mod film;
pub fn run(args:&[String])->Result<()>{
    std::fs::create_dir_all("shots")?;
    let (mut g,_)=Gpu::new(&wgpu::Instance::default(),None)?;
    let mut current=None;
    for item in args {
        let (name,rest)=item.split_once(':').unwrap_or((item,""));
        let mut setup=Setup::default();
        let (mut w,mut h,mut ss)=(1440,810,1);
        let (mut car,mut paint,mut livery)=(0,0,0);
        let (mut s,mut lane,mut yaw,mut speed)=(0.,0.,0.,0.);
        let mut grid=1;
        let (mut view,mut az,mut dist,mut y,mut fov,mut dx)=(0,2.47,6.51,1.37,31.,0.);
        let (mut tm,mut q,mut perf,mut exp)=(164.,1.,0,0.);
        let mut orbit=false;
        let mut height=0.;let mut spin=[0.;3];let mut pitch=0.;let mut nitro=0.;
        for (a,b) in rest.split(',').filter_map(|k|k.split_once('=')){
            match a{
                "track"=>setup.track=b.parse()?,"rev"=>setup.reverse=b=="1","weather"=>setup.weather=b.parse()?,
                "car"=>car=b.parse()?,"paint"=>paint=b.parse()?,"style"=>livery=b.parse()?,"ss"=>ss=b.parse()?,
                "s"=>s=b.parse()?,"lane"=>lane=b.parse()?,"air"=>height=b.parse()?,"roll"=>spin[0]=b.parse()?,"flip"=>spin[1]=b.parse()?,"spin"=>spin[2]=b.parse()?,"tilt"=>pitch=b.parse()?,"nitro"=>nitro=b.parse()?,"yaw"=>yaw=b.parse()?,"grid"=>grid=b.parse()?,
                "v"=>speed=b.parse()?,"time"=>tm=b.parse()?,"q"=>q=b.parse()?,"perf"=>perf=b.parse()?,"exp"=>exp=b.parse()?,
                "view"=>view=b.parse()?,"az"=>{az=b.parse()?;orbit=true},"d"=>dist=b.parse()?,"h"=>y=b.parse()?,
                "fov"=>fov=b.parse()?,"dx"=>dx=b.parse()?,"size"=>{let (x,y)=b.split_once('x').ok_or("size")?;w=x.parse()?;h=y.parse()?;}
                _=>return Err(format!("bad option {a}").into()),
            }
        }
        let t=Track::new(setup.track,setup.reverse);
        if current!=Some((t.id,t.reverse)){
            let start=Instant::now();let world=World::generate(&t)?;
            println!("{} CPU world {:0.3}s",crate::track::COURSES[t.id],start.elapsed().as_secs_f32());
            if let Some(scene)=g.scene.as_mut(){scene.replace(&g.device,world)}else{g.scene=Some(Scenery::new(&g,world)?)}
            current=Some((t.id,t.reverse));
        }
        let mut field=Field::grid(&t,setup);
        let mut p=camera::weather(setup.weather,tm);p.clock=[1.,t.id as f32,0.,0.];p.weather[3]=q;p.exposure+=exp;
        camera::location(&mut p);
        p.road=[t.len,t.half,if t.reverse{-1.}else{1.},p.weather[0]];
        for c in &mut field.cars{c.set_pose(&t,c.s+s,c.lane,speed);}
        let player=&mut field.cars[0];
        player.model=car;player.paint=paint;player.livery=livery;
        if grid==1{player.set_pose(&t,s,lane,speed)}
        player.yaw+=yaw;
        if height>0.{player.arc.airborne=1.;player.arc.height=height+t.elevation(s);player.arc.angles=spin;
            if let Some(j)=t.jump(s){player.arc.start=s-t.delta(s,j.at);player.arc.distance=s-player.arc.start;}
        }
        player.pitch=pitch;player.boost=nitro;
        if orbit{camera::orbit(&mut p,&t,player,az,dist,y,fov,dx)}else{camera::follow(&mut p,&t,player,view,false)}
        let frame=g.frame(w,h,ss);
        if g.hud.is_none(){g.hud=Some(Canvas::new(&g.device,g.out())?);}
        let hud=g.hud.as_mut().unwrap();
        hud.begin(w,h);
        if view==2&&!orbit{hud.instruments(&t,player,s/speed.max(1.));}
        hud.upload(&g.queue);
        for i in 0..5{g.simulate(&p,w,h,0.016,i==0)}
        let scene=g.scene.as_mut().unwrap();
        scene.prepare(&g.queue,&p,w as f32/h as f32,&t,&field.cars[..grid],0,None);
        println!("{name} {} triangles",scene.triangles);
        g.save(&frame,&format!("shots/{name}.png"))?;
        if perf>0{
            let start=Instant::now();
            for i in 0..perf{
                p.time=tm+(i as f32*0.016);g.simulate(&p,w,h,0.016,false);
                g.scene.as_mut().unwrap().prepare(&g.queue,&p,w as f32/h as f32,&t,&field.cars[..grid],0,None);
                g.save_nothing(&frame);
            }
            g.wait()?;
            println!("{name} GPU + submission {:0.2} ms",start.elapsed().as_secs_f32()*1000./perf as f32)
        }
    }
    Ok(())
}

use crate::{game::{Game,Screen},ui::Canvas,profile::Profile,race::Mode};
impl Gpu{
    pub fn install(&mut self,world:World)->Result<()>{
        if self.fx.is_none(){self.fx=Some(crate::gpu::Effects::new(self)?);}
        if let Some(scene)=self.scene.as_mut(){scene.replace(&self.device,world)}else{self.scene=Some(Scenery::new(self,world)?);}
        if self.hud.is_none(){self.hud=Some(Canvas::new(&self.device,self.out())?);}
        Ok(())
    }
    pub fn game_frame(&mut self,game:&mut Game,frame:&crate::gpu::Frame,dt:f32,ui:bool){
        let (w,h)=(frame.w,frame.h);
        let aspect=w as f32/h as f32;
        let mut view=game.view(aspect);
        frame.stage(game,&mut view,dt);
        if let Some(fx)=&mut self.fx{fx.prepare(&self.queue,game,&view);}
        self.simulate(&view.p,w,h,dt,game.snap);
        self.scene.as_mut().unwrap().prepare(&self.queue,&view.p,aspect,&game.track,&view.cars[..view.n],view.focus,view.ghost.as_ref());
        game.snap=false;
        if let Some(hud)=&mut self.hud{
            if ui{hud.draw(game,w,h);}else{hud.begin(w,h);}
            if view.p.lens[3]==2.{hud.instruments(&game.track,&view.cars[view.focus],game.dash_time());}
            hud.upload(&self.queue);
        }
    }
}
pub fn show(args:&[String])->Result<()>{
    std::fs::create_dir_all("shots")?;
    let (args,backends)=match args.first().map(String::as_str){
        Some("--dx12")=>(&args[1..],wgpu::Backends::DX12),
        Some("--vulkan")=>(&args[1..],wgpu::Backends::VULKAN),
        _=>(args,wgpu::Backends::VULKAN|wgpu::Backends::DX12),
    };
    let (mut gpu,_)=Gpu::new(&Gpu::instance(backends)?,None)?;
    let mut current=None;
    gpu.fx=Some(crate::gpu::Effects::new(&gpu)?);
    for item in args{
        let (name,rest)=item.split_once(':').unwrap_or((item,""));
        let mut g=Game::new(Profile::default(),false);
        let (mut w,mut h,mut ss)=(1440,810,2);
        let mut screen=name;
        let mut rival=None;let mut reserve=None;
        let mut gap=9.;let mut defend=97;let mut incident="";let mut duration=22;let mut hold=10000;let mut steer=0.87;let mut history=0usize;
        let mut samples=1u32;let mut moving=false;let mut scale=None;let mut ui=true;
        let mut elapsed=4.0f32;let mut pace=0.978;
        let mut s=0.;let mut lane=0.;let mut speed=0.;let mut view=0;let mut direct=false;
        for (a,b) in rest.split(',').filter_map(|k|k.split_once('=')){
            let setup=&mut g.profile.setup;
            match a{
                "pace"=>pace=b.parse()?,"level"=>setup.difficulty=b.parse()?,
                "history"=>history=b.parse()?,"rule"=>setup.rule=crate::race::Rule::Circuit.next(b.parse()?),
                "song"=>g.profile.radio=b.parse()?,
                "light"=>g.profile.studio=b.parse()?,"rise"=>g.rise=b.parse()?,"hide"=>g.hidden=b=="1",
                "revup"=>{for _ in 0..83{g.rev(1./60.,1.);}if b=="pop"{for _ in 0..3{g.rev(1./60.,0.);}}},
                "task"=>{let id=b.parse::<usize>()?;if id>=crate::challenge::COUNT{return Err("challenge index".into())}
                    g.mode=Mode::Mission(id as u8);g.profile.selected_mission=id;g.selected=id%5;}
                "wide"=>{g.profile.optics.fov.fill(b.parse()?);},
                "eyeh"=>g.profile.optics.seat=b.parse()?,"reach"=>g.profile.optics.reach=b.parse()?,
                "pan"=>{let v=b.parse()?;for _ in 0..15{g.rig.update(&g.field.cars[0],g.profile.optics,v,0.025);}}
                "aa"=>g.profile.antialias=b.parse()?,"target"=>g.profile.target=b.parse()?,"page"=>g.record_page=b.parse()?,"series"=>g.profile.series=b.parse()?,
                "rival"=>rival=Some(b.parse::<usize>()?),"reserve"=>reserve=Some(b.parse::<u8>()?),
                "gap"=>gap=b.parse()?,"defend"=>defend=b.parse()?,"fx"=>incident=b,"ticks"=>duration=b.parse()?,"hold"=>hold=b.parse()?,"turn"=>steer=b.parse()?,
                "samples"=>samples=b.parse()?,"moving"=>moving=b=="1","ui"=>ui=b=="1",
                "scale"=>scale=Some(b.parse()?), "motion"=>g.profile.motion=b.parse()?,
                "screen"=>screen=b,"track"=>setup.track=b.parse()?,"weather"=>setup.weather=b.parse()?,
                "car"=>setup.players[0].model=b.parse()?,"paint"=>setup.players[0].paint=b.parse()?,
                "preset"=>setup.players[0].mods.tune=crate::car::tune::PRESETS[b.parse::<usize>()?].1,
                "finish"=>setup.players[0].mods.finish=b.parse()?,"rim"=>setup.players[0].mods.rim=b.parse()?,
                "wheel"=>{let m=&mut setup.players[0].mods;m.wheels(b.parse()?,m.rim_color(),m.caliper());},
                "cal"=>{let m=&mut setup.players[0].mods;m.wheels(m.wheel(),m.rim_color(),b.parse()?);},
                "num"=>setup.players[0].mods.number=b.parse()?,
                "style"=>setup.players[0].livery=b.parse()?,"ss"=>ss=b.parse()?,
                "time"=>elapsed=b.parse()?,"sel"=>g.selected=b.parse()?,"angle"=>g.rotate=b.parse()?,
                "view"=>view=b.parse()?,"v"=>speed=b.parse()?,"lane"=>lane=b.parse()?,"s"=>{s=b.parse()?;direct=true;}
                "pad"=>g.pad=b=="1","q"=>g.profile.quality=b.parse()?,"hud"=>g.profile.hud=b.parse()?,
                "rev"=>setup.reverse=b=="1","laps"=>setup.laps=b.parse()?,
                "mode"=>g.mode=match b{"trial"=>Mode::Trial,"cup"=>Mode::Cup,"duel"=>Mode::Duel,_=>Mode::Race},
                "size"=>{let (x,y)=b.split_once('x').ok_or("size")?;w=x.parse()?;h=y.parse()?;}
                _=>return Err(format!("bad option {a}").into())
            }
        }
        g.profile.camera=view;
        g.screen=match screen{
            "school"=>{
                g.practice(g.selected as u8);g.ready();
                let other=&mut g.field.cars[1];
                if let Some(n)=rival{other.model=n.min(crate::car::CAR_COUNT-1);}
                if let Some(q)=reserve{other.energy=q.min(100)as f32/100.;}
                Screen::Run
            },
            "missions"=>Screen::Missions,"home"=>Screen::Home,"event"=>Screen::Event,"garage"=>Screen::Garage,"design"=>Screen::Design,"tune"=>{g.test_setup(true);Screen::Tune},"options"=>Screen::Options,
            "duel"=>Screen::Duel,"room"=>{g.duel.code="DEMO2345ASTRA7".into();Screen::Code},
            "keypad"=>{g.duel.code="DEMO2345".into();Screen::Keypad},
            "mask"=>{g.duel.code="W".repeat(24);g.duel.masked=true;Screen::Wait},
            "keys"=>Screen::Bindings,"buttons"=>{g.bindings.page=1;Screen::Bindings},
            "capture"=>{g.bindings.waiting=Some(g.selected);Screen::Bindings},
            "sensitivity"=>{g.bindings.page=2;g.bindings.live=[-0.64,0.74,0.05];Screen::Bindings},
            "optics"=>Screen::Optics,"drive"=>Screen::Driving,"airguide"=>Screen::FlightGuide,"controls"=>Screen::Controls,"stats"=>Screen::Stats,"audio"=>{
                g.screen=Screen::Audio;
                let mut mixer=crate::audio::Mixer::new(48000,false)?;
                mixer.update(&g);
                g.listening=mixer.playhead();
                if let Some(meter)=g.listening.as_mut(){meter.seconds=elapsed.min(meter.end);}
                Screen::Audio
            },
            "library"|"archive"=>{
                g.library=crate::profile::Library::open("shots/test-library".into());
                if screen=="archive"{
                    g.screen=Screen::Library;g.act(crate::game::Nav::Accept);
                    if g.screen!=Screen::Loading{return Err("replay not found".into())}
                    g.ready();g.playhead=elapsed;g.replay_cam=view;Screen::Replay
                }else{Screen::Library}
            }
            _=>{
                g.go_grid(g.preview(),0);g.ready();
                let mut ticks=(elapsed*120.)as usize;
                if matches!(screen,"results"|"review"|"retry") {ticks=96000;}
                if direct{
                    g.field.tick=ticks as i32;
                    for car in &mut g.field.cars{car.set_pose(&g.track,car.s+s,car.lane,speed);}
                    g.field.cars[0].set_pose(&g.track,s,lane,speed);
                }else{
                    for i in 0..ticks{
                        let now=g.field.time();
                        let target=if g.event.rule==crate::race::Rule::Rush{g.track.next_cell(g.field.special.charges[0].next,g.event.laps)}else{None};
                        let mut v=g.field.cars[0].pilot(&g.track,&[],0,(pace,g.event.rain(),now),target);
                        if let Some(lines)=&g.field.special.lines{v=lines.drive(&g.track,&g.event,0,&g.field.cars[0],v);}
                        if pace==0.{v=Default::default();}
                        if screen=="launch"&&g.field.tick< -8{v.gas=0.;}
                        g.tick(crate::car::DT,v,Default::default(),Instant::now());
                        if ticks-i<=history&&i%2==0{
                            let view=g.view(w as f32/h as f32);
                            gpu.fx.as_mut().unwrap().prepare(&gpu.queue,&g,&view);
                        }
                        if g.screen==Screen::Results{break}
                    }
                }
                match screen{
                    "rewind"=>{for _ in 0..61{g.tick(1./60.,Default::default(),crate::game::CameraInput{rewind:true,..Default::default()},Instant::now());}Screen::Run}
                    "pause"=>Screen::Pause,"loading"=>Screen::Loading,
                    "photo"=>{g.push(Screen::Photo);Screen::Photo}
                    "post"|"next"|"nextguest"=>{
                        g.duel.completed=true;
                        g.duel.score=[2,1];
                        g.field.clock[0].finish=88.34138;
                        g.field.clock[0].best=85.161;
                        g.field.clock[1].finish=88.38384;
                        g.field.sort();
                        let mut s=g.event;
                        s.track=3;s.weather=1;s.reverse=true;s.laps=3;
                        s.players[1].model=4;s.players[1].paint=3;
                        g.duel.lobby=crate::link::Lobby::new(s);
                        if screen=="nextguest"{g.me=1;}
                        g.duel.lobby.ready[1-g.me]=true;
                        if screen=="post"{Screen::Results}else{Screen::Match}
                    }
                    "results"=>Screen::Results,
                    "review"|"retry"=>{
                        let event=g.exchange().ok_or("no recorded exchange")?;
                        g.act(crate::game::Nav::Moment(true));
                        g.playhead=event.at+(elapsed-1.);
                        if screen=="retry"{
                            if !g.begin_retry(){return Err(format!("no driving sample on track {}",g.track.id).into());}
                            g.tick(crate::car::DT,Default::default(),Default::default(),Instant::now());
                            for i in 0..(elapsed*120.)as usize{
                                let v=crate::car::Input{gas:1.,slide:i==defend,..Default::default()};
                                g.tick(crate::car::DT,v,Default::default(),Instant::now());
                            }
                        }
                        Screen::Replay
                    },
                    "replay"=>{g.playhead=elapsed*0.66;Screen::Replay},_=>Screen::Run
                }
            }
        };
        g.clock=elapsed;g.age=1.;g.cursor_age=if g.screen==Screen::FlightGuide{elapsed}else{1.};if !g.in_race{g.time=elapsed;}
        let key=g.displayed_track();
        if !g.in_race{
            g.track=Track::new(key.0,key.1);g.preview_age=elapsed;
        }
        if current!=Some(key){gpu.install(World::generate(&g.track)?)?;current=Some(key);}
        if !incident.is_empty(){
            let t=&g.track;let c=&mut g.field.cars[0];
            let v=if incident=="drift"{speed.max(20.)}else{speed.max(40.)};
            if matches!(incident,"line"|"vault"|"switch"){
                let Some(lines)=&mut g.field.special.lines else{return Err("Breakline rule required".into())};
                let n=hold.min(t.gates().len()-1)as u8;
                let at=t.gates()[n as usize]as f32;
                c.set_pose(t,at-s,lane,v);
                c.energy=0.423;
                g.field.cars[1].set_pose(t,at-s-22.,-lane,v);
                g.field.count=2;g.field.order=std::array::from_fn(|i|i);
                g.field.tick=602;
                lines.armed=n+u8::from(incident!="switch");
                for r in &mut lines.racers[..2]{r.next=n;}
                if steer>0.&&incident!="switch"{lines.right=1<<n;}
                g.field.sort();
            }else if incident=="wall"||incident=="left"{
                let k=if incident=="left"{-1.}else{1.};
                c.set_pose(t,s,k*(t.wall-2.1),v);
                c.yaw+=0.48*k;c.vel=crate::track::heading(c.yaw)*v;
            }else if matches!(incident,"stomp"|"upper"|"guard"|"brake"|"hit"|"dodge"){
                let front=matches!(incident,"upper"|"guard"|"brake"|"hit");
                c.set_pose(t,s+if front{gap}else{0.},lane,v);
                g.field.cars[1].set_pose(t,s+if front{0.}else{gap},lane,v);
                g.field.cars[1].paint=2;
                g.field.cars[1].energy=0.68;g.field.cars[0].energy=0.89;
                g.field.count=2;g.field.order=std::array::from_fn(|i|i);g.field.sort();g.last_rank=g.field.rank(0);
                g.field.tick=604;
            }else if incident=="wake"{
                c.set_pose(t,s,0.,v);
                g.field.cars[1].set_pose(t,s+13.65,0.,v);
                g.field.count=2;
                g.field.order=std::array::from_fn(|k|k);g.field.sort();
            }else if incident=="duel"{
                c.set_pose(t,s,0.,v);
                g.field.cars[1].set_pose(t,s+4.8,1.51,v-22.);
                g.field.count=2;
                g.field.order=std::array::from_fn(|k|k);g.field.sort();
            }
            let ratio=w as f32/h as f32;
            for tick in 0..duration{
                if matches!(incident,"line"|"vault"|"switch"){
                    let setup=Setup{mode:Mode::Duel,..g.event};
                    let mut keys=[crate::car::Input{gas:1.,..Default::default()};2];
                    keys[0].slide=incident=="vault"&&tick==defend;
                    g.field.advance(&g.track,&setup,keys);
                    g.follow_action(crate::car::DT,0.);
                    gpu.fx.as_mut().unwrap().prepare(&gpu.queue,&g,&g.view(ratio));
                    continue
                }
                if matches!(incident,"stomp"|"upper"|"guard"|"brake"|"hit"|"dodge"){
                    let front=matches!(incident,"upper"|"guard"|"brake"|"hit");
                    let exec=Setup{mode:crate::race::Mode::Duel,..g.event};
                    let leap=crate::car::Input{gas:1.,slide:tick<11,boost:incident=="dodge",..Default::default()};
                    let avoid=crate::car::Input{gas:1.,slide:incident=="upper"&&tick==defend,
                        stop:if incident=="brake"&&(40..69).contains(&tick){1.}else{0.},
                        turn:if incident=="guard"&&(39..83).contains(&tick){1.}else{0.},..Default::default()};
                    let keys=if front{[avoid,leap]}else{[leap,avoid]};
                    g.field.advance(&g.track,&exec,keys);
                    g.follow_action(crate::car::DT,0.);
                    gpu.fx.as_mut().unwrap().prepare(&gpu.queue,&g,&g.view(ratio));
                    continue
                }
                if incident=="wake"{
                    let exec=Setup{mode:crate::race::Mode::Duel,..g.event};
                    let cmd=crate::car::Input{gas:1.,turn:if (142..181).contains(&tick){-0.82}else{0.},analog:true,..Default::default()};
                    let lead=crate::car::Input{turn:0.011,gas:1.,analog:true,..Default::default()};
                    g.field.advance(&g.track,&exec,[cmd,lead]);
                    gpu.fx.as_mut().unwrap().prepare(&gpu.queue,&g,&g.view(ratio));
                    continue
                }
                let ctrl=crate::car::Input{gas:1.,slide:matches!(incident,"drift"|"jump"|"launch"|"drop")&&tick<9,
                    stop:if incident=="drop"&&tick>=42{1.}else{0.},
                    turn:match incident{"wall"=>1.,"left"=>-1.,"drift" if (61..72).contains(&tick)||(101..hold).contains(&tick)=>steer,_=>0.},
                    boost:matches!(incident,"boost"|"launch"),..Default::default()};
                g.tick(crate::car::DT,ctrl,Default::default(),Instant::now());
                gpu.fx.as_mut().unwrap().prepare(&gpu.queue,&g,&g.view(ratio));
            }
        }
        if !incident.is_empty(){let c=g.car();println!("{name} s={:.1} y={:.1} gap={:.2} hop={} spin={} clash={:?} danger={:.2}",c.s,c.road_height(&g.track),g.field.cars[1].s-c.s,c.act.hop,c.act.spin,c.act.clash,g.rig.danger);}
        if incident=="drift"{let p=g.car();println!("drift {name} lane {:0.2} charge {:0.2} slip {:0.2} release {:0.2} tier {} hits {}",p.lane,p.drift.charge,p.slip_angle(),p.drift.release,p.drift.awarded,p.hits);}
        if incident=="wake"{let p=g.car();println!("wake {name} {:0.2}m side {:0.2} draft {:0.2} earned {:0.2} boost {:0.2}",g.field.cars[1].s-p.s,p.lane,p.draft,p.arc.draft_clock,p.arc.slingshot);}
        let frame=gpu.scaled(w,h,scale.unwrap_or(ss as f32));
        for j in 0..samples.max(1){
            if moving&&j>0{
                let v=autopilot(&g);
                g.tick(1./60.,v,Default::default(),Instant::now());
            }
            gpu.game_frame(&mut g,&frame,1./60.,ui);
            if j+1<samples{gpu.save_nothing(&frame);}
        }
        println!("{name}   {}   {} m   {} kph",g.field.time(),g.car().s,g.car().speed()*3.6);
        gpu.save(&frame,&format!("shots/{name}.png"))?;
    }
    Ok(())
}

/// Render actual game sound cues and engine voices at 48 kHz with no audio device.
pub fn mix()->Result<()>{
    use crate::{audio::Mixer,car::Input,game::Nav};
    let mut audio=Mixer::new(48000,false)?;
    let mut samples=Vec::new();
    let mut g=Game::new(Profile::default(),false);
    for i in 0..(60*26) {
        match i{
            33=>g.act(Nav::Down),56=>g.act(Nav::Up),76=>g.act(Nav::Accept),
            121=>g.act(Nav::Accept),154=>g.ready(),_=>()
        }
        let driver=Input{gas:if i<1153{1.}else if i<1276{0.}else{1.},stop:if (1153..1276).contains(&i){1.}else{0.},
            turn:if (810..925).contains(&i){1.}else if (1070..1155).contains(&i){-1.}else{0.},
            slide:(1085..1164).contains(&i),boost:(700..798).contains(&i),..Default::default()};
        g.tick(1./60.,driver,Default::default(),Instant::now());
        audio.fill(&g,800,&mut samples);
        g.cues.clear();
        if i%60==0{println!("{} s, {:0.0} km/h, {} contacts",i/60,g.car().speed()*3.6,g.car().hits);}
    }
    std::fs::create_dir_all("shots")?;
    std::fs::write("shots/mix.pcm",bytemuck::cast_slice(&samples))?;
    samples.clear();
    g.profile.music=0;g.profile.ambience=0;g.profile.rivals=0;
    for model in 0..crate::car::CAR_COUNT{
        let mut setup=g.preview();
        setup.players[0].model=model;
        g.go_grid(setup,0);g.ready();
        g.field.count=1;
        g.field.tick=0;
        for i in 0..540{
            let input=Input{gas:if (44..470).contains(&i){1.}else{0.},stop:if i>485{1.}else{0.},..Default::default()};
            g.tick(1./60.,input,Default::default(),Instant::now());
            audio.fill(&g,800,&mut samples);
            g.cues.clear();
        }
    }
    std::fs::write("shots/motors.pcm",bytemuck::cast_slice(&samples))?;
    g.profile.ambience=7;g.profile.rivals=6;
    for track in 6..crate::track::TRACK_COUNT{
        let mut setup=g.preview();
        setup.track=track;
        setup.players[0].model=match track{6=>0,7=>3,_=>4};
        g.go_grid(setup,0);g.ready();
        samples.clear();
        let mut history=(0,0,0);
        for i in 0..60*32{
            let guide=autopilot(&g);
            g.tick(1./60.,guide,Default::default(),Instant::now());
            audio.fill(&g,800,&mut samples);g.cues.clear();
            let c=g.car();let q=c.arc;
            let state=(q.pads,q.jumps,q.rings);
            if q.tap>0.345||c.impact>0.16||c.scrape>0.34{println!("details {:0.2} tap {:0.2} hits {} grind {:0.1} impact {:0.1}",i as f32/60.,q.tap,c.hits,c.scrape,c.impact);}
            if i%60==0||history!=state{
                println!("track {track} {:0.2}s {:0.1} km/h {:0.2} m pads/land/rings {state:?} boost {:0.2} water {:0.2} alt {:0.1}",
                    i as f32/60.,c.speed()*3.6,c.s,c.nitro(),g.track.water(c.s),q.height);
                history=state;
            }
        }
        std::fs::write(format!("shots/audio{track}.pcm"),bytemuck::cast_slice(&samples))?;
    }
    Ok(())
}

// Integration runs exercise a contested first pass using ordinary axes,
// never moving a car, editing its fuel, or changing the race physics.
fn opening(g:&Game)->Option<crate::car::Input>{
    let f=&g.field;
    if g.event.mode!=Mode::Duel||f.count!=2||f.tick>=686{return None}
    let rear=g.event.track%2==0;
    let attacker=if g.event.track==8{0}else{usize::from(rear)};
    let defend=matches!(g.event.track,8|9|10|12|14);
    let chase=g.me==attacker;
    let mut a=crate::car::Input{analog:true,..Default::default()};
    if f.tick<if chase{27}else{0}{return Some(a)}
    let car=f.cars[g.me];
    let lane=car.lane;let t=&g.track;
    let dir=t.road(car.s,lane).dir();let v=car.vel.dot(dir);
    let side=car.vel.dot(dir.perp());
    let gap=f.cars[1-attacker].s-f.cars[attacker].s;
    let where_to=if f.tick<188&&gap<5.17{(g.me as f32-0.5)*if g.opposite_grid(){-4.32}else{4.32}}else{0.};
    let steer=(t.turn(car.s+v*0.09,lane)*v*v*if car.act.hop{0.49}else{0.874}+(where_to-lane)*21.-side*3.)/55.;
    a.turn=(steer*1.15).clamp(-1.,1.);
    a.gas=1.;
    if f.tick<510{
        let goal=if chase{(f.cars[1-attacker].speed()+(gap-7.6)*1.71).clamp(0.,60.)}else{49.};
        a.stop=((v+1.64-goal)/7.).clamp(0.,0.83);
    }else{
        a.slide=if chase{f.tick<529}else{defend&&(603..625).contains(&f.tick)};
        // Rehearse both grounded escapes over the live input link.
        if !chase&&f.special.lines.is_some(){
            if t.id==7&&(548..578).contains(&f.tick){a.stop=1.;}
            if t.id==0&&(549..592).contains(&f.tick){a.turn=1.;}
        }
    }
    Some(a)
}
pub fn autopilot(g:&Game)->crate::car::Input{
    if let Some(a)=opening(g){return a}
    let c=*g.car();
    let target=if g.event.rule==crate::race::Rule::Rush{g.track.next_cell(g.field.special.charges[g.me].next,g.event.laps)}else{None};
    let mut scratch=c;
    let race=g.field.count>1;
    let peers=g.field.cars.map(|c|c.peer(&g.track));
    let rivals=if race{&peers[..g.field.count]}else{&peers[..0]};
    let skill=if g.me==0{0.957}else{0.938};
    let mut guide=scratch.pilot(&g.track,rivals,g.me,(skill,g.event.rain(),g.field.time()),target);
    if let Some(lines)=&g.field.special.lines{
        guide=lines.drive(&g.track,&g.event,g.me,&c,guide);
        // Deliberately drive into one intact wall. One peer breaks it and
        // the other follows through the opening using ordinary controls.
        if g.event.mode==Mode::Duel&&g.track.id==0&&lines.racers[g.me].next==0
            &&let Some(gate)=lines.gate(&g.track,0,g.event.laps)&&gate.armed(){
            let axis=g.track.road(c.s,c.lane).dir();
            let v=c.vel.dot(axis);
            let bias=g.track.turn(c.s+v*0.095,c.lane)*v*v*0.874;
            let aim=gate.side*(2.12+g.me as f32*2.94);
            guide.turn=((bias+(aim-c.lane)*16.5-c.vel.dot(axis.perp())*3.73)/c.side_power(&g.track,g.event.rain(),v).max(8.)).clamp(-1.,1.);
            guide.slide=false;
        }
    }
    let norm=guide.turn.clamp(-1.,1.);
    guide.turn=norm.signum()*((0.49+1.2*norm.abs()).sqrt()-0.7)/0.6;
    guide.ai=false;guide.analog=true;
    if g.field.tick<0{guide.gas=0.85;}
    if let Some((fork,d))=g.track.fork_cue(c.s,149.)&&d>1.5{
        // Deliberately separate the peers, changing who takes the high road.
        let goal=if (fork.a>1700.&&fork.a<4700.)==(g.me==0){-fork.high}else{fork.high};
        let lateral=c.vel.dot(g.track.at(c.s).dir().perp());
        let turn=((goal*6.1-c.lane-lateral*0.69)*0.165).clamp(-1.,1.);
        let share=((149.-d)*0.036).clamp(0.,1.);
        guide.turn+=share*(turn-guide.turn);
    }
    if c.flying()&&!c.act.hop{
        let q=c.arc;
        if g.track.wings(){
            if let Some(j)=g.track.features.jumps.iter().find(|j|g.track.delta(j.at,q.start).abs()<2.5){
                let dive=(g.me+q.jumps as usize)%2==1;
                let next=j.guidance(q.distance,dive);
                let aim=next.map_or(0.,|a|a.side);
                let side=c.vel.dot(g.track.at(c.s).dir().perp());
                let down=next.is_some_and(|n|n.kind==crate::track::stunt::HoopType::Dive);
                guide.turn=((aim-c.lane-side*0.166)*0.47).clamp(-1.,1.);
                guide.gas=if down{0.}else{1.};guide.stop=1.-guide.gas;
                guide.boost=q.distance>j.span*0.474&&next.is_some();
                // Tap to initiate a stunt. Steering resumes as soon as
                // the button is released, even while rolling about the body.
                guide.slide=q.trick==0&&q.turns<3&&q.airborne>0.42+q.turns as f32*1.156;
                if guide.slide{
                    guide.turn=match (q.turns+g.me as u8)%3{0=>0.,1=>1.,_=>-1.};
                }
                return guide
            }
        }
        let left=g.track.features.jumps.iter().find(|j|g.track.delta(j.at,q.start).abs()<2.5)
            .map_or(0.,|j|(q.vz+(q.vz*q.vz+2.*(q.height-j.climb)*j.gravity()).max(0.).sqrt())/j.gravity());
        guide.slide=q.airborne>0.11&&left>0.76&&q.turns<2;
        let choice=(g.me as u16+q.jumps+q.turns as u16)%4;
        if guide.slide{
            guide.stop=if choice==1{1.}else{0.};
            guide.boost=choice==3;
            guide.turn=match choice{0=>1.,3=>-1.,_=>0.};
        }else{guide.turn=0.;}
    }
    guide
}
const TEST_ROUTES:&[(usize,usize,bool)]=&[
    (6,0,false),(8,4,true),(7,2,false),(9,1,false),(11,4,true),(10,3,false),
    (0,2,false),(12,0,false),(13,2,false),(14,4,false),
];
pub const TEST_ROUNDS:usize=TEST_ROUTES.len();
pub fn route_index(round:usize)->usize{
    let offset=std::env::var("ASTRA_VALIDATION_START").ok().and_then(|n|n.parse::<usize>().ok()).unwrap_or(0);
    (round+offset.min(TEST_ROUNDS-1))%TEST_ROUNDS
}
pub fn route(round:usize)->(usize,usize,bool){
    TEST_ROUTES[route_index(round)]
}
pub fn result_format(g:&Game)->String{
    let s=&g.field.special;
    let attacks=|i:usize|{let c=g.field.cars[i];[c.act.hops,c.act.stomps,c.act.uppers,c.act.taken,c.drift.exits,c.act.evade.count]};
    let sides=if let Some(l)=s.lines{
        let score=|i:usize|{let r=l.racers[i];[r.next,r.vaults,r.charges,r.smashes]};
        format!(" walls {} sides {:x} broken {:x} runs {:?} {:?}",l.armed,l.right,l.broken,score(0),score(1))
    }else{String::new()};
    format!("{:?} points {:?} gate flags {:x} charges {}/{} action {:?} {:?}{sides}",g.event.rule,s.points,s.flags,
        s.charges[0].hits,s.charges[1].hits,attacks(0),attacks(1))
}
pub fn check_stunts(g:&Game)->Result<()>{
    let s=&g.field.special;
    if let Some(l)=&s.lines{
        let expected=(g.track.gates().len()*g.event.laps)as u8;
        if l.armed!=expected||l.racers[..2].iter().any(|r|r.next!=expected){
            return Err("barrier crossing mismatch".into())
        }
    }
    if !s.valid(&g.event,&g.track)||
        g.event.rule==crate::race::Rule::Rush&&s.charges[..2].iter().any(|q|q.hits==0)||
        g.event.rule==crate::race::Rule::Battle&&s.passed!=crate::race::special::GATES{
        return Err("rule scoring mismatch".into())
    }
    for (i,c) in g.field.cars[..2].iter().enumerate(){
        let q=c.arc;
        println!("P{} course {} jumps {} tricks {} rings {} pads {}",i+1,g.event.track,q.jumps,q.tricks,q.rings,q.pads);
        if (g.track.aerial()||g.track.gravel())&&((q.jumps as usize)<g.track.features.jumps.len().min(4)||q.tricks<2)||g.track.magnetic()&&q.pads==0||g.track.wings()&&q.rings<7{
            return Err("aerial/rail test did not engage".into())
        }
    }
    Ok(())
}
/// Exercise the same post-race controls with and without the native window.
pub fn rematch_scenario(g:&mut Game,round:usize)->Result<()>{
    use crate::game::Nav;
    let me=g.me;
    let l=g.duel.lobby;
    if l.ready[me]{return Ok(())}
    let target=route(round);
    if round>1&&me==1{
        g.select(0);g.act(Nav::Accept);return Ok(())
    }
    // Let the guest confirm the old course first, then change conditions.
    if me==0&&!l.ready[1]{return Ok(())}
    if me==1&&l.setup.players[1].model==3{
        if l.ready[0]&&(l.setup.track,l.setup.weather,l.setup.reverse)==target{
            println!("Confirmed new host conditions");
            g.select(0);g.act(Nav::Accept);
        }
        return Ok(())
    }
    g.select(1);g.act(Nav::Accept);
    if g.screen!=Screen::Match{return Err("expected next race settings".into())}
    if round==1{
        for (row,value) in [(1,if me==0{4}else{2}),(2,2),(3,1)]{
            g.select(row);
            for _ in 0..value{g.act(Nav::Right);}
        }
    }
    if me==0{
        g.select(9);g.act(Nav::Right);
        for (row,from,to) in [(4,l.setup.track,target.0),(5,l.setup.reverse as usize,target.2 as usize),(6,l.setup.weather,target.1)]{
            g.select(row);
            for _ in 0..from.abs_diff(to){g.act(if from<to{Nav::Right}else{Nav::Left});}
        }
    }
    if round==1{
        g.select(if me==0{8}else{4});
        for _ in 0..=me{g.act(Nav::Right);}
    }
    g.select(0);g.act(Nav::Accept);
    if !g.duel.lobby.ready[me]||g.screen!=Screen::Results{return Err("could not confirm next race".into())}
    println!("Ready from match setup, course {} car {}",g.duel.lobby.setup.track,g.duel.lobby.setup.players[me].model);
    Ok(())
}
pub fn validate_round(g:&Game,round:usize)->Result<()>{
    if g.duel.score.iter().sum::<u32>()as usize!=round{return Err("session score diverged".into())}
    if round==0&&g.field.cars[..2].iter().enumerate().any(|(i,c)|c.mods.tune!=crate::car::tune::PRESETS[3+i].1||c.mods.number!=67+i as u8){
        return Err("tune or decal mismatch".into())
    }
    if g.event.rule!=crate::race::Rule::Rush.next_duel(round as i32){return Err("wrong rule".into())}
    if (g.event.track,g.event.weather,g.event.reverse)!=route(round){return Err("wrong route".into())}
    if round>0&&(
        g.field.cars[0].model!=4||g.field.cars[1].model!=3||g.event.players.iter().any(|c|c.livery!=1)||
        g.field.cars[..2].iter().enumerate().any(|(i,c)|c.mods.tune!=crate::car::tune::PRESETS[1+i].1)){
        return Err("renegotiated car or track mismatch".into())
    }
    Ok(())
}
/// The integration test starts two separate native game processes. The throwaway
/// room code comes from the test runner environment and is never echoed.
pub fn peer(args:&[String])->Result<()>{
    use crate::game::Nav;
    use std::time::Duration;
    let guest=args.first().is_some_and(|v|v=="guest");let me=usize::from(guest);
    let hz=if guest{77.}else{105.};
    let scale:f32=args.get(1).map(|s|s.as_str()).unwrap_or("1").parse()?;
    let rounds:usize=args.get(2).map(|s|s.as_str()).unwrap_or("2").parse()?;
    let mut g=Game::new(Profile::default(),false);
    g.profile.network=match args.get(3).map(String::as_str){
        Some("relay")=>crate::link::Network::Relay,Some("lan")=>crate::link::Network::Lan,_=>crate::link::Network::Auto,
    };
    g.profile.setup.laps=1;let (t,w,rev)=route(0);
    g.profile.setup.track=if guest{1}else{t};
    g.profile.setup.reverse=rev;
    g.profile.setup.weather=if guest{5}else{w};g.profile.setup.players[0].model=me;g.profile.setup.players[0].paint=me+2;
    g.profile.setup.players[0].mods=crate::car::Mods{tune:crate::car::tune::PRESETS[3+me].1,finish:me as u8+1,rim:4,number:67+me as u8};
    g.selected=3;g.act(Nav::Accept);g.selected=me;g.act(Nav::Accept);
    if !guest{g.select(6);g.act(Nav::Right);g.select(0);g.act(Nav::Accept);}
    assert!(g.entering());g.type_code(&std::env::var("ASTRA_VALIDATION_ROOM")?);g.act(Nav::Accept);
    assert_eq!(g.screen,Screen::Wait);
    let start=Instant::now();let mut last=start;let mut mark=0.;let mut round=0;let mut voted=false;
    let mut screen=g.screen;
    loop{
        let now=Instant::now();
        if now.duration_since(start).as_secs_f32()>75.+rounds as f32*228./scale{return Err("duel timed out".into())}
        let dt=now.duration_since(last).as_secs_f32();last=now;
        let driver=autopilot(&g);
        g.tick(if g.live(){dt*scale}else{dt},driver,Default::default(),now);
        g.cues.clear();
        if screen!=g.screen{
            println!("{:0.3} s  {:?}",start.elapsed().as_secs_f32(),g.screen);
            screen=g.screen;
        }
        if g.screen==Screen::Loading&&!g.load_frame&&g.age>if guest{0.93}else{0.22}{
            validate_round(&g,round)?;g.ready();mark=0.;voted=false;
        }
        if g.screen==Screen::Run&&g.time>mark{
            println!("{:0.1}s  P1 {:0.0} m P2 {:0.0} m  {} ms  direct {}  rewind {}",g.time,g.field.cars[0].s,g.field.cars[1].s,g.duel.ping,g.duel.direct,g.duel.sync.max_rewind);
            let [a,b]=[g.field.cars[0],g.field.cars[1]];
            if let Some(fork)=g.track.fork_at(a.s){
                println!("Split {:0.0} m  P1 lane {:0.1} P2 lane {:0.1} split={}  span {:0.1} m",fork.a,a.lane,b.lane,g.track.apart(a.s,a.lane,b.s,b.lane),a.pos(&g.track).distance(b.pos(&g.track)));
            }
            mark+=4.;
        }
        if matches!(g.screen,Screen::Code|Screen::Home){return Err(format!("peer disconnected: {}",g.toast.0).into())}
        if g.screen==Screen::Results&&!voted&&g.age>0.34&&g.duel.peer_done{
            round+=1;
            check_stunts(&g)?;
            let f=&g.field;
            println!("RESULT {round}: {:0.6} {:0.6} P{} winner ({} hits, {} hits) {}",f.clock[0].finish,f.clock[1].finish,f.order[0]+1,f.cars[0].hits,f.cars[1].hits,result_format(&g));
            println!("Data {:0.1} B/s  {} corrections  {} max rewind",g.duel.bytes as f32/g.time,g.duel.sync.corrections,g.duel.sync.max_rewind);
            if !f.finished(0)||!f.finished(1){return Err("DNF".into())}
            if g.profile.network==crate::link::Network::Relay&&g.duel.direct{return Err("expected relay".into())}
            voted=true;
        }
        if g.screen==Screen::Results&&voted&&round<rounds{rematch_scenario(&mut g,round)?;}
        if round==rounds&&g.age>2.25{println!("VALIDATED  {round} rounds");break}
        if g.screen==Screen::Results&&g.age>22.{return Err("peer result acknowledgement timeout".into())}
        std::thread::sleep(Duration::from_secs_f32((1.0/hz-now.elapsed().as_secs_f32()).max(0.0001)));
    }
    Ok(())
}

#[test]
#[ignore="exercise both native validation drivers at multiple presentation rates"]
fn duel_routes(){
    use crate::{car::tune::PRESETS,race::Rule};
    std::thread::scope(|pool|{
        let jobs:Vec<_>=(0..TEST_ROUNDS).map(|round|pool.spawn(move||{
            let mut g=Game::new(Profile::default(),false);
            let (track,weather,reverse)=route(round);
            let mut setup=Setup{mode:Mode::Duel,laps:1,track,weather,reverse,rule:Rule::Rush.next_duel(round as i32),..Default::default()};
            for i in 0..=1{
                setup.players[i].model=if round==0{i}else{4-i};
                setup.players[i].mods.tune=PRESETS[if round==0{3+i}else{1+i}].1;
            }
            g.event=setup;g.track=Track::new(track,reverse);
            g.duel.score=[round as u32,0];
            for freq in [[1,1],[3,4],[5,7],[1,2]]{
                let mut controls=[Default::default();2];
                g.field=Field::grid(&g.track,setup);
                if g.opposite_grid(){g.field.reverse_sides(&g.track);}
                let mut state=String::new();
                for n in 0..30000{
                    for k in 0..2{
                        if n%freq[k]==0{
                            g.me=k;controls[k]=autopilot(&g);
                        }
                    }
                    g.field.advance(&g.track,&setup,controls);
                    if g.field.tick==685{
                        let a=g.field.cars[0];let b=g.field.cars[1];
                        state=format!("{:?} {:?} gap {:.1} evasions {}/{}",a.act.clash,b.act.clash,a.s-b.s,a.act.evade.count,b.act.evade.count);
                        if setup.rule==Rule::Breakline&&matches!(track,0|7){
                            assert_eq!(g.field.cars[usize::from(track==7)].act.evade.count,1,"{track} {freq:?}");
                        }
                    }
                    if g.field.finished(0)&&g.field.finished(1){break}
                }
                let f=&g.field;
                let a=f.cars[0];let b=f.cars[1];
                let q=&f.special.charges;
                let ok=check_stunts(&g).is_ok();
                println!("DRIVE {round} {} {ok} {state} t {:.1}/{:.1} hit {}/{} jumps {}/{} rings {}/{} tricks {}/{} tiles {}/{} charges {}/{}",
                    freq[0]+freq[1],f.clock[0].finish,f.clock[1].finish,a.hits,b.hits,a.arc.jumps,b.arc.jumps,a.arc.rings,b.arc.rings,a.arc.tricks,b.arc.tricks,a.arc.pads,b.arc.pads,q[0].hits,q[1].hits);
                if let Some(lines)=f.special.lines{
                    println!("CROSS {track} {}",result_format(&g));
                    if track==0{assert_eq!(lines.broken&1,1);}
                }
                assert!(ok&&f.finished(0)&&f.finished(1),"{track} {freq:?}");
            }
        })).collect();
        for job in jobs{job.join().unwrap();}
    });
}

