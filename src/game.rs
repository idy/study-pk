//! The screens: stage select, hero select, VS intro, battle and results,
//! drawn on a 640×480 canvas.

use crate::gfx::{self, fade, rgb, rgba, Sfx, Sprite, Text, WHITE};
use crate::input::{Frame, PadMode};
use crate::rules::{self, Battle, Dir, Event, Outcome, COLS, MAX_HP, OPTIONS, STAGES};
use raylib_sys::{Color, Texture2D};
use std::path::Path;

pub const W: f32 = 640.0;
pub const H: f32 = 480.0;
const GROUND: f32 = 246.0;
const FIGHTER_X: [f32; 2] = [170.0, 470.0];
const FIGHTER_SCALE: f32 = 0.4;
pub const INTRO: f32 = 1.8;
const VS_TIME: f32 = 2.0;
const SHOT_TIME: f32 = 0.28;
const END_TIME: f32 = 2.2;
const GOLD: Color = rgb(255, 216, 77);
const INK: Color = rgb(12, 8, 30);
const P_COLOR: [Color; 2] = [rgb(62, 197, 255), rgb(255, 77, 106)];
const STAGE_TINT: [Color; 4] = [rgb(255, 255, 255), rgb(160, 190, 255), rgb(185, 255, 205), rgb(255, 225, 180)];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shot {
    Slash,
    Apple,
    Cannon,
    Wind,
    Paint,
    Ink,
}

pub struct Hero {
    pub id: &'static str,
    pub name: &'static str,
    pub tag: &'static str,
    pub skill: &'static str,
    pub quote: &'static str,
    pub color: Color,
    pub shot: Shot,
}

pub const HEROES: [Hero; 6] = [
    Hero { id: "caocao", name: "曹操", tag: "东汉 · 魏武帝", skill: "倚天剑气", quote: "说曹操，曹操到！", color: rgb(176, 107, 255), shot: Shot::Slash },
    Hero { id: "newton", name: "牛顿", tag: "英国 · 物理学家", skill: "万有引力苹果", quote: "这就是万有引力！", color: rgb(255, 77, 77), shot: Shot::Apple },
    Hero { id: "napoleon", name: "拿破仑", tag: "法国 · 皇帝", skill: "炮兵齐射", quote: "我的字典里没有“不可能”！", color: rgb(255, 176, 46), shot: Shot::Cannon },
    Hero { id: "mulan", name: "花木兰", tag: "北魏 · 女将军", skill: "红缨枪风", quote: "谁说女子不如男！", color: rgb(255, 58, 90), shot: Shot::Wind },
    Hero { id: "davinci", name: "达·芬奇", tag: "意大利 · 全能天才", skill: "颜料飞溅", quote: "简单是终极的复杂。", color: rgb(255, 216, 77), shot: Shot::Paint },
    Hero { id: "libai", name: "李白", tag: "唐 · 诗仙", skill: "青莲剑歌", quote: "天生我材必有用！", color: rgb(143, 211, 255), shot: Shot::Ink },
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pose {
    Idle,
    Attack,
    Special,
    Hit,
    Win,
    Ko,
}

const POSE_FILES: [&str; 5] = ["idle", "attack", "special", "hit", "win"];
const PREVIEW: [Pose; 7] = [Pose::Idle, Pose::Idle, Pose::Attack, Pose::Idle, Pose::Special, Pose::Idle, Pose::Win];

pub struct Assets {
    pub text: Text,
    pub heroes: Vec<Vec<Sprite>>,
    pub stages: Vec<(Texture2D, Color)>,
    pub counts: Vec<usize>,
    pub sfx: Sfx,
}

pub fn font_seed_sources() -> Vec<&'static str> {
    let mut sources = vec![include_str!("game.rs"), include_str!("rules.rs"), include_str!("capture.rs")];
    sources.extend(STAGES.iter().map(|s| s.bank));
    sources
}

