//! Controls for two players on one screen, merged from the keyboard, raylib's
//! gamepads and, on Gizlet OS, the handheld's own evdev devices.
//!
//! One handheld: 1P steers with the D-pad or left stick and confirms with L1;
//! 2P steers with the right stick and confirms with R1. A and B (swapped by
//! `GIZLET_SWAP_AB=1`) confirm and go back in menus. Two gamepads: each player
//! uses their own pad's D-pad or left stick, with A, L1 or R1 to confirm.
//! Keyboard: 1P uses WASD, F or Space, R to cancel; 2P uses the arrow keys,
//! Enter, Backspace to cancel; Esc goes back and P pauses.

use crate::rules::Dir;
use raylib_sys::{self as ffi, KeyboardKey as K};
#[cfg(not(all(target_os = "linux", feature = "gizlet-os")))]
use raylib_sys::{GamepadAxis as Axis, GamepadButton as G};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(all(target_os = "linux", feature = "gizlet-os")), allow(dead_code))]
pub enum Button {
    Up,
    Down,
    Left,
    Right,
    A,
    B,
    X,
    Y,
    L1,
    R1,
    L2,
    R2,
    Select,
    Start,
    Home,
    L3,
    R3,
    VolumeUp,
    VolumeDown,
    Power,
}

pub const BUTTONS: usize = 20;

/// The physical state of one controller this frame.
#[derive(Clone, Default)]
pub struct RawPad {
    #[cfg_attr(not(all(target_os = "linux", feature = "gizlet-os")), allow(dead_code))]
    pub name: Option<String>,
    pub buttons: [bool; BUTTONS],
    /// Left X/Y and right X/Y in -1..1, then the left and right triggers in 0..1.
    pub axes: [f32; 6],
}

impl RawPad {
    pub fn set(&mut self, b: Button) {
        self.buttons[b as usize] = true;
    }

    pub fn on(&self, b: Button) -> bool {
        self.buttons[b as usize]
    }
}

#[cfg(not(all(target_os = "linux", feature = "gizlet-os")))]
const PAD: [(G, Button); 14] = [
    (G::GAMEPAD_BUTTON_LEFT_FACE_UP, Button::Up),
    (G::GAMEPAD_BUTTON_LEFT_FACE_DOWN, Button::Down),
    (G::GAMEPAD_BUTTON_LEFT_FACE_LEFT, Button::Left),
    (G::GAMEPAD_BUTTON_LEFT_FACE_RIGHT, Button::Right),
    (G::GAMEPAD_BUTTON_RIGHT_FACE_RIGHT, Button::A),
    (G::GAMEPAD_BUTTON_RIGHT_FACE_DOWN, Button::B),
    (G::GAMEPAD_BUTTON_RIGHT_FACE_UP, Button::X),
    (G::GAMEPAD_BUTTON_RIGHT_FACE_LEFT, Button::Y),
    (G::GAMEPAD_BUTTON_LEFT_TRIGGER_1, Button::L1),
    (G::GAMEPAD_BUTTON_RIGHT_TRIGGER_1, Button::R1),
    (G::GAMEPAD_BUTTON_LEFT_TRIGGER_2, Button::L2),
    (G::GAMEPAD_BUTTON_RIGHT_TRIGGER_2, Button::R2),
    (G::GAMEPAD_BUTTON_MIDDLE_LEFT, Button::Select),
    (G::GAMEPAD_BUTTON_MIDDLE_RIGHT, Button::Start),
];

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum PadMode {
    #[default]
    None,
    Single,
    Dual,
}

/// What one player pressed this frame.
#[derive(Clone, Copy, Default, Debug)]
pub struct Player {
    pub dir: Option<Dir>,
    pub confirm: bool,
    pub back: bool,
}

/// Everything pressed this frame. `dir`, `ok` and `back` drive menus.
#[derive(Clone, Copy, Default, Debug)]
pub struct Frame {
    pub players: [Player; 2],
    pub dir: Option<Dir>,
    pub ok: bool,
    pub back: bool,
    pub start: bool,
    pub pads: PadMode,
}

const DIRS: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Held {
    dirs: [[bool; 4]; 3],
    confirm: [bool; 2],
    back: [bool; 2],
    ok: bool,
    menu_back: bool,
    start: bool,
}

