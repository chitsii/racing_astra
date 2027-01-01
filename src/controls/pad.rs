//! One sample shared by the operating system backends and scripted input.
//! Keep the XInput bit positions so Windows can pass the buttons through.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PadState {
    pub buttons: u16,
    pub left_trigger: u8,
    pub right_trigger: u8,
    pub lx: i16,
    pub ly: i16,
    pub rx: i16,
    pub ry: i16,
}

pub const DPAD_UP: u16 = 1;
pub const DPAD_DOWN: u16 = 2;
pub const DPAD_LEFT: u16 = 4;
pub const DPAD_RIGHT: u16 = 8;
pub const START: u16 = 0x10;
pub const BACK: u16 = 0x20;
pub const LEFT_THUMB: u16 = 0x40;
pub const RIGHT_THUMB: u16 = 0x80;
pub const LEFT_SHOULDER: u16 = 0x100;
pub const RIGHT_SHOULDER: u16 = 0x200;
pub const A: u16 = 0x1000;
pub const B: u16 = 0x2000;
pub const X: u16 = 0x4000;
pub const Y: u16 = 0x8000;

#[cfg(windows)]
impl From<windows_sys::Win32::UI::Input::XboxController::XINPUT_GAMEPAD> for PadState {
    fn from(v: windows_sys::Win32::UI::Input::XboxController::XINPUT_GAMEPAD) -> Self {
        Self {
            buttons: v.wButtons,
            left_trigger: v.bLeftTrigger,
            right_trigger: v.bRightTrigger,
            lx: v.sThumbLX,
            ly: v.sThumbLY,
            rx: v.sThumbRX,
            ry: v.sThumbRY,
        }
    }
}
