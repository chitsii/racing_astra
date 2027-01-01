//! Keep the native event loop alive while the driver compiles shaders.
//! The loading image is a clean game frame from a Meridian battle replay.
use super::*;
use fontdue::{Font, FontSettings};
use std::sync::atomic::{AtomicU8, Ordering};

type Worker = JoinHandle<std::result::Result<Display, String>>;

pub(super) struct Loading {
    #[cfg(target_os = "macos")]
    splash: Option<crate::mac::Splash>,
    window: Arc<Window>,
    job: Worker,
    start: Instant,
    status: Arc<AtomicU8>,
    image: Card,
    next: Instant,
}

impl Loading {
    pub(super) fn begin(events: &ActiveEventLoop, app: &App) -> Result<Self> {
        let window = Display::open(events, &app.g, app.smoke, app.benchmark)?;
        let init = window.inner_size();
        let size = (init.width.max(2), init.height.max(2));
        let win = window.clone();
        let track = app.g.track.clone();
        let profile = app.g.profile.clone();
        // Both AppKit and Win32 require the owning UI thread.
        // Create the surface here, then transfer it with its instance.
        let instance = Gpu::instance(app.backends)?;
        let surface = instance.create_surface(window.clone())?;
        let status = Arc::new(AtomicU8::new(0));
        let stage = status.clone();
        let start = Instant::now();
        let job = std::thread::Builder::new()
            .name("graphics".into()).stack_size(8 * 1024 * 1024)
            .spawn(move || {
                let load = || Display::load(win, &profile, &track, (instance,surface), size, &stage)
                    .map_err(|e| e.to_string());
                #[cfg(target_os = "macos")]
                return objc2::rc::autoreleasepool(|_| load());
                #[cfg(not(target_os = "macos"))]
                load()
            })?;
        let image = Card::new()?;
        let mut loading = Self {
            #[cfg(target_os = "macos")]
            splash: if app.smoke { None } else { crate::mac::Splash::attach(&window) },
            window, job, start, status, image, next: start
        };
        loading.paint(true);
        Ok(loading)
    }

    pub(super) fn pending(&mut self, events: &ActiveEventLoop) -> bool {
        if self.job.is_finished() { return false }
        self.paint(false);
        events.set_control_flow(ControlFlow::WaitUntil(self.next));
        true
    }

    pub(super) fn paint(&mut self, force: bool) {
        if !force && Instant::now() < self.next { return }
        let stage = self.status.load(Ordering::Relaxed);
        self.image.update(stage, self.start.elapsed().as_secs_f32());
        #[cfg(windows)]
        self.image.present(&self.window);
        #[cfg(target_os = "macos")]
        if let Some(splash) = &self.splash {
            splash.paint(&self.image.pixels, W, H);
        }
        self.next = Instant::now() + Duration::from_millis(66);
    }

    pub(super) fn finish(self, p: &Profile) -> Result<Display> {
        let mut display = self.job.join().map_err(|_| "graphics initialization failed")??;
        let size = self.window.inner_size();
        // Configure the swapchain only after the native loading image is done.
        display.resize(size.width, size.height, p)?;
        Ok(display)
    }
}

const W: usize = 1920;
const H: usize = 1080;
const FIRE: u32 = 0xff5225;
const WHITE: u32 = 0xf9fcff;
const ICE: u32 = 0x70eaff;
const STAGES: [&str; 4] = [
    "グラフィックスを初期化中", "シェーダーを準備中", "コースを構築中", "マシンを読み込み中"
];

struct Card {
    pixels: Vec<u32>,
    jp: Font,
    stage: u8,
}

fn blend(old: u32, new: u32, alpha: u32) -> u32 {
    let part = |shift: u32| ((((old >> shift) & 255) * (255-alpha)
        + ((new >> shift) & 255) * alpha + 127) / 255) << shift;
    part(0) | part(8) | part(16)
}

fn font(name: &str) -> Result<Font> {
    let data = std::fs::read(crate::resources::path(format!("assets/{name}.ttf")))?;
    Ok(Font::from_bytes(data, FontSettings { scale: 72., ..Default::default() })?)
}

fn label(pixels: &mut [u32], face: &Font, text: &str, at: (usize,usize), size: f32, gap: f32, tint: u32) {
    let mut pen = at.0 as f32;
    for letter in text.chars() {
        let (g, coverage) = face.rasterize(letter, size);
        let x = pen.round() as i32 + g.xmin;
        let y = at.1 as i32 - g.ymin - g.height as i32;
        for (j, &a) in coverage.iter().enumerate() {
            let u = (x + (j % g.width) as i32) as usize;
            let v = (y + (j / g.width) as i32) as usize;
            if u < W && v < H {
                let entry = &mut pixels[v*W+u];
                *entry = blend(*entry, tint, a.into());
            }
        }
        pen += g.advance_width + gap;
    }
}