/// The direction a stick points, once it leaves the middle.
pub fn stick(x: f32, y: f32) -> [bool; 4] {
    let mut d = [false; 4];
    if x.abs().max(y.abs()) < 0.5 {
        return d;
    }
    if x.abs() > y.abs() {
        d[if x > 0.0 { 3 } else { 2 }] = true;
    } else {
        d[if y > 0.0 { 1 } else { 0 }] = true;
    }
    d
}

fn dpad(pad: &RawPad) -> [bool; 4] {
    [pad.on(Button::Up), pad.on(Button::Down), pad.on(Button::Left), pad.on(Button::Right)]
}

fn or(into: &mut [bool; 4], from: [bool; 4]) {
    for (a, b) in into.iter_mut().zip(from) {
        *a |= b;
    }
}

/// The first direction held now that was not held before.
fn edge(now: [bool; 4], before: [bool; 4]) -> Option<Dir> {
    (0..4).find(|&k| now[k] && !before[k]).map(|k| DIRS[k])
}

fn hold(pads: &[RawPad], keyboard: Held, swap_ab: bool) -> Held {
    let mut h = keyboard;
    let (ok, back) = if swap_ab { (Button::B, Button::A) } else { (Button::A, Button::B) };
    for pad in pads {
        h.ok |= pad.on(ok);
        h.menu_back |= pad.on(back);
        h.start |= pad.on(Button::Start);
    }
    match pads.len() {
        0 => {}
        1 => {
            let pad = &pads[0];
            or(&mut h.dirs[0], dpad(pad));
            or(&mut h.dirs[0], stick(pad.axes[0], pad.axes[1]));
            or(&mut h.dirs[1], stick(pad.axes[2], pad.axes[3]));
            h.confirm[0] |= pad.on(Button::L1);
            h.confirm[1] |= pad.on(Button::R1);
        }
        _ => {
            for (p, pad) in pads.iter().take(2).enumerate() {
                or(&mut h.dirs[p], dpad(pad));
                or(&mut h.dirs[p], stick(pad.axes[0], pad.axes[1]));
                h.confirm[p] |= pad.on(ok) || pad.on(Button::L1) || pad.on(Button::R1);
                h.back[p] |= pad.on(back);
            }
        }
    }
    let (a, b) = (h.dirs[0], h.dirs[1]);
    or(&mut h.dirs[2], a);
    or(&mut h.dirs[2], b);
    h
}

fn frame(h: &Held, prev: &Held, pads: usize) -> Frame {
    let rise = |now: bool, before: bool| now && !before;
    let mut f = Frame {
        dir: edge(h.dirs[2], prev.dirs[2]),
        ok: rise(h.ok, prev.ok),
        back: rise(h.menu_back, prev.menu_back),
        start: rise(h.start, prev.start),
        pads: match pads {
            0 => PadMode::None,
            1 => PadMode::Single,
            _ => PadMode::Dual,
        },
        ..Frame::default()
    };
    for p in 0..2 {
        f.players[p] = Player {
            dir: edge(h.dirs[p], prev.dirs[p]),
            confirm: rise(h.confirm[p], prev.confirm[p]),
            back: rise(h.back[p], prev.back[p]),
        };
    }
    f
}

pub struct Input {
    prev: Held,
    swap_ab: bool,
    #[cfg(all(target_os = "linux", feature = "gizlet-os"))]
    evdev: crate::evdev::Evdev,
}

impl Input {
    pub fn new() -> Input {
        Input {
            prev: Held::default(),
            swap_ab: std::env::var("GIZLET_SWAP_AB").is_ok_and(|v| v == "1"),
            #[cfg(all(target_os = "linux", feature = "gizlet-os"))]
            evdev: crate::evdev::Evdev::default(),
        }
    }

    pub fn poll(&mut self) -> Frame {
        let key = |k: K| unsafe { ffi::IsKeyDown(k as i32) };
        let keyboard = Held {
            dirs: [
                [key(K::KEY_W), key(K::KEY_S), key(K::KEY_A), key(K::KEY_D)],
                [key(K::KEY_UP), key(K::KEY_DOWN), key(K::KEY_LEFT), key(K::KEY_RIGHT)],
                [false; 4],
            ],
            confirm: [key(K::KEY_F) || key(K::KEY_SPACE), key(K::KEY_ENTER) || key(K::KEY_KP_ENTER)],
            back: [key(K::KEY_R), key(K::KEY_BACKSPACE)],
            ok: false,
            menu_back: key(K::KEY_ESCAPE),
            start: key(K::KEY_P),
        };
        let pads = self.pads();
        let held = hold(&pads, keyboard, self.swap_ab);
        let f = frame(&held, &self.prev, pads.len());
        self.prev = held;
        f
    }

