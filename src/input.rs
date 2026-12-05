//! Controls for two players on one screen, read through `gizlet-device-input`
//! from the keyboard, raylib's gamepads and, on Gizlet OS (`gizlet-os`), the
//! handheld's own evdev devices.
//!
//! `gizlet-device-input` applies the player's `GIZLET_INPUT_CONFIG` mapping (or
//! defaults), Gizlet OS's `GIZLET_SWAP_AB` setting, stick dead zones and
//! reserved-key exclusion (`Escape`, `Tab`, `F1`–`F12`, modifiers).
//!
//! - One handheld / single controller (or keyboard only): 1P steers with the
//!   D-pad or left stick and confirms with L1; 2P steers with the right stick
//!   (or Y/X horizontally when keyboard right-stick left/right are unbound) and
//!   confirms with R1. A confirms, B goes back and Start pauses.
//! - Two gamepads: each player uses their own pad's D-pad or left stick, with
//!   A, L1 or R1 to confirm and B to go back.

use crate::rules::Dir;
use gizlet_device_input::{Button, InputConfig, Mapped, Pad, Raw, BUTTONS};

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

fn dpad(m: &Mapped) -> [bool; 4] {
    [m.down(Button::Up), m.down(Button::Down), m.down(Button::Left), m.down(Button::Right)]
}

/// 2P directions on a single device or keyboard: the right stick in all four
/// directions, plus Y (left) and X (right) so 2P can cross the 2×3 grids on
/// default desktop keyboard bindings where right-stick left/right are unbound.
fn right_dirs(m: &Mapped) -> [bool; 4] {
    let mut d = stick(m.sticks[1].0, m.sticks[1].1);
    or(&mut d, [false, false, m.down(Button::Y), m.down(Button::X)]);
    d
}

fn or(into: &mut [bool; 4], from: [bool; 4]) {
    for (a, b) in into.iter_mut().zip(from) {
        *a |= b;
    }
}

/// The first direction held now that was not held before, or tapped between polls.
fn edge(now: [bool; 4], before: [bool; 4], tap: [bool; 4]) -> Option<Dir> {
    (0..4).find(|&k| (now[k] && !before[k]) || tap[k]).map(|k| DIRS[k])
}

fn hold(config: &InputConfig, raw: &Raw) -> Held {
    let mut h = Held::default();
    if raw.pads.len() < 2 {
        let m = config.resolve(raw);
        h.ok = m.down(Button::A);
        h.menu_back = m.down(Button::B);
        h.start = m.down(Button::Start);
        or(&mut h.dirs[0], dpad(&m));
        or(&mut h.dirs[0], stick(m.sticks[0].0, m.sticks[0].1));
        or(&mut h.dirs[1], right_dirs(&m));
        h.confirm[0] = m.down(Button::L1);
        h.confirm[1] = m.down(Button::R1);
    } else {
        let kb = config.resolve(&Raw { keys: raw.keys, pads: Vec::new() });
        h.ok = kb.down(Button::A);
        h.menu_back = kb.down(Button::B);
        h.start = kb.down(Button::Start);
        or(&mut h.dirs[0], dpad(&kb));
        or(&mut h.dirs[0], stick(kb.sticks[0].0, kb.sticks[0].1));
        or(&mut h.dirs[1], right_dirs(&kb));
        h.confirm[0] = kb.down(Button::L1);
        h.confirm[1] = kb.down(Button::R1);
        for (p, &pad) in raw.pads.iter().take(2).enumerate() {
            let m = config.resolve(&Raw { keys: 0, pads: vec![pad] });
            h.ok |= m.down(Button::A);
            h.menu_back |= m.down(Button::B);
            h.start |= m.down(Button::Start);
            or(&mut h.dirs[p], dpad(&m));
            or(&mut h.dirs[p], stick(m.sticks[0].0, m.sticks[0].1));
            h.confirm[p] |= m.down(Button::A) || m.down(Button::L1) || m.down(Button::R1);
            h.back[p] |= m.down(Button::B);
        }
    }
    let (a, b) = (h.dirs[0], h.dirs[1]);
    or(&mut h.dirs[2], a);
    or(&mut h.dirs[2], b);
    h
}

fn tap_held(taps: &[bool; BUTTONS], pad_count: usize) -> Held {
    let on = |b: Button| taps[b as usize];
    let mut h = Held { ok: on(Button::A), menu_back: on(Button::B), start: on(Button::Start), ..Held::default() };
    if pad_count == 1 {
        h.dirs[0] = [on(Button::Up), on(Button::Down), on(Button::Left), on(Button::Right)];
        h.dirs[1] = [false, false, on(Button::Y), on(Button::X)];
        let (a, b) = (h.dirs[0], h.dirs[1]);
        or(&mut h.dirs[2], a);
        or(&mut h.dirs[2], b);
        h.confirm[0] = on(Button::L1);
        h.confirm[1] = on(Button::R1);
    }
    h
}

