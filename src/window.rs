//! Native presentation, event routing and loading. No network waits on the UI thread.
mod net_check;
mod boot;
use crate::{
    controls::Controls,game::{Game,Nav,Screen,Cue},gpu::{Frame,Gpu,Result},profile::{Profile,folder},
    track::Track,world::World,
};
use std::{sync::Arc,time::{Duration,Instant,SystemTime},thread::JoinHandle};
use winit::{
    application::ApplicationHandler,event::{ElementState,MouseButton,MouseScrollDelta,WindowEvent},
    event_loop::{ActiveEventLoop,ControlFlow,EventLoop},dpi::PhysicalSize,window::{Fullscreen,Window,WindowId,Icon}
};

fn icon()->Option<Icon>{
    let mut reader=png::Decoder::new(std::io::BufReader::new(std::fs::File::open(crate::resources::path("assets/icon.png")).ok()?)).read_info().ok()?;
    let mut buf=vec![0;reader.output_buffer_size()?];let info=reader.next_frame(&mut buf).ok()?;
    let pixels=match info.color_type{
        png::ColorType::Rgba=>buf,png::ColorType::Rgb=>buf.chunks_exact(3).flat_map(|c|[c[0],c[1],c[2],255]).collect(),
        _=>return None
    };Icon::from_rgba(pixels,info.width,info.height).ok()
}
fn scale(gpu:&Gpu,adapter:&wgpu::Adapter,p:&Profile,w:u32,h:u32)->f32{
    let count=w as f32*h as f32;
    let info=adapter.get_info();
    let fast=info.device_type==wgpu::DeviceType::DiscreteGpu;
    let size=gpu.device.limits().max_texture_dimension_2d;
    match p.resolution{
        1=>1.,2=>0.8,3=>0.65,
        _ if p.antialias==0&&p.quality==2&&w.max(h)*2<=size&&count<=5_000_000.=>2.,
        _ if p.antialias==0&&p.quality==1&&fast&&count<=2_300_000.&&w.max(h)*2<=size&&
            ["RTX 40","RTX 50","RTX 308","RTX 309","RX 79","RX 90"].iter().any(|s|info.name.contains(s))=>2.,
        _ if p.quality==0=>(1_280_000./count).sqrt().clamp(0.52,1.),
        _ if !fast=>(1_625_000./count).sqrt().clamp(0.5,1.),
        _=>1.
    }
}
type Key=(usize,bool);
type Job=JoinHandle<std::result::Result<World,String>>;
struct Display{
    #[cfg(target_os="macos")]
    fullscreen_request:bool,
    window:Arc<Window>,surface:wgpu::Surface<'static>,adapter:wgpu::Adapter,gpu:Gpu,frame:Frame,
    timing:[f32;8],quality:(usize,usize,bool,usize),installed:Key,job:Option<(Key,Job)>,minimized:bool,
}
impl Display{
    fn open(events:&ActiveEventLoop,g:&Game,smoke:bool,bench:bool)->Result<Arc<Window>>{
        let p=&g.profile;
        let initial=if bench{(1920,1080)}else if smoke{(1280,720)}else if let Some(m)=events.primary_monitor(){
            let w=(m.size().width*86/100).min(m.size().height*16*84/900).min(1920);
            (w,w*9/16)
        }else{(1280,720)};
        let opts=Window::default_attributes().with_title(concat!("ASTRA   /   AIRBORNE   ", env!("CARGO_PKG_VERSION_MAJOR"), ".", env!("CARGO_PKG_VERSION_MINOR"))).with_window_icon(icon())
            .with_inner_size(PhysicalSize::new(initial.0,initial.1)).with_min_inner_size(PhysicalSize::new(800,450))
            .with_fullscreen(p.fullscreen.then_some(Fullscreen::Borderless(None))).with_visible(!smoke).with_active(!smoke);
        Ok(Arc::new(events.create_window(opts)?))
    }
    fn load(window:Arc<Window>,p:&Profile,track:&Track,context:(wgpu::Instance,wgpu::Surface<'static>),size:(u32,u32),status:&std::sync::atomic::AtomicU8)->Result<Self>{
        use std::sync::atomic::Ordering::Relaxed;
        let start=Instant::now();
        let (instance,surface)=context;

        status.store(1,Relaxed);
        let (mut gpu,adapter)=Gpu::new(&instance,Some(&surface))?;
        println!("Graphics ready in {:.2}s",start.elapsed().as_secs_f32());
        status.store(2,Relaxed);
        let (w,h)=size;
        let frame=gpu.scaled(w,h,scale(&gpu,&adapter,p,w,h));
        let world=World::generate(track)?;
        status.store(3,Relaxed);
        gpu.install(world)?;
        println!("World ready in {:.2}s",start.elapsed().as_secs_f32());
        Ok(Self{
            #[cfg(target_os="macos")]
            fullscreen_request:p.fullscreen,
            window,surface,adapter,gpu,frame,timing:[0.;8],quality:(p.quality,p.resolution,p.vsync,p.antialias),
            installed:(track.id,track.reverse),job:None,minimized:false})
        
    }
    fn resize(&mut self,w:u32,h:u32,p:&Profile)->Result<()>{
        self.minimized=w<2||h<2;
        if self.minimized{return Ok(())}
        let mut config=self.surface.get_default_config(&self.adapter,w,h).ok_or("surface config")?;
        config.format=self.gpu.out();config.desired_maximum_frame_latency=2;
        config.present_mode=if p.vsync{wgpu::PresentMode::AutoVsync}else{wgpu::PresentMode::AutoNoVsync};
        self.surface.configure(&self.gpu.device,&config);
        let flags=(p.quality,p.resolution,p.vsync,p.antialias);
        if w!=self.frame.w||h!=self.frame.h||self.quality!=flags{
            self.frame=self.gpu.scaled(w,h,scale(&self.gpu,&self.adapter,p,w,h));self.quality=flags;
        }
        Ok(())
    }
    fn ensure(&mut self,g:&mut Game)->Result<bool>{
        let s=self.window.inner_size();let p=&g.profile;
        // macOS changes Spaces asynchronously. Submit each request only once.
        #[cfg(target_os="macos")]
        let fullscreen=self.fullscreen_request;
        #[cfg(not(target_os="macos"))]
        let fullscreen=self.window.fullscreen().is_some();
        if fullscreen!=p.fullscreen{
            #[cfg(target_os="macos")]
            { self.fullscreen_request=p.fullscreen; }
            self.window.set_fullscreen(p.fullscreen.then_some(Fullscreen::Borderless(None)));
        }
        if self.quality!=(p.quality,p.resolution,p.vsync,p.antialias){self.resize(s.width,s.height,p)?;}
        let key=g.displayed_track();
        if !g.in_race&&(g.track.id,g.track.reverse)!=self.installed{
            let (id,rev)=self.installed;
            g.track=if rev{Track::new(id,true)}else{g.tracks[id].clone()};
        }
        if self.job.as_ref().is_some_and(|(_,j)|j.is_finished()){
            let (k,job)=self.job.take().unwrap();
            let world=job.join().map_err(|_|"track loader failed")??;
            if k==key{
                self.gpu.install(world)?;self.installed=k;g.snap=true;
                if !g.in_race{
                    g.track=if k.1{Track::new(k.0,true)}else{g.tracks[k.0].clone()};
                    g.preview_age=0.;
                }
            }
        }
        if key!=self.installed&&self.job.is_none()&&(g.in_race||!g.preview_drive()||g.preview_age>0.18){
            self.job=Some((key,std::thread::spawn(move||World::generate(&Track::new(key.0,key.1)).map_err(|e|e.to_string()))));
        }
        Ok(self.installed==(g.track.id,g.track.reverse))
    }
    fn present(&mut self,g:&mut Game,dt:f32,loaded:bool)->Result<()>{
        let w=self.frame.w;let h=self.frame.h;
        let prep=Instant::now();
        if loaded{
            self.gpu.game_frame(g,&self.frame,dt,!g.shot);
            if g.shot{
                let path=folder().join("Photos");let tm=SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_millis();
                let file=format!("ASTRA_{tm}.png");
                let result=std::fs::create_dir_all(&path).map_err(Into::into).and_then(|_|self.gpu.save(&self.frame,&path.join(&file).to_string_lossy()));
                if result.is_ok(){g.notify(format!("撮影しました   /   {file}"));g.cues.push(Cue::Shutter);g.hud_flash=0.16;}
                else{g.notify("写真を保存できませんでした");}
                g.shot=false;
            }
        }else if let Some(hud)=self.gpu.hud.as_mut(){
            hud.draw(g,w,h);hud.upload(&self.gpu.queue);
        }
        if self.minimized{return Ok(())}
        let acquire=Instant::now();
        match self.surface.get_current_texture(){
            Ok(tex)=>{
                let submit=Instant::now();
                let target=tex.texture.create_view(&Default::default());
                if loaded{self.gpu.draw(&self.frame,&target);}
                else{self.gpu.loading_screen(&target);}
                let flip=Instant::now();
                self.window.pre_present_notify();tex.present();
                self.timing[2]=(acquire-prep).as_secs_f32()*1000.;
                self.timing[3]=(submit-acquire).as_secs_f32()*1000.;
                self.timing[4]=(flip-submit).as_secs_f32()*1000.;
                self.timing[5]=flip.elapsed().as_secs_f32()*1000.;
            }
            Err(wgpu::SurfaceError::Lost|wgpu::SurfaceError::Outdated)=>{
                let s=self.window.inner_size();self.resize(s.width,s.height,&g.profile)?;
            }
            Err(wgpu::SurfaceError::Timeout)=>{}
            Err(e)=>return Err(e.into()),
        }
        Ok(())
    }
}

struct App{
    loading:Option<boot::Loading>,
    backends:wgpu::Backends,
    audio:Option<crate::audio::Output>,retry:f32,
    benchmark:bool,samples:Vec<f32>,cost:Vec<[f32;8]>,end:Instant,
    d:Option<Display>,g:Game,controls:Controls,last:Instant,next:Instant,smoke:bool,frames:usize,phase:usize,
    duel_run:Option<net_check::DuelRun>,
    error:Option<Box<dyn std::error::Error>>,perf:(Instant,usize),mouse_age:f32,
}
pub fn run(args:&[String])->Result<()>{
    let benchmark=args.iter().any(|s|s=="--bench");
    let backends=crate::gpu::backends(args)?;
    let duel_run=net_check::DuelRun::from_args(args)?;
    let smoke=duel_run.is_some()||benchmark||args.iter().any(|s|s=="--smoke");
    if smoke{std::fs::create_dir_all("shots")?;}
    let mut p=if smoke{Profile::default()}else{Profile::load()};
    if smoke||args.iter().any(|s|s=="--window"){p.fullscreen=false;}
    if args.iter().any(|s|s=="--low"){p.quality=0;p.resolution=3;}
    if smoke{p.vsync=false;p.master=0;}
    let now=Instant::now();
    let mut app=App{
        audio:None,retry:0.,benchmark,backends,duel_run,loading:None,samples:Vec::new(),cost:Vec::new(),end:now,
        d:None,g:Game::new(p,!smoke),controls:Default::default(),last:now,next:now,
        smoke,frames:0,phase:0,error:None,perf:(now,0),mouse_age:0.,
    };
    let events=EventLoop::new()?;
    events.run_app(&mut app)?;
    app.controls.release();app.g.flush();
    match app.error{Some(e)=>Err(e),None=>Ok(())}
}

impl App{
    fn measure(&mut self,dt:f32)->Result<()>{
        let d=self.d.as_mut().unwrap();
        let g=&mut self.g;
        // Reproducible 8-car tests on a native swap chain, with audio running.
        let cases=[
            (0,1,0,1,0), (1,2,0,1,0), (2,3,0,1,0),
            (2,3,2,1,1), (1,2,0,1,1), (1,2,0,0,3)
        ];
        if g.clock>104.{return Err("benchmark timed out".into())}
        if g.screen==Screen::Run{
            if g.field.time()<0.2{
                // Finish warming the pipelines and the audio mixer.
                return Ok(())
            }
            self.samples.push(dt*1000.);self.cost.push(d.timing);
            if g.field.time()<8.2{return Ok(())}
            self.samples.sort_by(f32::total_cmp);
            let n=self.samples.len();let quantile=|v:f32|self.samples[((n-1)as f32*v)as usize];
            let rate=1000.*n as f32/self.samples.iter().sum::<f32>();
            let scale=scale(&d.gpu,&d.adapter,&g.profile,d.frame.w,d.frame.h);
            println!("BENCH {:?}, {}x{} @ {:.2}, {} frames, {:.1} fps, ms p50 {:.2} p95 {:.2} p99 {:.2} max {:.2}",
                cases[self.phase],d.frame.w,d.frame.h,scale,n,rate,quantile(0.50),quantile(0.95),quantile(0.99),self.samples[n-1]);
            for (k,name) in ["wait","input","prepare","acquire","submit","present","other","total"].iter().enumerate(){
                self.cost.sort_by(|a,b|a[k].total_cmp(&b[k]));
                let avg=self.cost.iter().map(|v|v[k]).sum::<f32>()/n as f32;
                println!("{name:>9} avg:{avg:.2} ms p95:{:.2} p99:{:.2} max:{:.2}",self.cost[n*95/100][k],self.cost[n*99/100][k],self.cost[n-1][k]);
            }
            self.samples.clear();self.cost.clear();
            self.phase+=1;
            if self.phase==cases.len(){g.quit=true;return Ok(())}
        }
        if g.screen!=Screen::Loading{
            let (track,weather,camera,quality,resolution)=cases[self.phase];
            g.profile.camera=camera;g.profile.quality=quality;g.profile.resolution=resolution;
            g.profile.setup.track=track;g.profile.setup.weather=weather;
            g.go_grid(g.preview(),0);
            g.field.tick= -155;
        }
        Ok(())
    }
    fn exercise(&mut self)->Result<()>{
        let d=self.d.as_mut().unwrap();
        let g=&mut self.g;
        match self.phase{
            0 if self.frames>15=>{
                d.gpu.save(&d.frame,"shots/native-home.png")?;
                g.act(Nav::Accept);g.profile.setup.track=1;g.profile.setup.weather=2;g.act(Nav::Accept);
                self.phase=1;
            }
            1 if g.screen==Screen::Run&&g.field.time()>1.25=>{
                d.gpu.save(&d.frame,"shots/native-drive.png")?;
                g.act(Nav::Back);
                if g.screen!=Screen::Pause||g.car().speed()<2.{return Err("smoke test: no movement".into())}
                self.phase=2;
            }
            2 if g.age>0.24=>{
                g.profile.resolution=3;g.act(Nav::Accept);g.act(Nav::Camera);
                self.phase=3;
            }
            3 if g.age>0.42=>{
                d.gpu.save(&d.frame,"shots/native-low.png")?;
                g.home();self.phase=4;
            }
            4 if g.age>0.65&&d.installed==(0,false)=>{
                println!("SMOKE OK. {} presents, {} km/h, {:?}",self.frames,g.car().speed()*3.6,d.installed);
                g.quit=true;
            }
            _=>()
        }
        if g.clock>30.{return Err("smoke test timed out".into())}
        Ok(())
    }
    fn tick(&mut self)->Result<()>{
        let now=Instant::now();
        let dt=(now-self.last).as_secs_f32().min(0.18);
        self.last=now;
        if let Some(test)=&mut self.duel_run{test.step(&mut self.g,self.d.as_mut().unwrap(),self.frames)?;}
        else if self.benchmark{self.measure(dt)?;}else if self.smoke{self.exercise()?;}
        let g=&mut self.g;
        let d=self.d.as_mut().unwrap();
        let loaded=d.ensure(g)?;
        let input_at=Instant::now();
        let (mut driver,cam)=if self.smoke{Default::default()}else{self.controls.poll(g,dt)};
        if self.smoke{driver.gas=if g.field.tick>= -8{1.}else{0.};}
        if (self.benchmark||self.duel_run.is_some())&&g.live(){driver=crate::probe::autopilot(g);}
        if let Some(test)=&self.duel_run&&g.attempt().is_some(){driver=test.practice_input(g,self.frames);}
        let before=g.screen;
        g.tick(dt,driver,cam,now);
        let correct=loaded&&d.installed==(g.track.id,g.track.reverse);
        let ready=correct&&g.screen==Screen::Loading&&!g.load_frame&&before==Screen::Loading&&g.age>0.18;
        self.mouse_age+=dt;
        if !self.smoke{
            d.window.set_cursor_visible(!g.pad&&(!matches!(g.screen,Screen::Run|Screen::Photo|Screen::Replay)||self.mouse_age<1.65));
        }
        d.timing[1]=input_at.elapsed().as_secs_f32()*1000.;
        if !d.minimized||ready{d.present(g,dt,correct)?;}
        if ready{g.ready();self.last=Instant::now();}
        self.retry-=dt;
        if self.audio.as_ref().is_some_and(|a|a.lost()){self.audio=None;self.retry=0.2;}
        if self.audio.is_none()&&self.retry<=0.{
            match crate::audio::Output::start(){Ok(output)=>self.audio=Some(output),Err(e)=>eprintln!("audio output: {e}")}
            self.retry=10.;
        }
        if let Some(a)=&self.audio{a.update(g);}
        g.cues.clear();
        d.timing[0]=(now-self.end).as_secs_f32()*1000.;
        self.end=Instant::now();
        d.timing[7]=(self.end-now).as_secs_f32()*1000.;
        d.timing[6]=d.timing[7]-d.timing[1..6].iter().sum::<f32>();
        self.frames+=1;self.perf.1+=1;
        if self.perf.0.elapsed().as_secs_f32()>=1.0{
            if self.smoke{
                println!("{}x{}, {:0.1} fps, {:?}, {:0.2} s",d.frame.w,d.frame.h,self.perf.1 as f32/self.perf.0.elapsed().as_secs_f32(),g.screen,g.field.time());
            }
            self.perf=(Instant::now(),0);
        }
        let hz=if self.duel_run.is_some(){60.}else if d.minimized||!g.focused{if g.duel.link.is_some(){60.}else{15.}}else if g.live()||g.attempt().is_some()&&g.playing{360.}else{90.};
        self.next=now+Duration::from_secs_f32(1./hz);
        Ok(())
    }
    fn event(&mut self,event:WindowEvent)->Result<()>{
        let Some(d)=&mut self.d else{return Ok(())};
        let g=&mut self.g;
        match event{
            WindowEvent::Resized(sz)=>{
                #[cfg(target_os="macos")]
                if !self.smoke&&d.fullscreen_request==g.profile.fullscreen{
                    let actual=d.window.fullscreen().is_some();
                    if actual!=d.fullscreen_request{
                        d.fullscreen_request=actual;
                        g.profile.fullscreen=actual;
                        g.dirty=true;
                    }
                }
                d.resize(sz.width,sz.height,&g.profile)?;g.snap=true;
            }
            WindowEvent::CloseRequested=>g.quit=true,
            WindowEvent::Focused(v) if !self.smoke=>{
                g.focused=v;if !v{self.controls.release();if g.screen==Screen::Run&&g.duel.link.is_none(){g.act(Nav::Back);}}
            }
            WindowEvent::KeyboardInput{event,is_synthetic:false,..} if !self.smoke=>self.controls.key(g,event),
            WindowEvent::CursorMoved{position,..} if !self.smoke=>{
                self.mouse_age=0.;
                let (x,y)=(position.x as f32,position.y as f32);
                self.controls.drag(g,x,y);
                if self.controls.dragging&&g.screen==Screen::Replay&&g.attempt().is_none()&&!g.hidden&&
                    let Some(t)=d.gpu.hud.as_ref().and_then(|h|h.timeline(x,y,true)){
                    g.review=None;g.playhead=t*g.replay.len();g.snap=true;
                }
                if !self.controls.dragging&&g.age>0.05&&
                    let Some((n,_))=d.gpu.hud.as_ref().and_then(|h|h.hit(x,y)){g.select(n);}
            }
            WindowEvent::MouseInput{state,button,..} if !self.smoke&&g.focused=>{
                let (x,y)=self.controls.pointer;
                self.controls.dragging=false;
                if state==ElementState::Pressed{
                    if button==MouseButton::Right{g.act(Nav::Back);}
                    if button==MouseButton::Left{
                        if g.screen==Screen::Replay{
                            if g.attempt().is_some(){return Ok(())}
                            if g.retry_available()&&!g.hidden&&d.gpu.hud.as_ref().is_some_and(|h|h.on_retry(x,y)){
                                g.begin_retry();return Ok(())
                            }
                            if !g.hidden&&let Some(t)=d.gpu.hud.as_ref().and_then(|h|h.timeline(x,y,false)){
                                self.controls.dragging=true;g.review=None;g.playhead=t*g.replay.len();g.snap=true;
                            }
                        }else if g.screen==Screen::Results&&g.age>0.03&&d.gpu.hud.as_ref().is_some_and(|h|h.on_review(g,x,y)){
                            g.act(Nav::Moment(true));
                        }else if let Some((n,act))=d.gpu.hud.as_ref().and_then(|h|h.hit(x,y))&&g.age>0.03&&
                            (g.screen==Screen::Keypad&&n<39||n<g.rows().len()){
                            g.select(n);g.act(act);
                        }else{self.controls.dragging=true;}
                    }
                }
            }
            WindowEvent::MouseWheel{delta,phase,..} if !self.smoke&&g.focused=>{
                match delta{
                    MouseScrollDelta::PixelDelta(v) if cfg!(target_os="macos")=>{
                        self.controls.scroll_pixels(g,(v.y/d.window.scale_factor()) as f32,
                            phase==winit::event::TouchPhase::Started);
                    }
                    MouseScrollDelta::LineDelta(_,dy)=>self.controls.scroll(g,dy),
                    MouseScrollDelta::PixelDelta(v)=>self.controls.scroll(g,v.y as f32*0.03),
                }
            }
            WindowEvent::RedrawRequested if !d.minimized&&Instant::now()>=self.next=>self.tick()?,
            _=>()
        }
        Ok(())
    }
    fn stop(&mut self,events:&ActiveEventLoop,error:Box<dyn std::error::Error>){
        self.error=Some(error);events.exit();
    }
}
impl ApplicationHandler for App{
    #[cfg(target_os="macos")]
    fn exiting(&mut self,_:&ActiveEventLoop){
        // Command-Q can terminate the application before run_app returns.
        self.controls.release();
        self.g.flush();
    }
    fn resumed(&mut self,events:&ActiveEventLoop){
        if self.d.is_none()&&self.loading.is_none(){
            match boot::Loading::begin(events,self){
                Ok(task)=>self.loading=Some(task),
                Err(e)=>self.stop(events,e)
            }
        }
    }
    fn about_to_wait(&mut self,events:&ActiveEventLoop){
        if self.g.quit{events.exit();return}
        if let Some(loader)=self.loading.as_mut(){
            if loader.pending(events){return}
            match self.loading.take().unwrap().finish(&self.g.profile){
                Ok(d)=>{
                    if !self.smoke{self.g.focused=d.window.has_focus();}
                    self.d=Some(d);self.last=Instant::now();self.perf=(self.last,0);
                    self.next=self.last;self.end=self.last;
                }
                Err(e)=>{self.stop(events,e);return}
            }
        }
        if self.d.is_none(){return}
        // Windows may stop invalidating an obscured surface entirely. Poll
        // inputs and the network from the timer as well as paint events.
        if Instant::now()>=self.next&&let Err(e)=self.tick(){self.stop(events,e);return}
        events.set_control_flow(ControlFlow::WaitUntil(self.next));
    }
    fn window_event(&mut self,events:&ActiveEventLoop,_:WindowId,event:WindowEvent){
        if let Some(loader)=self.loading.as_mut(){
            match event{
                WindowEvent::CloseRequested=>{self.g.quit=true;events.exit();}
                WindowEvent::RedrawRequested|WindowEvent::Resized(_)=>loader.paint(true),
                _=>{}
            }
            return
        }
        if let Err(e)=self.event(event){self.stop(events,e);}
        if self.g.quit{events.exit();}
    }
}