impl Card {
    fn new() -> Result<Self> {
        let mut pixels = vec![0x060b14;W*H];
        if let Ok(file) = std::fs::File::open(crate::resources::path("assets/ignition.png"))
            && let Ok(mut reader) = png::Decoder::new(std::io::BufReader::new(file)).read_info()
            && (reader.info().width,reader.info().height)==(W as u32,H as u32)
        {
            let mut data = vec![0;W*H*4];
            if let Ok(out) = reader.next_frame(&mut data)
                && matches!(out.color_type,png::ColorType::Rgb|png::ColorType::Rgba) {
                let stride = if out.color_type == png::ColorType::Rgb {3} else {4};
                for (i, rgb) in data.chunks_exact(stride).take(W*H).enumerate() {
                    let col = u32::from_be_bytes([0, rgb[0], rgb[1], rgb[2]]);
                    let x = i%W;
                    let y = i/W;
                    let top = (335usize.saturating_sub(y)*146/335) * (1320usize.saturating_sub(x)) / 1320;
                    let shade = top.max(y.saturating_sub(625)*255/340).min(255);
                    pixels[i] = blend(col,0x060b14,shade as u32);
                }
            }
        }
        let speed = font("BarlowCondensed-BoldItalic")?;
        let bold = font("Barlow-Bold")?;
        let jp = font("UIJP")?;
        for y in 0..74 {
            let row = (y+83)*W + 94;
            let span = |a,b| row+a..row+b;
            let left = 54*(74-y)/74;
            pixels[span(left,left+25)].fill(FIRE);
            if y >= 24 {
                let width = (y-24)*35/50;
                pixels[span(79-width,79+(y-24)*24/50)].fill(FIRE);
            }
        }
        label(&mut pixels,&speed,"ASTRA",(209,157),107.,1.7,WHITE);
        label(&mut pixels,&bold,concat!("AIRBORNE     /     ", env!("CARGO_PKG_VERSION_MAJOR"), ".", env!("CARGO_PKG_VERSION_MINOR")),(101,206),24.,4.5,ICE);
        label(&mut pixels,&bold,"STOMP    +    COUNTER",(100,875),19.,2.6,FIRE);
        label(&mut pixels,&jp,"屋根を踏んで加速。下からジャンプで迎撃。",(98,935),34.,0.8,WHITE);
        label(&mut pixels,&jp,"ジャンプ１回に燃料 15%　　ブレーキで回収",(100,992),23.,0.5,0xc9d3e0);
        Ok(Self { pixels, jp, stage: 255 })
    }

    fn update(&mut self, stage: u8, elapsed: f32) {
        if self.stage != stage {
            self.stage = stage;
            for y in 966..1008 { self.pixels[y*W+1400..y*W+1830].fill(0x060b14); }
            let msg = STAGES[usize::from(stage)];
            let width = msg.chars().count()*24;
            label(&mut self.pixels, &self.jp, msg, (1820-width,992), 23., 1., WHITE);
        }
        let runner = (elapsed*0.40).fract()*1.4-0.2;
        for x in 0..1720 {
            let lead = ((0.16-(runner-x as f32/1720.).abs()).max(0.)*1590.)as u32;
            let c = blend(0x213449, ICE, lead);
            for y in 1024..1029 { self.pixels[y*W+100+x] = c; }
        }
    }

    #[cfg(windows)]
    fn present(&self, window: &Window) {
        use winit::raw_window_handle::{HasWindowHandle,RawWindowHandle};
        use windows_sys::Win32::Graphics::Gdi::*;
        let Ok(token) = window.window_handle() else { return };
        let RawWindowHandle::Win32(win) = token.as_raw() else {return};
        let size = window.inner_size();
        let (width,height) = (size.width as i32,size.height as i32);
        if width < 2 || height < 2 { return }
        let scale = (width as f32/W as f32).min(height as f32/H as f32);
        let (w,h) = ((scale*W as f32).round()as i32,(scale*H as f32).round()as i32);
        let (x,y) = ((width-w)/2,(height-h)/2);
        let info = BITMAPINFO {
            bmiHeader:BITMAPINFOHEADER {
                biSize:size_of::<BITMAPINFOHEADER>() as u32, biWidth:W as i32,biHeight:-(H as i32),
                biPlanes:1, biBitCount:32, biCompression:BI_RGB, ..Default::default()
            }, ..Default::default()
        };
        let hwnd = win.hwnd.get() as *mut _;
        // The window and top-down BGRX buffer live for the entire synchronous
        // call. No surface presentation occurs until this loader is retired.
        unsafe {
            let dc = GetDC(hwnd);
            if dc.is_null() {return}
            if width>w || height>h {
                PatBlt(dc,0,0,x,height,BLACKNESS);
                PatBlt(dc,x+w,0,width-x-w,height,BLACKNESS);
                PatBlt(dc,0,0,width,y,BLACKNESS);
                PatBlt(dc,0,y+h,width,height-y-h,BLACKNESS);
            }
            let old = SetStretchBltMode(dc,HALFTONE);
            StretchDIBits(dc,x,y,w,h,0,0,W as i32,H as i32,
                self.pixels.as_ptr().cast(),&info,DIB_RGB_COLORS,SRCCOPY);
            SetStretchBltMode(dc,old);
            ReleaseDC(hwnd,dc);
        }
    }

}

#[cfg(test)]
#[test]
fn boot_card_matches_all_loading_stages() {
    let mut card = Card::new().unwrap();
    for stage in 0..STAGES.len() {
        card.update(stage as u8,stage as f32);
        assert_eq!(card.stage,stage as u8);
        assert!(card.pixels[980*W+1400..980*W+1830].iter().any(|&v|v>0x808080));
    }
    assert!(card.pixels.iter().any(|&p|p==FIRE));
}

#[cfg(test)]
#[test]
#[ignore="export the native loading surface to inspect its layout"]
fn inspect_loading_screen() {
    std::fs::create_dir_all("shots").unwrap();
    let mut card=Card::new().unwrap();
    card.update(1,1.36);
    let data:Vec<_>=card.pixels.iter().flat_map(|&p|[(p>>16) as u8,(p>>8) as u8,p as u8]).collect();
    let writer=std::fs::File::create("shots/initializing.png").unwrap();
    let mut encoder=png::Encoder::new(writer,W as u32,H as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.write_header().unwrap().write_image_data(&data).unwrap();
}


