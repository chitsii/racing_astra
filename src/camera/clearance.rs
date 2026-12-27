//! Keep a high chase or action camera inside the driving corridor.
//! The constraint starts before either end of a tunnel, in either direction.
use super::Track;
use crate::track::CASCADE;
use glam::{Vec3, Vec3Swizzles};

pub(super) fn protect(t: &Track, s: f32, lane: f32, eye: Vec3) -> Vec3 {
    let gallery = t.id == CASCADE;
    if t.extreme() && !gallery {
        return eye;
    }
    let (s, _) = t.project_from(eye.xz(), s, lane);
    let section = t.road(s, lane);
    let at = eye - section.p;
    let d = at.dot(section.r);
    let h = at.dot(section.u);
    let (gap, edge, limit) = if gallery {
        let Some(split) = t.district(0) else {
            return eye;
        };
        if lane * split.high >= 0. {
            return eye;
        }
        let gap = t.delta(s, (split.a + split.b) * 0.5).abs() - 144.;
        if gap > 86. {
            return eye;
        }
        (
            gap,
            lane.signum() * (d * lane.signum()).clamp(0.63, t.wall - 0.63),
            7.05,
        )
    } else {
        let u = t.fraction(s);
        let gap = t
            .tunnel_spans()
            .iter()
            .map(|&(a, b)| (a - u).max(u - b) * t.len)
            .fold(f32::INFINITY, f32::min);
        let shoulder = (d.abs() - t.wall + 2.32).max(0.);
        // The two bevels start below the main ceiling.
        (
            gap,
            d.clamp(0.55 - t.wall, t.wall - 0.55),
            (5.69 - shoulder * 0.94).max(4.18),
        )
    };
    let blend = ((86. - gap) / 68.).clamp(0., 1.);
    let cover = blend * blend * (3. - 2. * blend);
    let push = (edge - d) * if gallery { cover } else { 1. };
    let raised = (h + push.abs() * 0.56).max(0.51);
    let height = raised - (raised - limit).max(0.) * cover;
    eye + section.r * push + section.u * (height - h)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::{self, Optics, Rig};
    use crate::car::Car;
    use crate::track::ROAD_COUNT;

    #[test]
    fn jumps_fit_under_tunnels_and_the_lower_gallery() {
        let mut n = 0;
        let mut transitions = 0;
        for id in (0..ROAD_COUNT).chain([CASCADE]) {
            for reverse in [false, true] {
                let t = Track::new(id, reverse);
                let mut cuts = vec![];
                for &(a, b) in t.tunnel_spans() {
                    let s = |v: f32| t.len * if reverse { 1. - v } else { v };
                    cuts.extend([s(a), s(b), s((a + b) * 0.5)]);
                }
                if id == CASCADE {
                    let split = t.district(0).unwrap();
                    let mid = (split.a + split.b) * 0.5;
                    cuts.extend([mid - 144., mid, mid + 144.]);
                }
                for cut in cuts {
                    let lanes = if id == CASCADE {
                        let low = -t.district(0).unwrap().high;
                        [low * 1.5, low * t.wall * 0.5, low * (t.wall - 1.3)]
                    } else {
                        [1.3 - t.wall, 0., t.wall - 1.3]
                    };
                    for lane in lanes {
                        for mode in [0, 1, 2] {
                            let mut rig = Rig::default();
                            rig.danger = 0.95;
                            rig.attack = 0.97;
                            let options = Optics {
                                height: 10,
                                dist: 10,
                                ..Optics::default()
                            };
                            let mut prev = None;
                            for step in -110..=110 {
                                let s = cut + step as f32;
                                let mut c = Car::new(0, 0);
                                c.set_pose(&t, s, lane, 96.);
                                c.act.hop = true;
                                c.arc.airborne = 0.48;
                                c.arc.height = 3.06;
                                let mut p = camera::weather(0, 0.);
                                if mode == 2 {
                                    let mut other = c;
                                    other.arc.height = 0.;
                                    other.s += 4.;
                                    camera::battle(&mut p, &t, &c, &other, 1., 0.);
                                } else {
                                    rig.apply(&mut p, &t, &c, mode, false, options);
                                }
                                let eye = camera::eye(&p);
                                assert!(eye.is_finite());
                                let (at, _) = t.project_from(eye.xz(), s, lane);
                                let road = t.road(at, lane);
                                let h = (eye - road.p).dot(road.u);
                                let x = (eye - road.p).dot(road.r);
                                if t.covered(at, lane) {
                                    let ceiling = if id == CASCADE {
                                        9.2
                                    } else {
                                        6.35 - (x.abs() - t.wall + 1.75).max(0.)
                                    };
                                    assert!(
                                        h > 0.42 && h < ceiling && x.abs() < t.wall,
                                        "{id} {reverse} at {at} mode {mode} x {x} h {h} ceiling {ceiling}"
                                    );
                                    if id == CASCADE {
                                        assert!(x * lane > 0.);
                                    }
                                    n += 1;
                                }
                                if let Some(height) = prev {
                                    assert!(
                                        f32::abs(h - height) < 0.68,
                                        "camera step on {id} {reverse} at {at} mode {mode} from {height} to {h}"
                                    );
                                    transitions += 1;
                                }
                                prev = Some(h);
                            }
                        }
                    }
                }
            }
        }
        println!("Tunnel camera {n} positions inside, {transitions} transitions");
        assert!(n > 20_000);
    }
}