    #[cfg(all(target_os = "linux", feature = "gizlet-os"))]
    fn pads(&mut self) -> Vec<RawPad> {
        self.evdev.poll(unsafe { ffi::GetTime() });
        let mut pad = RawPad::default();
        if self.evdev.state(&mut pad) {
            vec![pad]
        } else {
            Vec::new()
        }
    }

    #[cfg(not(all(target_os = "linux", feature = "gizlet-os")))]
    fn pads(&mut self) -> Vec<RawPad> {
        (0..4).filter(|&g| unsafe { ffi::IsGamepadAvailable(g) }).take(2).map(raylib_pad).collect()
    }
}

#[cfg(not(all(target_os = "linux", feature = "gizlet-os")))]
fn raylib_pad(g: i32) -> RawPad {
    let mut pad = RawPad::default();
    for (gb, b) in PAD {
        if unsafe { ffi::IsGamepadButtonDown(g, gb as i32) } {
            pad.set(b);
        }
    }
    let axes = [Axis::GAMEPAD_AXIS_LEFT_X, Axis::GAMEPAD_AXIS_LEFT_Y, Axis::GAMEPAD_AXIS_RIGHT_X, Axis::GAMEPAD_AXIS_RIGHT_Y];
    for (slot, axis) in axes.into_iter().enumerate() {
        pad.axes[slot] = unsafe { ffi::GetGamepadAxisMovement(g, axis as i32) };
    }
    pad
}

#[cfg(test)]
mod tests {
    use super::*;

    fn handheld(f: impl Fn(&mut RawPad)) -> Vec<RawPad> {
        let mut pad = RawPad::default();
        f(&mut pad);
        vec![pad]
    }

    #[test]
    fn sticks_need_a_firm_push() {
        assert_eq!(stick(0.3, -0.2), [false; 4]);
        assert_eq!(stick(0.9, 0.2), [false, false, false, true]);
        assert_eq!(stick(-0.1, -0.8), [true, false, false, false]);
    }

    #[test]
    fn one_handheld_splits_left_and_right_between_players() {
        let pads = handheld(|p| {
            p.axes[0] = -1.0;
            p.axes[3] = 1.0;
            p.set(Button::R1);
        });
        let h = hold(&pads, Held::default(), false);
        let f = frame(&h, &Held::default(), 1);
        assert_eq!(f.players[0].dir, Some(Dir::Left));
        assert_eq!(f.players[1].dir, Some(Dir::Down));
        assert!(!f.players[0].confirm);
        assert!(f.players[1].confirm);
        assert_eq!(f.pads, PadMode::Single);
    }

    #[test]
    fn presses_only_count_on_the_first_frame() {
        let pads = handheld(|p| {
            p.set(Button::L1);
            p.set(Button::Up);
        });
        let h = hold(&pads, Held::default(), false);
        let first = frame(&h, &Held::default(), 1);
        let second = frame(&h, &h, 1);
        assert!(first.players[0].confirm && first.players[0].dir == Some(Dir::Up));
        assert!(!second.players[0].confirm && second.players[0].dir.is_none());
    }

    #[test]
    fn swap_ab_swaps_menu_confirm_and_back() {
        let pads = handheld(|p| p.set(Button::B));
        let f = frame(&hold(&pads, Held::default(), true), &Held::default(), 1);
        assert!(f.ok && !f.back);
        let f = frame(&hold(&pads, Held::default(), false), &Held::default(), 1);
        assert!(!f.ok && f.back);
    }

    #[test]
    fn two_pads_each_drive_their_own_player() {
        let mut a = RawPad::default();
        a.set(Button::A);
        let mut b = RawPad::default();
        b.axes[0] = 1.0;
        let f = frame(&hold(&[a, b], Held::default(), false), &Held::default(), 2);
        assert!(f.players[0].confirm && !f.players[1].confirm);
        assert_eq!(f.players[1].dir, Some(Dir::Right));
        assert_eq!(f.players[0].dir, None);
    }
}