fn frame(h: &Held, prev: &Held, tap: &Held, pads: usize) -> Frame {
    let rise = |now: bool, before: bool, tapped: bool| (now && !before) || tapped;
    let mut f = Frame {
        dir: edge(h.dirs[2], prev.dirs[2], tap.dirs[2]),
        ok: rise(h.ok, prev.ok, tap.ok),
        back: rise(h.menu_back, prev.menu_back, tap.menu_back),
        start: rise(h.start, prev.start, tap.start),
        pads: match pads {
            0 => PadMode::None,
            1 => PadMode::Single,
            _ => PadMode::Dual,
        },
        ..Frame::default()
    };
    for p in 0..2 {
        f.players[p] = Player {
            dir: edge(h.dirs[p], prev.dirs[p], tap.dirs[p]),
            confirm: rise(h.confirm[p], prev.confirm[p], tap.confirm[p]),
            back: rise(h.back[p], prev.back[p], tap.back[p]),
        };
    }
    f
}

pub struct Input {
    config: InputConfig,
    prev: Held,
    #[cfg(all(target_os = "linux", feature = "gizlet-os"))]
    evdev: gizlet_device_input::evdev::Evdev,
}

impl Default for Input {
    fn default() -> Input {
        Input::new()
    }
}

impl Input {
    pub fn new() -> Input {
        Input::with_config(InputConfig::load())
    }

    pub fn with_config(config: InputConfig) -> Input {
        Input {
            config,
            prev: Held::default(),
            #[cfg(all(target_os = "linux", feature = "gizlet-os"))]
            evdev: gizlet_device_input::evdev::Evdev::default(),
        }
    }

    pub fn poll(&mut self) -> Frame {
        let keys = gizlet_device_input::raylib::keys();
        let (pads, presses) = self.read_pads();
        self.update(&Raw { keys, pads }, &presses)
    }

    fn update(&mut self, raw: &Raw, pad_presses: &Pad) -> Frame {
        let held = hold(&self.config, raw);
        let taps = self.config.resolve_presses(pad_presses);
        let tap = tap_held(&taps, raw.pads.len());
        let f = frame(&held, &self.prev, &tap, raw.pads.len());
        self.prev = held;
        f
    }

