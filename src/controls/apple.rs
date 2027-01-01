//! Extended gamepads use the same physical positions and dead zone as XInput.
use super::{Game, Pad, PadState, pad};
use objc2::{msg_send, rc::Retained, runtime::NSObjectProtocol, sel};
use objc2_core_haptics::CHHapticEngine;
use objc2_foundation::NSData;
use objc2_game_controller::{GCController, GCExtendedGamepad, GCHapticsLocalityDefault};
use std::time::{Duration, Instant};

#[derive(Default)]
pub(super) struct Controller {
    device: Option<Retained<GCController>>,
    rumble: Option<Rumble>,
}

impl Pad {
    pub(super) fn read(&mut self, g: &mut Game, dt: f32) -> Option<PadState> {
        if self.apple.device.is_none() {
            self.search -= dt;
            if self.search > 0.0 {
                return None;
            }
            self.search = 0.5;
        }
        // The native event loop polls on the main thread. Retain the chosen
        // controller so a newly connected second pad cannot take over a duel.
        let devices = unsafe { GCController::controllers() };
        if let Some(active) = &self.apple.device {
            if devices.iter().any(|c| std::ptr::eq(&*c, &**active))
                && let Some(input) = unsafe { active.extendedGamepad() }
            {
                return Some(sample(&input));
            }
            self.apple = Controller::default();
            self.disconnected(g);
            return None;
        }
        for device in devices.iter() {
            if let Some(input) = unsafe { device.extendedGamepad() } {
                self.apple.rumble = Rumble::connect(&device);
                self.apple.device = Some(device);
                return Some(sample(&input));
            }
        }
        None
    }

    pub(super) fn motors(&mut self, large: f32, fine: f32) {
        if let Some(motor) = &mut self.apple.rumble {
            motor.pulse(large, fine);
        }
    }
}

fn sample(p: &GCExtendedGamepad) -> PadState {
    let axis = |v: f32| (v.clamp(-1., 1.) * 32768.).round() as i16;
    let trigger = |v: f32| (v.clamp(0., 1.) * 255.).round() as u8;
    // All values come from one retained extended profile. Only buttons
    // introduced as optional elements are allowed to return nil.
    unsafe {
        let d = p.dpad();
        let l = p.leftThumbstick();
        let r = p.rightThumbstick();
        let keys = [
            (pad::DPAD_UP, d.up().isPressed()),
            (pad::DPAD_DOWN, d.down().isPressed()),
            (pad::DPAD_LEFT, d.left().isPressed()),
            (pad::DPAD_RIGHT, d.right().isPressed()),
            (pad::A, p.buttonA().isPressed()),
            (pad::B, p.buttonB().isPressed()),
            (pad::X, p.buttonX().isPressed()),
            (pad::Y, p.buttonY().isPressed()),
            (pad::LEFT_SHOULDER, p.leftShoulder().isPressed()),
            (pad::RIGHT_SHOULDER, p.rightShoulder().isPressed()),
            (pad::START, p.buttonMenu().isPressed()),
            (pad::BACK, p.buttonOptions().is_some_and(|b| b.isPressed())),
            (
                pad::LEFT_THUMB,
                p.leftThumbstickButton().is_some_and(|b| b.isPressed()),
            ),
            (
                pad::RIGHT_THUMB,
                p.rightThumbstickButton().is_some_and(|b| b.isPressed()),
            ),
        ];
        PadState {
            buttons: keys
                .into_iter()
                .filter(|(_, down)| *down)
                .fold(0, |bits, (b, _)| bits | b),
            left_trigger: trigger(p.leftTrigger().value()),
            right_trigger: trigger(p.rightTrigger().value()),
            lx: axis(l.xAxis().value()),
            ly: axis(l.yAxis().value()),
            rx: axis(r.xAxis().value()),
            ry: axis(r.yAxis().value()),
        }
    }
}

// Short, bounded transients avoid a latched vibration on focus loss. Use
// sharpness for the lighter motor and cache the patterns outside the frame loop.
struct Rumble {
    engine: Retained<CHHapticEngine>,
    patterns: [[Retained<NSData>; 8]; 2],
    last: Option<(Instant, f32)>,
}
impl Rumble {
    fn connect(device: &GCController) -> Option<Self> {
        let engine: Retained<CHHapticEngine> = unsafe {
            let haptics = device.haptics()?;
            // objc2-game-controller 0.3 omits this selector on macOS.
            if !haptics.respondsToSelector(sel!(createEngineWithLocality:)) {
                return None;
            }
            let engine: Option<Retained<CHHapticEngine>> =
                msg_send![&*haptics, createEngineWithLocality: GCHapticsLocalityDefault];
            engine?
        };
        unsafe {
            engine.setPlaysHapticsOnly(true);
            engine.setAutoShutdownEnabled(true);
        }
        let patterns = [0.18, 0.76].map(|sharp| {
            std::array::from_fn(|i| {
                let data = serde_json::json!({
                    "Version": 1,
                    "Pattern": [{"Event": {
                        "Time": 0, "EventType": "HapticTransient",
                        "EventParameters": [
                            {"ParameterID": "HapticIntensity", "ParameterValue": (i+1) as f32 / 8.},
                            {"ParameterID": "HapticSharpness", "ParameterValue": sharp}
                        ]
                    }}]
                });
                NSData::with_bytes(data.to_string().as_bytes())
            })
        });
        Some(Self {
            engine,
            patterns,
            last: None,
        })
    }

    fn pulse(&mut self, large: f32, fine: f32) {
        let amp = large.max(fine);
        if amp < 0.07 {
            return;
        }
        if let Some((last, prev)) = self.last
            && last.elapsed() < Duration::from_millis(if amp > prev + 0.23 { 32 } else { 78 })
        {
            return;
        }
        let pattern = &self.patterns[usize::from(fine > large)][((amp * 8.) as usize).min(7)];
        self.last = Some((Instant::now(), amp));
        // Haptics may become unavailable while the pad is still usable.
        let _ = unsafe { self.engine.playPatternFromData_error(pattern) };
    }
}