impl Assets {
    pub fn load(dir: &Path) -> Assets {
        let text = Text::load(&font_seed_sources());
        let heroes = HEROES
            .iter()
            .map(|h| {
                POSE_FILES
                    .iter()
                    .map(|p| gfx::load_sprite(&dir.join("assets/fighters").join(h.id).join(format!("{p}.png"))))
                    .collect()
            })
            .collect();
        let stages = STAGES
            .iter()
            .enumerate()
            .map(|(k, s)| {
                let own = dir.join("assets/stages").join(format!("{}.png", s.id));
                if own.is_file() {
                    (gfx::load_texture(&own), WHITE)
                } else {
                    (gfx::load_texture(&dir.join("assets/stages/arena.png")), STAGE_TINT[k])
                }
            })
            .collect();
        let counts = (0..STAGES.len()).map(|k| rules::stage_bank(k).len()).collect();
        Assets { text, heroes, stages, counts, sfx: Sfx::load(dir) }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Stage,
    Select,
    Vs,
    Battle,
    Result,
}

struct ShotFx {
    from: usize,
    special: bool,
    age: f32,
    delay: f32,
    lane: f32,
    last: bool,
    damage: i32,
}

struct Popup {
    text: String,
    x: f32,
    y: f32,
    age: f32,
    color: Color,
    size: f32,
}

fn grid_move(i: usize, d: Dir, cols: usize, n: usize) -> usize {
    let rows = n.div_ceil(cols);
    let (r, c) = (i / cols, i % cols);
    let j = match d {
        Dir::Left => r * cols + (c + cols - 1) % cols,
        Dir::Right => r * cols + (c + 1) % cols,
        Dir::Up => (r + rows - 1) % rows * cols + c,
        Dir::Down => (r + 1) % rows * cols + c,
    };
    j.min(n - 1)
}

pub struct Game {
    pub screen: Screen,
    pub quit: bool,
    t: f32,
    stage: usize,
    pick: [usize; 2],
    ready: [bool; 2],
    ready_t: f32,
    battle: Option<Battle>,
    pose: [(Pose, f32); 2],
    ghost: [f32; 2],
    shots: Vec<ShotFx>,
    popups: Vec<Popup>,
    shake: f32,
    flash: [f32; 2],
    panel_shake: [f32; 2],
    cutin: Option<(usize, f32)>,
    paused: bool,
    ended: bool,
    end_t: f32,
    seed: u64,
    pads: PadMode,
}

impl Game {
    pub fn new(seed: u64) -> Game {
        Game {
            screen: Screen::Stage,
            quit: false,
            t: 0.0,
            stage: 0,
            pick: [0, 2],
            ready: [false; 2],
            ready_t: 0.0,
            battle: None,
            pose: [(Pose::Idle, 0.0); 2],
            ghost: [MAX_HP as f32; 2],
            shots: Vec::new(),
            popups: Vec::new(),
            shake: 0.0,
            flash: [0.0; 2],
            panel_shake: [0.0; 2],
            cutin: None,
            paused: false,
            ended: false,
            end_t: 0.0,
            seed,
            pads: PadMode::None,
        }
    }

    fn go(&mut self, s: Screen) {
        self.screen = s;
        self.t = 0.0;
    }

    /// Seconds since the current screen opened.
    pub fn time(&self) -> f32 {
        self.t
    }

    pub fn battle_mut(&mut self) -> Option<&mut Battle> {
        self.battle.as_mut()
    }

