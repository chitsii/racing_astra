//! A local driving exercise from one real encounter. Never replace the race
//! field, write these inputs to a save, or send them to the other player.
use super::*;
use crate::car::action::Clash;
use std::collections::VecDeque;

const LEAD: i32 = 144;
const TAIL: i32 = 103;
const STRIDE: i32 = 12;
const RATE: f32 = 0.72;
type Keys = [Input; 2];
#[derive(Clone, Copy)]
struct Sample {
    keys: Keys,
    // Distance from the timing line after exactly this input, not a
    // comparison with the player's final position at the end of the race.
    distance: f32,
}
fn scores(c: &Car) -> [u16; 3] {
    [c.act.stomps, c.act.uppers, c.act.taken]
}

struct Clip {
    grid: Field,
    samples: Vec<Sample>,
    at: i32,
    hit: Car,
}
impl Clip {
    // Check the counterfactual's starting point against the actual encounter.
    // A rewind, a corrected snapshot, or an incomplete ending may invalidate it.
    fn matches(&self, g: &Game, exchange: crate::profile::Exchange) -> bool {
        let n = (self.at - self.grid.tick) as usize;
        if n < 58
            || self.samples.len() < n
            || exchange.result != self.hit.act.clash
            || ((exchange.at + g.replay.start) / DT - self.at as f32).abs() > 3.75
        {
            return false;
        }
        let mut f = self.grid;
        for sample in &self.samples[..n] {
            f.advance(&g.track, &g.event, sample.keys);
        }
        let c = f.cars[g.me];
        scores(&c) == scores(&self.hit)
            && c.act.clash == self.hit.act.clash
            && (c.s - self.hit.s).abs() < 0.02
            && (c.lane - self.hit.lane).abs() < 0.02
            && (c.energy - self.hit.energy).abs() < 0.001
    }
}

#[derive(Default)]
pub(super) struct Recorder {
    // Sparse keyframes and two seconds of commands, independent of race length.
    points: VecDeque<Field>,
    keys: VecDeque<(i32, Sample)>,
    clip: Option<Box<Clip>>,
    last: [u16; 3],
    cursor: u32,
    pub(super) offered: bool,
    pub(super) attempt: Option<Box<Attempt>>,
}