    fn read_pads(&mut self) -> (Vec<Pad>, Pad) {
        #[cfg(all(target_os = "linux", feature = "gizlet-os"))]
        {
            let time = unsafe { raylib_sys::GetTime() };
            let reading = self.evdev.poll(time);
            if self.evdev.has_gamepad() {
                return (reading.pads, reading.presses);
            }
        }
        let pads = gizlet_device_input::raylib::pads().into_iter().map(|(_, pad)| pad).collect();
        (pads, Pad::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gizlet_device_input::position_index;

    fn set_pos(pad: &mut Pad, name: &str) {
        pad.buttons[position_index(name).unwrap()] = true;
    }

    fn handheld(f: impl FnOnce(&mut Pad)) -> Raw {
        let mut pad = Pad::default();
        f(&mut pad);
        Raw { keys: 0, pads: vec![pad] }
    }

    fn keys(names: &[&str]) -> Raw {
        let mut raw = Raw::default();
        for name in names {
            raw.set_key(name);
        }
        raw
    }

    #[test]
    fn sticks_need_a_firm_push() {
        assert_eq!(stick(0.3, -0.2), [false; 4]);
        assert_eq!(stick(0.9, 0.2), [false, false, false, true]);
        assert_eq!(stick(-0.1, -0.8), [true, false, false, false]);
    }

    #[test]
    fn one_handheld_splits_left_and_right_between_players() {
        let mut input = Input::with_config(InputConfig::default());
        let raw = handheld(|p| {
            p.axes[0] = -1.0;
            p.axes[3] = 1.0;
            set_pos(p, "right_shoulder");
        });
        let f = input.update(&raw, &Pad::default());
        assert_eq!(f.players[0].dir, Some(Dir::Left));
        assert_eq!(f.players[1].dir, Some(Dir::Down));
        assert!(!f.players[0].confirm);
        assert!(f.players[1].confirm);
        assert_eq!(f.pads, PadMode::Single);
    }

    #[test]
    fn presses_only_count_on_the_first_frame() {
        let mut input = Input::with_config(InputConfig::default());
        let raw = handheld(|p| {
            set_pos(p, "left_shoulder");
            set_pos(p, "dpad_up");
        });
        let first = input.update(&raw, &Pad::default());
        let second = input.update(&raw, &Pad::default());
        assert!(first.players[0].confirm && first.players[0].dir == Some(Dir::Up));
        assert!(!second.players[0].confirm && second.players[0].dir.is_none());
    }

    #[test]
    fn swap_ab_swaps_menu_confirm_and_back_unless_from_file() {
        let raw = handheld(|p| set_pos(p, "south"));

        let mut swapped = InputConfig::default();
        swapped.swap_ab(true);
        let mut input = Input::with_config(swapped);
        let f = input.update(&raw, &Pad::default());
        assert!(f.ok && !f.back);

        let mut normal = InputConfig::default();
        normal.swap_ab(false);
        let mut input = Input::with_config(normal);
        let f = input.update(&raw, &Pad::default());
        assert!(!f.ok && f.back);

        let mut from_file = InputConfig::parse(r#"{"version":1}"#).unwrap();
        from_file.swap_ab(true);
        let mut input = Input::with_config(from_file);
        let f = input.update(&raw, &Pad::default());
        assert!(!f.ok && f.back, "file config decides A/B without GIZLET_SWAP_AB override");
    }

    #[test]
    fn two_pads_each_drive_their_own_player() {
        let mut a = Pad::default();
        set_pos(&mut a, "east");
        let mut b = Pad::default();
        b.axes[0] = 1.0;
        let mut input = Input::with_config(InputConfig::default());
        let f = input.update(&Raw { keys: 0, pads: vec![a, b] }, &Pad::default());
        assert!(f.players[0].confirm && !f.players[1].confirm);
        assert_eq!(f.players[1].dir, Some(Dir::Right));
        assert_eq!(f.players[0].dir, None);
        assert_eq!(f.pads, PadMode::Dual);
    }

    #[test]
    fn default_keyboard_drives_both_players_and_ignores_reserved_keys() {
        let mut input = Input::with_config(InputConfig::default());
        let f = input.update(&keys(&["Escape", "Tab", "F1", "ControlLeft"]), &Pad::default());
        assert!(f.dir.is_none() && !f.ok && !f.back && !f.start);
        assert!(f.players.iter().all(|p| p.dir.is_none() && !p.confirm && !p.back));

        let f = input.update(&keys(&["KeyW", "KeyQ", "KeyI", "KeyE", "KeyP"]), &Pad::default());
        assert_eq!(f.players[0].dir, Some(Dir::Up));
        assert!(f.players[0].confirm);
        assert_eq!(f.players[1].dir, Some(Dir::Right));
        assert!(f.players[1].confirm);
        assert!(f.start);
        assert_eq!(f.pads, PadMode::None);

        let mut input = Input::with_config(InputConfig::default());
        let f = input.update(&keys(&["KeyR", "Space", "Backspace"]), &Pad::default());
        assert_eq!(f.players[1].dir, Some(Dir::Up));
        assert!(f.ok && f.back);

        let mut input = Input::with_config(InputConfig::default());
        let f = input.update(&keys(&["KeyF", "KeyU"]), &Pad::default());
        assert_eq!(f.players[1].dir, Some(Dir::Down));
        let f = input.update(&keys(&["KeyU"]), &Pad::default());
        assert_eq!(f.players[1].dir, None, "KeyU was already held");
    }

    #[test]
    fn custom_input_config_rebinds_keys_without_default_leaking() {
        let config = InputConfig::parse(
            r#"{
                "version": 1,
                "keyboard": {
                    "a": ["Space", "Enter"],
                    "b": ["Backspace", "KeyJ", "KeyK"],
                    "right_stick_left": ["KeyH"],
                    "right_stick_right": ["KeyL"]
                }
            }"#,
        )
        .unwrap();
        let mut input = Input::with_config(config);
        let f = input.update(&keys(&["KeyK"]), &Pad::default());
        assert!(!f.ok && f.back, "KeyK moved from A to B");

        let f = input.update(&keys(&["Enter", "KeyH"]), &Pad::default());
        assert!(f.ok && !f.back);
        assert_eq!(f.players[1].dir, Some(Dir::Left));

        let f = input.update(&keys(&["KeyL"]), &Pad::default());
        assert_eq!(f.players[1].dir, Some(Dir::Right));
    }

    #[test]
    fn deadzone_filters_light_stick_push_and_keeps_full_push() {
        let config = InputConfig::parse(r#"{"version":1,"sticks":{"left":{"deadzone":0.5}}}"#).unwrap();
        let mut input = Input::with_config(config);
        let light = handheld(|p| p.axes[0] = 0.45);
        assert_eq!(input.update(&light, &Pad::default()).players[0].dir, None);
        let full = handheld(|p| p.axes[0] = 1.0);
        assert_eq!(input.update(&full, &Pad::default()).players[0].dir, Some(Dir::Right));
    }

    #[test]
    fn evdev_tap_between_polls_registers_once() {
        let mut input = Input::with_config(InputConfig::default());
        let idle = handheld(|_| {});
        let mut presses = Pad::default();
        set_pos(&mut presses, "left_shoulder");
        set_pos(&mut presses, "dpad_down");
        let first = input.update(&idle, &presses);
        let second = input.update(&idle, &Pad::default());
        assert!(first.players[0].confirm && first.players[0].dir == Some(Dir::Down));
        assert!(!second.players[0].confirm && second.players[0].dir.is_none());
    }
}