    fn hint(&self, single: &'static str, dual: &'static str, keys: &'static str) -> &'static str {
        match self.pads {
            PadMode::Single => single,
            PadMode::Dual => dual,
            PadMode::None => keys,
        }
    }

    fn start_vs(&mut self, a: &Assets) {
        self.go(Screen::Vs);
        a.sfx.play("vs");
    }

    fn start_battle(&mut self) {
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.battle = Some(Battle::new(rules::stage_bank(self.stage), self.seed));
        self.pose = [(Pose::Idle, 0.0); 2];
        self.ghost = [MAX_HP as f32; 2];
        self.shots.clear();
        self.popups.clear();
        self.cutin = None;
        self.paused = false;
        self.ended = false;
        self.end_t = 0.0;
        self.flash = [0.0; 2];
        self.shake = 0.0;
        self.go(Screen::Battle);
    }

    fn pose_of(&self, p: usize) -> Pose {
        let (pose, until) = self.pose[p];
        if self.t < until {
            pose
        } else {
            Pose::Idle
        }
    }

    pub fn update(&mut self, f: &Frame, dt: f32, a: &Assets) {
        self.pads = f.pads;
        self.t += dt;
        let any_confirm = f.players.iter().any(|p| p.confirm);
        let any_back = f.players.iter().any(|p| p.back);
        match self.screen {
            Screen::Stage => {
                if let Some(d) = f.dir {
                    self.stage = grid_move(self.stage, d, 2, STAGES.len());
                    a.sfx.play("move");
                }
                if f.ok || any_confirm {
                    self.ready = [false; 2];
                    self.go(Screen::Select);
                    a.sfx.play("confirm");
                } else if f.back || any_back {
                    self.quit = true;
                }
            }
            Screen::Select => self.update_select(f, dt, a),
            Screen::Vs => {
                if self.t >= VS_TIME {
                    self.start_battle();
                    a.sfx.play("start");
                }
            }
            Screen::Battle => self.update_battle(f, dt, a),
            Screen::Result => {
                if self.t > 0.4 {
                    if f.ok || any_confirm {
                        self.start_vs(a);
                    } else if f.back || any_back {
                        self.ready = [false; 2];
                        self.go(Screen::Select);
                    }
                }
            }
        }
        self.shake = (self.shake - dt).max(0.0);
        for v in self.flash.iter_mut().chain(self.panel_shake.iter_mut()) {
            *v = (*v - dt).max(0.0);
        }
        if let Some(b) = &self.battle {
            for p in 0..2 {
                self.ghost[p] = (self.ghost[p] - 45.0 * dt).max(b.hp[p] as f32);
            }
        }
        self.popups.retain_mut(|p| {
            p.age += dt;
            p.age < 0.9
        });
    }

    fn update_select(&mut self, f: &Frame, dt: f32, a: &Assets) {
        let mut backed = false;
        for p in 0..2 {
            let pi = f.players[p];
            if !self.ready[p] {
                if let Some(d) = pi.dir {
                    self.pick[p] = grid_move(self.pick[p], d, 3, HEROES.len());
                    a.sfx.play("move");
                }
                if pi.confirm {
                    self.ready[p] = true;
                    a.sfx.play("confirm");
                }
            }
            if pi.back {
                backed = true;
                if self.ready[p] {
                    self.ready[p] = false;
                } else if !self.ready[1 - p] {
                    self.go(Screen::Stage);
                    return;
                }
            }
        }
        if f.back && !backed {
            if self.ready.iter().any(|&r| r) {
                self.ready = [false; 2];
            } else {
                self.go(Screen::Stage);
                return;
            }
        }
        if self.ready == [true; 2] {
            self.ready_t += dt;
            if self.ready_t > 0.6 {
                self.ready_t = 0.0;
                self.start_vs(a);
            }
        } else {
            self.ready_t = 0.0;
        }
    }

    fn update_battle(&mut self, f: &Frame, dt: f32, a: &Assets) {
        if self.paused {
            self.t -= dt;
            if f.start || f.ok {
                self.paused = false;
            } else if f.back || f.players.iter().any(|p| p.back) {
                self.paused = false;
                self.ready = [false; 2];
                self.go(Screen::Select);
            }
            return;
        }
        if f.start && !self.ended {
            self.paused = true;
            return;
        }
        let mut events = Vec::new();
        if let Some(b) = self.battle.as_mut() {
            if self.t >= INTRO && b.outcome.is_none() {
                for (p, player) in f.players.iter().enumerate() {
                    if let Some(d) = player.dir {
                        b.steer(p, d);
                        a.sfx.play("move");
                    }
                    if player.confirm {
                        events.push(b.confirm(p));
                    }
                }
                b.tick(dt as f64);
            }
        }
        for e in events {
            match e {
                Event::Hit { attacker, damage, special } => self.on_hit(attacker, damage, special, a),
                Event::Wrong { player } => {
                    self.panel_shake[player] = 0.3;
                    a.sfx.play("wrong");
                }
                Event::Ignored => {}
            }
        }
        self.update_shots(dt, a);
        let outcome = self.battle.as_ref().and_then(|b| b.outcome);
        if let Some(o) = outcome {
            if !self.ended && self.shots.is_empty() {
                self.ended = true;
                self.end_t = 0.0;
                if let Outcome::Winner(w) = o {
                    self.pose[w] = (Pose::Win, f32::MAX);
                    self.pose[1 - w] = (Pose::Ko, f32::MAX);
                }
                a.sfx.play("ko");
            }
            if self.ended {
                self.end_t += dt;
                if self.end_t > END_TIME {
                    self.go(Screen::Result);
                }
            }
        }
    }

    fn on_hit(&mut self, p: usize, damage: i32, special: bool, a: &Assets) {
        self.pose[p] = if special { (Pose::Special, self.t + 0.9) } else { (Pose::Attack, self.t + 0.45) };
        let count = if special { 3 } else { 1 };
        for k in 0..count {
            self.shots.push(ShotFx {
                from: p,
                special,
                age: 0.0,
                delay: if special { 0.35 } else { 0.06 } + k as f32 * 0.12,
                lane: if special { (k as f32 - 1.0) * 22.0 } else { 0.0 },
                last: k + 1 == count,
                damage,
            });
        }
        if special {
            self.cutin = Some((p, self.t));
            a.sfx.play("special");
        } else {
            a.sfx.play("swing");
        }
    }

    fn update_shots(&mut self, dt: f32, a: &Assets) {
        let mut landed = Vec::new();
        for s in &mut self.shots {
            s.age += dt;
            if s.age >= s.delay + SHOT_TIME {
                landed.push((s.from, s.special, s.last, s.damage));
            }
        }
        self.shots.retain(|s| s.age < s.delay + SHOT_TIME);
        for (from, special, last, damage) in landed {
            let foe = 1 - from;
            self.flash[foe] = 0.25;
            if self.pose[foe].0 != Pose::Ko {
                self.pose[foe] = (Pose::Hit, self.t + 0.4);
            }
            a.sfx.play("hit");
            if special {
                self.shake = 0.3;
            }
            if last {
                self.popups.push(Popup {
                    text: if special { format!("-{damage} 必杀") } else { format!("-{damage}") },
                    x: FIGHTER_X[foe],
                    y: GROUND - 150.0,
                    age: 0.0,
                    color: if special { GOLD } else { WHITE },
                    size: if special { 34.0 } else { 30.0 },
                });
            }
        }
    }

    pub fn draw(&self, a: &Assets) {
        match self.screen {
            Screen::Stage => self.draw_stage(a),
            Screen::Select => self.draw_select(a),
            Screen::Vs => self.draw_vs(a),
            Screen::Battle => {
                self.draw_battle(a);
                if self.paused {
                    self.draw_pause(a);
                }
            }
            Screen::Result => {
                self.draw_battle(a);
                self.draw_result(a);
            }
        }
    }

    fn draw_stage(&self, a: &Assets) {
        let (bg, tint) = a.stages[self.stage];
        gfx::cover(bg, 0.0, 0.0, W, H, tint);
        gfx::fill(0.0, 0.0, W, H, rgba(8, 4, 24, 170));
        a.text.center_outlined("知识擂台", W / 2.0, 16.0, 56.0, GOLD, INK);
        a.text.center("STUDY PK · 选择对战场景", W / 2.0, 82.0, 18.0, rgb(255, 233, 176));
        for (k, s) in STAGES.iter().enumerate() {
            let (x, y, w, h) = (30.0 + (k % 2) as f32 * 300.0, 120.0 + (k / 2) as f32 * 148.0, 280.0, 130.0);
            let (tex, tint) = a.stages[k];
            gfx::cover(tex, x, y, w, h, tint);
            gfx::vgrad(x, y + 30.0, w, h - 30.0, rgba(0, 0, 0, 0), rgba(0, 0, 0, 230));
            let on = k == self.stage;
            gfx::frame(x, y, w, h, if on { 4.0 } else { 2.0 }, if on { GOLD } else { rgba(255, 255, 255, 90) });
            a.text.outlined(s.name_zh, x + 14.0, y + h - 66.0, 30.0, if on { GOLD } else { WHITE }, INK);
            a.text.right(s.name_en, x + w - 12.0, y + 8.0, 15.0, rgba(255, 255, 255, 200));
            a.text.draw(s.subject_zh, x + 14.0, y + h - 28.0, 18.0, rgb(230, 222, 255));
            a.text.right(&format!("{} 题", a.counts[k]), x + w - 12.0, y + h - 28.0, 16.0, rgb(200, 190, 240));
        }
        let hint = self.hint(
            "十字键 选择场景　A 确认　B 退出",
            "摇杆/十字键 选择场景　A 确认　B 退出",
            "WASD/方向键 选择场景　Enter/Space 确认　Backspace/J 退出",
        );
        a.text.center(hint, W / 2.0, 446.0, 16.0, rgb(221, 213, 255));
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_hero(&self, a: &Assets, k: usize, pose: Pose, x: f32, y: f32, scale: f32, flip: bool, flash: f32) {
        let dir = if flip { -1.0 } else { 1.0 };
        let t = self.t;
        let (idx, dx, dy, rot) = match pose {
            Pose::Idle => (0, 0.0, (t * 4.0).sin() * 1.5, 0.0),
            Pose::Attack => (1, 22.0, 0.0, 0.0),
            Pose::Special => (2, 12.0, 0.0, 0.0),
            Pose::Hit => (3, -16.0, 0.0, 0.0),
            Pose::Win => (4, 0.0, -(t * 6.0).sin().abs() * 8.0, 0.0),
            Pose::Ko => (3, -30.0, 0.0, -84.0),
        };
        let s = &a.heroes[k][idx];
        let k_scale = scale / FIGHTER_SCALE;
        gfx::ellipse(x, y, 42.0 * k_scale, 7.0 * k_scale, rgba(0, 0, 0, 110));
        let x = x + dx * dir * k_scale;
        let mut fy = y + dy;
        if pose == Pose::Ko {
            fy -= s.ax * scale * 0.85;
        }
        let rot = rot * dir;
        let tint = if pose == Pose::Ko { rgb(150, 150, 175) } else { WHITE };
        if pose == Pose::Special {
            let glow = fade(HEROES[k].color, 0.55);
            gfx::additive(|| gfx::sprite(s, x, fy + 4.0, scale * 1.03, flip, rot, glow));
        }
        gfx::sprite(s, x, fy, scale, flip, rot, tint);
        if flash > 0.0 {
            let c = fade(WHITE, flash / 0.25);
            gfx::additive(|| gfx::sprite(s, x, fy, scale, flip, rot, c));
        }
    }

    fn draw_select(&self, a: &Assets) {
        let (bg, tint) = a.stages[self.stage];
        gfx::cover(bg, 0.0, 0.0, W, H, tint);
        gfx::fill(0.0, 0.0, W, H, rgba(8, 4, 24, 205));
        gfx::hgrad(0.0, 0.0, 210.0, H, fade(P_COLOR[0], 0.3), rgba(0, 0, 0, 0));
        gfx::hgrad(430.0, 0.0, 210.0, H, rgba(0, 0, 0, 0), fade(P_COLOR[1], 0.3));
        let s = &STAGES[self.stage];
        a.text.center_outlined("选择角色", W / 2.0, 12.0, 34.0, GOLD, INK);
        a.text.center(&format!("场景：{} · {}", s.name_zh, s.subject_zh), W / 2.0, 56.0, 16.0, rgb(230, 222, 255));
        for p in 0..2 {
            let k = self.pick[p];
            let x = if p == 0 { 105.0 } else { 535.0 };
            let pose = if self.ready[p] { Pose::Win } else { PREVIEW[(self.t / 0.85) as usize % PREVIEW.len()] };
            self.draw_hero(a, k, pose, x, 330.0, 0.5, p == 1, 0.0);
            let h = &HEROES[k];
            a.text.center_outlined(h.name, x, 342.0, 34.0, GOLD, INK);
            a.text.center(h.tag, x, 382.0, 15.0, rgb(230, 222, 255));
            a.text.center(&format!("必杀技：{}", h.skill), x, 402.0, 15.0, GOLD);
            let (label, c) = if self.ready[p] { ("READY!", rgb(125, 255, 154)) } else { ("选择中…", rgb(216, 208, 255)) };
            gfx::fill(x - 50.0, 74.0, 100.0, 24.0, fade(P_COLOR[p], 0.85));
            a.text.center(&format!("{}P", p + 1), x, 76.0, 20.0, INK);
            a.text.center(label, x, 102.0, 18.0, c);
        }
        for (k, h) in HEROES.iter().enumerate() {
            let (x, y, w, hh) = (207.0 + (k % 3) as f32 * 78.0, 112.0 + (k / 3) as f32 * 116.0, 70.0, 104.0);
            gfx::fill(x, y, w, hh, rgb(28, 19, 56));
            gfx::portrait(&a.heroes[k][0], x, y, w, hh - 20.0, false);
            gfx::fill(x, y + hh - 22.0, w, 22.0, rgba(0, 0, 0, 210));
            a.text.center(h.name, x + w / 2.0, y + hh - 20.0, 16.0, WHITE);
            let (c1, c2) = (self.pick[0] == k, self.pick[1] == k);
            if !c1 && !c2 {
                gfx::frame(x, y, w, hh, 1.0, rgba(255, 255, 255, 60));
            }
            if c1 {
                gfx::frame(x - 3.0, y - 3.0, w + 6.0, hh + 6.0, 3.0, P_COLOR[0]);
                gfx::fill(x - 3.0, y - 15.0, 24.0, 14.0, P_COLOR[0]);
                a.text.draw("1P", x, y - 15.0, 13.0, INK);
            }
            if c2 {
                gfx::frame(x - 7.0, y - 7.0, w + 14.0, hh + 14.0, 3.0, P_COLOR[1]);
                gfx::fill(x + w - 21.0, y - 19.0, 24.0, 14.0, P_COLOR[1]);
                a.text.draw("2P", x + w - 18.0, y - 19.0, 13.0, INK);
            }
        }
        let (l1, l2) = match self.pads {
            PadMode::Single => ("1P：左摇杆/十字键 选择，L1 确认", "2P：右摇杆 选择，R1 确认　B 返回"),
            PadMode::Dual => ("各自用摇杆或十字键选择", "A 确认　B 取消"),
            PadMode::None => ("1P：WASD/方向键 选择，Q 确认", "2P：R/F/U/I 选择，E 确认　Backspace/J 返回"),
        };
        a.text.center(l1, W / 2.0, 428.0, 15.0, rgb(221, 213, 255));
        a.text.center(l2, W / 2.0, 450.0, 15.0, rgb(221, 213, 255));
    }

    fn draw_vs(&self, a: &Assets) {
        let slide = (1.0 - (self.t / 0.3).min(1.0)) * 320.0;
        gfx::fill(0.0, 0.0, W, H, rgb(0, 0, 0));
        gfx::hgrad(-slide, 0.0, 320.0, H, rgb(11, 58, 106), rgb(0, 0, 0));
        gfx::hgrad(320.0 + slide, 0.0, 320.0, H, rgb(0, 0, 0), rgb(106, 11, 34));
        let s = &STAGES[self.stage];
        a.text.center(&format!("{} · {}", s.name_zh, s.subject_zh), W / 2.0, 18.0, 18.0, rgb(255, 233, 176));
        for p in 0..2 {
            let k = self.pick[p];
            let x = if p == 0 { 165.0 - slide } else { 475.0 + slide };
            self.draw_hero(a, k, Pose::Win, x, 398.0, 0.62, p == 1, 0.0);
            a.text.center_outlined(HEROES[k].name, x, 404.0, 40.0, GOLD, INK);
            a.text.center(HEROES[k].tag, x, 452.0, 15.0, rgb(230, 222, 255));
        }
        if self.t > 0.25 {
            let pop = 1.0 + (1.0 - ((self.t - 0.25) / 0.2).min(1.0)) * 1.2;
            a.text.center_outlined("VS", W / 2.0, 190.0 - 48.0 * pop, 96.0 * pop, GOLD, INK);
        }
    }

    fn draw_battle(&self, a: &Assets) {
        let Some(b) = self.battle.as_ref() else { return };
        let sx = if self.shake > 0.0 { (self.t * 80.0).sin() * 6.0 * self.shake / 0.3 } else { 0.0 };
        let (bg, tint) = a.stages[self.stage];
        gfx::cover(bg, sx - 8.0, 0.0, W + 16.0, 252.0, tint);
        for p in 0..2 {
            self.draw_hero(a, self.pick[p], self.pose_of(p), FIGHTER_X[p] + sx, GROUND, FIGHTER_SCALE, p == 1, self.flash[p]);
        }
        self.draw_shots();
        for pp in &self.popups {
            let k = pp.age / 0.9;
            let alpha = 1.0 - k * k;
            a.text.center_outlined(&pp.text, pp.x, pp.y - k * 50.0, pp.size, fade(pp.color, alpha), fade(rgb(90, 10, 20), alpha));
        }
        self.draw_hud(a, b);
        self.draw_question(a, b);
        if self.screen == Screen::Battle && !self.ended && self.t < INTRO {
            let (txt, local) = if self.t < 0.9 { ("准备！", self.t) } else { ("开战！", self.t - 0.9) };
            let pop = 1.0 + (1.0 - (local / 0.18).min(1.0)) * 0.8;
            a.text.center_outlined(txt, W / 2.0, 120.0 - 32.0 * pop, 64.0 * pop, GOLD, INK);
        }
        if let Some((p, t0)) = self.cutin {
            let k = self.t - t0;
            if (0.0..0.8).contains(&k) {
                let h = &HEROES[self.pick[p]];
                let alpha = if k > 0.6 { (0.8 - k) / 0.2 } else { 1.0 };
                let band = (k / 0.12).min(1.0);
                gfx::fill(0.0, 130.0 - 28.0 * band, W, 56.0 * band, fade(h.color, 0.85 * alpha));
                gfx::fill(0.0, 130.0 - 28.0 * band, W, 3.0, fade(WHITE, alpha));
                gfx::fill(0.0, 127.0 + 28.0 * band, W, 3.0, fade(WHITE, alpha));
                let slide = (1.0 - (k / 0.18).min(1.0)) * 420.0 * if p == 0 { -1.0 } else { 1.0 };
                a.text.center_outlined(&format!("{} · {}！", h.name, h.skill), W / 2.0 + slide, 112.0, 36.0, fade(WHITE, alpha), fade(INK, alpha));
            }
        }
        if self.ended && self.screen == Screen::Battle {
            let txt = match b.outcome {
                Some(Outcome::Draw) => "平局",
                _ if b.time_left <= 0.0 => "时间到",
                _ => "K.O.",
            };
            let pop = 1.0 + (1.0 - (self.end_t / 0.2).min(1.0)) * 1.2;
            a.text.center_outlined(txt, W / 2.0, 124.0 - 40.0 * pop, 80.0 * pop, GOLD, INK);
        }
    }

    fn draw_shots(&self) {
        for s in &self.shots {
            let k = (s.age - s.delay) / SHOT_TIME;
            if k < 0.0 {
                continue;
            }
            let h = &HEROES[self.pick[s.from]];
            let dir = if s.from == 0 { 1.0 } else { -1.0 };
            let (x0, x1) = (FIGHTER_X[s.from] + dir * 60.0, FIGHTER_X[1 - s.from] - dir * 12.0);
            let x = x0 + (x1 - x0) * k;
            let y = GROUND - 82.0 + s.lane;
            let r = if s.special { 15.0 } else { 11.0 };
            let c = h.color;
            let (a0, a1) = if dir > 0.0 { (-70.0, 70.0) } else { (110.0, 250.0) };
            match h.shot {
                Shot::Slash | Shot::Wind | Shot::Ink => {
                    let edge = if h.shot == Shot::Ink { rgb(27, 36, 64) } else { c };
                    gfx::additive(|| gfx::ring(x, y, r * 1.2, r * 2.6, a0, a1, fade(c, 0.45)));
                    gfx::ring(x, y, r * 1.7, r * 2.2, a0, a1, edge);
                    gfx::ring(x, y, r * 1.95, r * 2.05, a0, a1, WHITE);
                    if h.shot == Shot::Wind {
                        for t in 1..4 {
                            gfx::line(x - dir * (20.0 + t as f32 * 14.0), y - 10.0 + t as f32 * 6.0, x - dir * (40.0 + t as f32 * 14.0), y - 10.0 + t as f32 * 6.0, 2.0, fade(WHITE, 0.7));
                        }
                    }
                }
                Shot::Apple => {
                    gfx::additive(|| gfx::circle(x - dir * 10.0, y, r * 1.6, fade(rgb(255, 120, 40), 0.5)));
                    gfx::circle(x, y, r, rgb(200, 20, 30));
                    gfx::circle(x - r * 0.35, y - r * 0.35, r * 0.3, rgb(255, 200, 200));
                    gfx::circle(x + 2.0, y - r - 3.0, r * 0.35, rgb(79, 194, 58));
                }
                Shot::Cannon => {
                    for t in 1..5 {
                        gfx::circle(x - dir * t as f32 * 9.0, y, r * (1.0 - t as f32 * 0.15), fade(rgb(255, 150, 40), 0.7 - t as f32 * 0.12));
                    }
                    gfx::circle(x, y, r, rgb(30, 30, 34));
                    gfx::circle(x - r * 0.3, y - r * 0.3, r * 0.3, rgb(120, 120, 130));
                }
                Shot::Paint => {
                    let colors = [rgb(255, 58, 106), rgb(255, 216, 77), rgb(58, 209, 255), rgb(122, 77, 255)];
                    for (t, col) in colors.iter().enumerate() {
                        let ang = s.age * 14.0 + t as f32 * 1.57;
                        gfx::circle(x + ang.cos() * r * 0.7, y + ang.sin() * r * 0.7, r * 0.75, *col);
                    }
                }
            }
        }
    }

    fn draw_hud(&self, a: &Assets, b: &Battle) {
        gfx::vgrad(0.0, 0.0, W, 58.0, rgba(0, 0, 0, 170), rgba(0, 0, 0, 0));
        for p in 0..2 {
            let left = p == 0;
            let k = self.pick[p];
            let ax = if left { 6.0 } else { W - 46.0 };
            gfx::fill(ax, 6.0, 40.0, 40.0, rgb(18, 12, 38));
            gfx::portrait(&a.heroes[k][0], ax, 6.0, 40.0, 40.0, !left);
            gfx::frame(ax, 6.0, 40.0, 40.0, 2.0, P_COLOR[p]);
            let (bx, bw) = if left { (52.0, 236.0) } else { (W - 52.0 - 236.0, 236.0) };
            gfx::fill(bx, 8.0, bw, 16.0, rgb(58, 0, 16));
            let fw = bw * b.hp[p] as f32 / MAX_HP as f32;
            let gw = bw * self.ghost[p] / MAX_HP as f32;
            let low = b.hp[p] * 10 <= MAX_HP * 3;
            let (top, bottom) = if low { (rgb(255, 176, 160), rgb(200, 40, 10)) } else { (rgb(255, 246, 160), rgb(232, 154, 0)) };
            if left {
                gfx::fill(bx, 8.0, gw, 16.0, rgb(255, 60, 60));
                gfx::vgrad(bx, 8.0, fw, 16.0, top, bottom);
            } else {
                gfx::fill(bx + bw - gw, 8.0, gw, 16.0, rgb(255, 60, 60));
                gfx::vgrad(bx + bw - fw, 8.0, fw, 16.0, top, bottom);
            }
            gfx::frame(bx, 8.0, bw, 16.0, 2.0, WHITE);
            let name = HEROES[k].name;
            let combo = b.combo[p];
            let pips = combo % rules::COMBO_FOR_SPECIAL;
            let label = if combo >= 2 { format!("{name}  {combo} 连击") } else { name.to_string() };
            if left {
                a.text.outlined(&label, bx, 27.0, 17.0, WHITE, INK);
            } else {
                a.text.outlined(&label, bx + bw - a.text.width(&label, 17.0), 27.0, 17.0, WHITE, INK);
            }
            for n in 0..rules::COMBO_FOR_SPECIAL {
                let px = if left { bx + bw - 14.0 - n as f32 * 16.0 } else { bx + n as f32 * 16.0 };
                gfx::fill(px, 29.0, 12.0, 6.0, if n < pips { GOLD } else { rgba(0, 0, 0, 150) });
            }
            if b.locked(p) {
                let lw = 80.0 * b.lock_left(p) as f32;
                let lx = if left { bx + 90.0 } else { bx + bw - 170.0 };
                a.text.draw("冷却", lx, 38.0, 13.0, rgb(255, 176, 184));
                gfx::fill(lx + 30.0, 43.0, lw, 5.0, rgb(255, 122, 138));
            }
        }
        gfx::fill(296.0, 4.0, 48.0, 40.0, INK);
        gfx::frame(296.0, 4.0, 48.0, 40.0, 2.0, WHITE);
        a.text.center(&format!("{}", b.time_left.ceil() as i32), W / 2.0, 9.0, 30.0, GOLD);
    }

    fn cell(i: usize) -> (f32, f32, f32, f32) {
        (12.0 + (i % COLS) as f32 * 209.0, 312.0 + (i / COLS) as f32 * 84.0, 198.0, 76.0)
    }

    fn draw_question(&self, a: &Assets, b: &Battle) {
        gfx::fill(0.0, 250.0, W, 230.0, rgb(16, 10, 40));
        gfx::fill(0.0, 250.0, W, 3.0, GOLD);
        gfx::fill(10.0, 260.0, 620.0, 44.0, rgba(255, 255, 255, 18));
        gfx::frame(10.0, 260.0, 620.0, 44.0, 2.0, fade(GOLD, 0.6));
        let prompt = &b.round.prompt;
        let live = self.screen == Screen::Battle && self.t >= INTRO;
        if live || self.screen == Screen::Result {
            let preferred = if prompt.is_ascii() { 34.0 } else { 24.0 };
            a.text.in_box(prompt, gfx::rect(18.0, 263.0, 604.0, 38.0), &[preferred, 19.0, 16.0], WHITE);
        } else {
            a.text.center("准备好你的摇杆……", W / 2.0, 270.0, 24.0, rgb(200, 190, 240));
        }
        let resolved = b.resolving.is_some() || self.ended;
        for i in 0..OPTIONS {
            let (x, y, w, h) = Self::cell(i);
            let missed = [b.missed[0][i], b.missed[1][i]];
            let mut bg = rgb(42, 33, 96);
            if resolved && i == b.round.correct {
                bg = rgb(47, 174, 92);
            } else if missed[0] && missed[1] {
                bg = rgb(60, 40, 64);
            }
            gfx::fill(x, y, w, h, bg);
            gfx::frame(x, y, w, h, 2.0, rgba(255, 255, 255, 40));
            if !live && self.screen != Screen::Result {
                continue;
            }
            let opt = &b.round.options[i];
            let c = if missed[0] && missed[1] { rgb(150, 140, 170) } else { WHITE };
            let padding = if missed.contains(&true) { 24.0 } else { 10.0 };
            a.text.in_box(opt, gfx::rect(x + padding, y + 22.0, w - 2.0 * padding, h - 28.0), &[22.0, 18.0, 16.0], c);
            for p in 0..2 {
                if missed[p] {
                    let mx = if p == 0 { x + 10.0 } else { x + w - 22.0 };
                    gfx::line(mx, y + h - 20.0, mx + 12.0, y + h - 8.0, 3.0, P_COLOR[p]);
                    gfx::line(mx + 12.0, y + h - 20.0, mx, y + h - 8.0, 3.0, P_COLOR[p]);
                }
            }
        }
        if !live {
            return;
        }
        for p in 0..2 {
            let (x, y, w, h) = Self::cell(b.cursor[p]);
            let jitter = if self.panel_shake[p] > 0.0 { (self.t * 80.0).sin() * 4.0 } else { 0.0 };
            let locked = b.locked(p);
            let col = if locked { fade(P_COLOR[p], 0.45) } else { P_COLOR[p] };
            let inset = if p == 0 { -3.0 } else { 2.0 };
            gfx::frame(x + inset + jitter, y + inset, w - 2.0 * inset, h - 2.0 * inset, 4.0, col);
            let tag = match self.pads {
                PadMode::Single => ["1P · L1", "2P · R1"][p],
                PadMode::Dual => ["1P · A", "2P · A"][p],
                PadMode::None => ["1P · Q", "2P · E"][p],
            };
            let label = if locked { if p == 0 { "1P 冷却" } else { "2P 冷却" } } else { tag };
            let tw = a.text.width(label, 13.0) + 10.0;
            let tx = if p == 0 { x + 4.0 } else { x + w - tw - 4.0 };
            gfx::fill(tx + jitter, y + 5.0, tw, 16.0, col);
            a.text.draw(label, tx + 5.0 + jitter, y + 6.0, 13.0, INK);
        }
    }

    fn draw_result(&self, a: &Assets) {
        let Some(b) = self.battle.as_ref() else { return };
        gfx::fill(0.0, 250.0, W, 230.0, rgba(7, 4, 26, 245));
        gfx::fill(0.0, 250.0, W, 3.0, GOLD);
        let (title, quote) = match b.outcome {
            Some(Outcome::Winner(w)) => {
                let h = &HEROES[self.pick[w]];
                (format!("{}P {} 胜利！", w + 1, h.name), h.quote)
            }
            _ => ("平局！".to_string(), "不分胜负，再来一局！"),
        };
        a.text.center_outlined(&title, W / 2.0, 258.0, 40.0, GOLD, INK);
        a.text.center(&format!("「{quote}」"), W / 2.0, 304.0, 18.0, WHITE);
        let cols = [250.0, 390.0];
        for p in 0..2 {
            gfx::fill(cols[p] - 18.0, 332.0, 36.0, 18.0, P_COLOR[p]);
            a.text.center(&format!("{}P", p + 1), cols[p], 332.0, 16.0, INK);
        }
        let rate = |p: usize| {
            let s = b.stats[p];
            let n = s.correct + s.wrong;
            (s.correct * 100).checked_div(n).unwrap_or(0)
        };
        let rows: [(&str, [String; 2]); 4] = [
            ("答对", [b.stats[0].correct.to_string(), b.stats[1].correct.to_string()]),
            ("答错", [b.stats[0].wrong.to_string(), b.stats[1].wrong.to_string()]),
            ("正确率", [format!("{}%", rate(0)), format!("{}%", rate(1))]),
            ("最高连击", [b.stats[0].best_combo.to_string(), b.stats[1].best_combo.to_string()]),
        ];
        for (r, (label, vals)) in rows.iter().enumerate() {
            let y = 356.0 + r as f32 * 21.0;
            a.text.right(label, 200.0, y, 16.0, rgb(189, 180, 238));
            for p in 0..2 {
                a.text.center(&vals[p], cols[p], y, 16.0, WHITE);
            }
        }
        let hint = self.hint("A 再来一局　B 重新选择", "A 再来一局　B 重新选择", "Enter/Space/K 再来一局　Backspace/J 重新选择");
        a.text.center(hint, W / 2.0, 454.0, 16.0, rgb(217, 210, 255));
    }

    fn draw_pause(&self, a: &Assets) {
        gfx::fill(0.0, 0.0, W, H, rgba(0, 0, 0, 190));
        a.text.center_outlined("暂停", W / 2.0, 170.0, 56.0, GOLD, INK);
        let hint = self.hint("Start 继续　B 返回选角", "Start 继续　B 返回选角", "P 继续　Backspace/J 返回选角");
        a.text.center(hint, W / 2.0, 250.0, 18.0, WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grids_wrap_and_stay_in_range() {
        assert_eq!(grid_move(0, Dir::Left, 3, 6), 2);
        assert_eq!(grid_move(5, Dir::Down, 3, 6), 2);
        assert_eq!(grid_move(1, Dir::Down, 2, 4), 3);
        assert_eq!(grid_move(3, Dir::Right, 2, 4), 2);
    }

    #[test]
    fn every_hero_has_frames_on_disk() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        for h in &HEROES {
            for p in POSE_FILES {
                let f = root.join("assets/fighters").join(h.id).join(format!("{p}.png"));
                assert!(f.is_file(), "missing {}", f.display());
            }
        }
    }

    #[test]
    fn font_seed_covers_all_ui_and_question_glyphs() {
        let mut fonts = rayui::platform::fonts::Fonts::new(font_seed_sources());
        for hero in &HEROES {
            for s in [hero.name, hero.tag, hero.skill, hero.quote] {
                assert!(!fonts.ensure(s), "unseeded glyph in hero text: {s}");
            }
        }
        for (idx, stage) in STAGES.iter().enumerate() {
            for s in [stage.name_zh, stage.name_en, stage.subject_zh, stage.subject_en] {
                assert!(!fonts.ensure(s), "unseeded glyph in stage text: {s}");
            }
            for q in rules::stage_bank(idx) {
                assert!(!fonts.ensure(&q.prompt), "unseeded glyph in prompt: {}", q.prompt);
                assert!(!fonts.ensure(&q.answer), "unseeded glyph in answer: {}", q.answer);
                for w in &q.wrongs {
                    assert!(!fonts.ensure(w), "unseeded glyph in option: {w}");
                }
            }
        }
        for ui in [
            "知识擂台",
            "STUDY PK · 选择对战场景",
            "选择角色",
            "READY!",
            "选择中…",
            "准备好你的摇杆……",
            "冷却",
            "1P 冷却",
            "2P 冷却",
            "平局！",
            "不分胜负，再来一局！",
            "暂停",
            "答对",
            "答错",
            "正确率",
            "最高连击",
            "必杀",
            "「」",
        ] {
            assert!(!fonts.ensure(ui), "unseeded glyph in UI string: {ui}");
        }
    }
}
