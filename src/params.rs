//! 場面を決める値。キー操作と自動撮影の両方がここだけを触る。
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};

#[derive(Clone, Debug)]
pub struct Params {
    pub jitter:[f32;2],
    pub spray:f32,
    pub lightning:f32,
    pub road:[f32;4], // length (m), half-width, direction, outdoor rain
    pub velocity:[f32;4],
    pub roll: f32,
    pub weather: [f32; 4], // wet, street lamps, speed, quality
    pub clock: [f32; 4], // race time, course, lens aperture, focal distance
    pub lens: [f32; 4], // motion, digital mirror, boost, camera mode
    pub time: f32,
    pub dist: f32,
    pub storm: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub eye: f32,
    pub fov: f32,
    pub height: f32,
    pub sun_el: f32,
    pub sun_az: f32,
    pub exposure: f32,
    pub wave: bool,
    /// 水面上を進んだ距離
    pub travel: [f32; 2],
}

impl Default for Params {
    fn default() -> Self {
        Self {
            jitter:[0.;2],spray:0.,lightning:0.,velocity:[0.;4],road:[0.;4],
            roll: 0., weather:[0.,0.,0.,1.], clock: [0.;4],lens:[0.;4],
            time: 60., dist: 30000., storm: 0., yaw: 0., pitch: -3., eye: 1.05, fov: 58., height: 3000.,
            sun_el: 24., sun_az: 14., exposure: 0., wave: false, travel: [0.; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Globals {
    vp: Mat4,
    ivp: Mat4,
    eye: [f32; 4],
    sun: [f32; 4],
    wave: [f32; 4],
    res: [f32; 4],
    grid: [f32; 4],
    wind: [f32; 4],
    len: [f32; 4],
    off: [[f32; 4]; 4],
    misc: [f32; 4],
    weather:[f32;4],
    clock:[f32;4],
    lens:[f32;4],
    forward:[f32;4],
    velocity:[f32;4],
    road:[f32;4],
    sampling:[f32;4],
    berths:[[f32;4];8],
}

pub const COLS: u32 = 448;
pub const ROWS: u32 = 352;
pub const LEN: [f32; 4] = [2311., 401., 67., 11.3];

impl Params {
    fn tan_max(&self, aspect: f32) -> f32 {
        let half = ((self.fov.to_radians() * 0.5).tan() * aspect).atan();
        // 上下を向くと画面の隅はより横まで見える
        let spread = half + self.yaw.to_radians().abs() + self.pitch.to_radians().abs() * 0.45;
        spread.min(1.35).tan() * 1.08
    }

    // Keep the complete local camera frame, including roll. This remains
    // well-defined on the exact vertical tangent of a loop.
    pub fn axes(&self)->(Vec3,Vec3,Vec3){
        let (sy,cy)=self.yaw.to_radians().sin_cos();
        let (sp,cp)=self.pitch.to_radians().sin_cos();
        let (sr,cr)=self.roll.sin_cos();
        let f=Vec3::new(cy*cp,sp,sy*cp);
        let plane=Vec3::new(-sy,0.,cy);
        let up=plane.cross(f);
        (f,up*cr+plane*sr,plane*cr-up*sr)
    }
    pub fn projection(&self,aspect:f32)->(Mat4,Vec3){
        let (f,u,_)=self.axes();
        let view=Mat4::look_to_rh(Vec3::ZERO,f,u);
        let vp=Mat4::perspective_infinite_reverse_rh(self.fov.to_radians(),aspect,0.051)*view;
        (vp,f)
    }
    pub fn globals(&self, w: u32, h: u32, dt: f32, first: bool, crest: [f32; 2]) -> Globals {
        let aspect=w as f32/h as f32;
        let (raw,f)=self.projection(aspect);
        let vp=Mat4::from_translation(Vec3::new(self.jitter[0],self.jitter[1],0.))*raw;
        let night=self.sun_el<0.;
        let (se, ce) = self.sun_el.abs().to_radians().sin_cos();
        let (sa, ca) = self.sun_az.to_radians().sin_cos();
        let st = self.storm;
        let off = LEN.map(|l| [(self.travel[0] / l).fract(), (self.travel[1] / l).fract(), 0., 0.]);
        let exposure = 2f32.powf(self.exposure - 0.75 + if night{0.53}else{st * 1.6});
        Globals {
            vp,
            ivp: vp.inverse(),
            eye: [self.travel[0], self.eye, self.travel[1], self.time],
            sun: [ce * ca, se, ce * sa, if night{0.41}else{20.}],
            wave: [if self.wave { self.dist } else { 1e7 }, self.height, crest[0], st],
            res: [w as f32, h as f32, dt, f32::from(u8::from(first))],
            grid: [COLS as f32, ROWS as f32, self.tan_max(aspect), f32::from(u8::from(self.wave))],
            wind: [7.0 + 18. * st, 60_000. + 60_000. * st, std::f32::consts::PI - 0.45, 1.25],
            len: LEN,
            off,
            misc: [exposure, self.travel[0], self.travel[1], crest[1]],
            weather:self.weather,clock:self.clock,lens:self.lens,forward:f.extend(self.yaw.to_radians()).to_array(),
            velocity:self.velocity,road:self.road,sampling:[self.jitter[0],self.jitter[1],self.spray,self.lightning],
            berths:if self.clock[1]==crate::track::TYPHOON as f32{crate::world::shipping::contacts(self.travel)}else{[[0.;4];8]},
        }
    }

    /// 近くは細かく、巨大波の面には専用に行を割り当てる。
    pub fn rows(&self, crest: [f32; 2]) -> Vec<f32> {
        if !self.wave {
            return (0..ROWS).map(|i| 4.*((i as f32/(ROWS-1) as f32*9.4).exp()-1.)).collect();
        }
        const M: usize = 6000;
        let end = if self.wave { (self.dist + crest[0] + 1900.).max(500.) } else { 90_000. };
        let (lo, hi) = (self.dist - 900., self.dist + crest[0] + 1500.);
        let start = -5.5f32;
        let at = |i: usize| start - 1. + ((i as f32 / (M - 1) as f32) * (end - start + 1.).ln()).exp();
        let mut sum = vec![0f32; M];
        let log_total = ((end + 7.) / 1.5).ln();
        for i in 1..M {
            let (a, b) = (at(i - 1), at(i));
            let mid = 0.5 * (a + b);
            let wall = if self.wave { ((b.min(hi) - a.max(lo)).max(0.)) / (hi - lo) * 0.42 } else { 0. };
            sum[i] = sum[i - 1] + (b - a) / (mid + 7.) / log_total + wall;
        }
        let total = sum[M - 1];
        let mut j = 1;
        (0..ROWS)
            .map(|r| {
                let t = r as f32 / (ROWS - 1) as f32 * total;
                while j < M - 1 && sum[j] < t {
                    j += 1;
                }
                let k = ((t - sum[j - 1]) / (sum[j] - sum[j - 1]).max(1e-9)).clamp(0., 1.);
                at(j - 1) + (at(j) - at(j - 1)) * k
            })
            .collect()
    }
}