impl Recorder {
    pub(super) fn capture(&mut self, f: &Field, v: Keys, me: usize) {
        let tick = f.tick;
        if tick <= 0 {
            return;
        }
        let c = &f.cars[me];
        let score = scores(c);
        let sample = Sample {
            keys: v,
            distance: c.s,
        };
        if self.keys.back().is_some_and(|(p, _)| *p + 1 != tick) {
            // A local rewind can branch from before or after a previous hit.
            self.keys.clear();
            self.points.clear();
            if let Some(clip) = self.clip.as_mut() {
                if tick <= clip.at || tick <= clip.grid.tick + clip.samples.len() as i32 {
                    self.clip = None;
                }
            }
        }
        if self.keys.is_empty() {
            self.last = score;
        }
        self.keys.push_back((tick, sample));
        if self.keys.len() > 240 {
            self.keys.pop_front();
        }
        if tick % STRIDE == 0 || self.points.is_empty() {
            self.points.push_back(*f);
            if self.points.len() > 18 {
                self.points.pop_front();
            }
        }
        if c.act.clash != Clash::None && self.last != score {
            let prior = self.last;
            self.clip = self
                .points
                .iter()
                .filter(|p| {
                    let car = &p.cars[me];
                    scores(car) == prior
                        && car.act.spin == 0
                        && !p.finished(me)
                        && tick - p.tick >= 58
                })
                .min_by_key(|p| ((tick - p.tick - LEAD).abs(), p.tick))
                .map(|p| {
                    let mut samples = Vec::with_capacity((LEAD + TAIL + STRIDE) as usize);
                    samples.extend(
                        self.keys
                            .iter()
                            .filter(|(t, _)| *t > p.tick)
                            .map(|(_, sample)| *sample),
                    );
                    Box::new(Clip {
                        grid: *p,
                        samples,
                        at: tick,
                        hit: *c,
                    })
                });
        } else if let Some(clip) = &mut self.clip
            && tick <= clip.at + TAIL
            && tick == clip.grid.tick + clip.samples.len() as i32 + 1
            && !f.finished(me)
        {
            clip.samples.push(sample);
        }
        self.last = score;
    }
    pub(super) fn receive(&mut self, sync: &Sync, f: &Field) {
        let mut cursor = self.cursor;
        sync.visit_confirmed(f, &mut cursor, |after, v| self.capture(after, v, sync.me));
        self.cursor = cursor;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Ready,
    Driving,
    Done,
}

pub struct Attempt {
    pub field: Field,
    pub stage: Stage,
    pub outcome: Clash,
    pub dodged: bool,
    pub passed: bool,
    pub elapsed: f32,
    pub gap: f32,
    pub fuel: f32,
    pub difference: f32,
    step: f64,
    armed: bool,
    pub waiting_release: bool,
    ignore_launch: bool,
}
impl Attempt {
    pub(super) fn subtick(&self) -> f32 {
        (self.step as f32).clamp(0., DT)
    }
    fn new(clip: &Clip, me: usize) -> Self {
        Self {
            field: clip.grid,
            stage: Stage::Ready,
            outcome: Clash::None,
            dodged: false,
            passed: false,
            difference: 0.,
            elapsed: 0.,
            gap: 0.,
            fuel: clip.grid.cars[me].energy,
            step: 0.,
            armed: false,
            waiting_release: false,
            ignore_launch: true,
        }
    }
    fn advance(
        &mut self,
        clip: &Clip,
        me: usize,
        rival: usize,
        track: &Track,
        event: &Setup,
        local: Input,
    ) {
        let i = (self.field.tick - clip.grid.tick) as usize;
        let Some(sample) = clip.samples.get(i) else {
            self.stage = Stage::Done;
            return;
        };
        let mut pair = sample.keys;
        pair[me] = local;
        self.field.advance(track, event, pair);
        let now = self.field.tick;
        let c = &self.field.cars[me];
        self.elapsed = (now - clip.grid.tick) as f32 * DT;
        self.gap = track.delta(c.s, self.field.cars[rival].s);
        self.passed =
            track.delta(clip.grid.cars[me].s, clip.grid.cars[rival].s) <= 0. && self.gap > 0.;
        self.difference = c.s - sample.distance;
        self.dodged = c.act.evade.count > clip.grid.cars[me].act.evade.count;
        if self.outcome == Clash::None && scores(c) != scores(&clip.grid.cars[me]) {
            self.outcome = c.act.clash;
        }
        if i + 1 == clip.samples.len() || self.field.finished(me) {
            self.stage = Stage::Done;
            self.armed = false;
        }
    }
}

impl Game {
    pub fn attempt(&self) -> Option<&Attempt> {
        self.retry.attempt.as_deref()
    }
    pub fn retry_available(&self) -> bool {
        self.screen == Screen::Replay
            && self.review.is_some()
            && self.retry.offered
            && self.attempt().is_none()
    }
    pub fn driving_field(&self) -> &Field {
        self.attempt().map_or(&self.field, |a| &a.field)
    }
    pub(super) fn check_retry(&mut self, event: crate::profile::Exchange) {
        self.retry.offered = event.rival != self.me
            && event.rival < self.field.count
            && self
                .retry
                .clip
                .as_ref()
                .is_some_and(|clip| clip.matches(self, event));
    }
    pub fn begin_retry(&mut self) -> bool {
        if !self.retry_available() {
            return false;
        }
        let Some(clip) = self.retry.clip.as_ref() else {
            return false;
        };
        self.retry.attempt = Some(Box::new(Attempt::new(clip, self.me)));
        self.input_edges = Default::default();
        self.rig = Default::default();
        self.hit = 0.;
        self.filtered_turn = 0.;
        self.zoom = 0.;
        self.playing = false;
        self.focus = self.me;
        self.lookback = false;
        self.snap = true;
        self.hidden = false;
        self.cues.push(Cue::Ready);
        true
    }
    pub(super) fn retry_step(&mut self, dt: f32, mut v: Input, cam: CameraInput) {
        let (Some(a), Some(clip), Some(event)) = (
            self.retry.attempt.as_deref_mut(),
            self.retry.clip.as_deref(),
            self.review,
        ) else {
            self.pop();
            return;
        };
        if !self.focused {
            self.input_edges = Default::default();
            self.playing = false;
            return;
        }
        if a.stage != Stage::Driving {
            if v.gas < 0.28 {
                a.armed = true;
            }
            if !a.armed || v.gas < 0.55 {
                a.waiting_release = !a.armed;
                a.ignore_launch = v.slide;
                self.input_edges = Default::default();
                self.follow_action(dt, 0.);
                return;
            }
            let held = a.ignore_launch;
            *a = Attempt::new(clip, self.me);
            a.ignore_launch = held;
            a.stage = Stage::Driving;
            self.snap = true;
            self.rig = Default::default();
            self.hit = 0.;
            self.zoom = 0.;
            self.filtered_turn = 0.;
            self.cues.push(Cue::Go);
        }
        if !v.slide {
            a.ignore_launch = false;
        }
        if a.ignore_launch {
            v.slide = false;
        }
        v.reset = false;
        v.ai = false;
        self.input_edges.sample(v);
        a.step += (dt * RATE) as f64;
        while a.step >= DT as f64 && a.stage == Stage::Driving {
            a.advance(
                clip,
                self.me,
                event.rival,
                &self.track,
                &self.event,
                self.input_edges.peek(v),
            );
            self.input_edges.accept();
            a.step -= DT as f64;
        }
        self.playing = a.stage == Stage::Driving;
        self.lookback = cam.back;
        self.follow_action(dt, cam.spin);
    }
}
#[cfg(test)]
mod tests;
