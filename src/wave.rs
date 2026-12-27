//! 巨大波の断面。角度を水面の長さで積分して作る。
pub const COUNT: usize = 8192;
pub const STEP: f32 = 2.0;

pub struct Profile {
    /// x, y, 角度, その高さでの波の厚み
    pub table: Vec<[f32; 4]>,
    /// 頂上までの水面長と水平距離
    pub crest: [f32; 2],
}

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0., 1.);
    t * t * t * (t * (t * 6. - 15.) + 10.)
}

/// 反り上がり、急な壁、丸い頂上、緩い背中。長さは頂上の高さ=1へ正規化する。
fn angle(u: f64) -> f64 {
    let (rise, hold, roll) = (1.55, 0.22, 0.42);
    let (top, back) = (70f64.to_radians(), -24f64.to_radians());
    if u < rise {
        top * smooth(u / rise).powf(0.8)
    } else if u < rise + hold {
        top
    } else {
        top + (back - top) * smooth((u - rise - hold) / roll)
    }
}

pub fn profile(height: f32) -> Profile {
    let walk = |scale: f64, len: usize, step: f64| {
        let (mut x, mut y) = (0f64, 0f64);
        (0..len)
            .map(|i| {
                let a = angle((i as f64 + 0.5) * step / scale);
                let out = [x, y.max(0.), a];
                x += a.cos() * step;
                y += a.sin() * step;
                out
            })
            .collect::<Vec<_>>()
    };
    let unit = walk(1., 6000, 0.001);
    let peak = unit.iter().map(|p| p[1]).fold(0., f64::max);
    let line = walk(f64::from(height) / peak, COUNT, f64::from(STEP));
    let top = line.iter().enumerate().max_by(|a, b| a.1[1].total_cmp(&b.1[1])).map_or(0, |p| p.0);
    let mut back = top;
    let mut table = vec![[0f32; 4]; COUNT];
    for i in (0..=top).rev() {
        while back + 1 < COUNT && line[back][1] > line[i][1] {
            back += 1;
        }
        table[i][3] = (line[back][0] - line[i][0]) as f32;
    }
    for (t, p) in table.iter_mut().zip(&line) {
        (t[0], t[1], t[2]) = (p[0] as f32, p[1] as f32, p[2] as f32);
    }
    Profile { crest: [top as f32 * STEP, line[top][0] as f32], table }
}
