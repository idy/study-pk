//! The screens: stage select, hero select, VS intro, battle and results,
//! laid out dynamically from the current screen or window size.

use crate::gfx::{self, fade, rgb, rgba, Sfx, Sprite, Text, WHITE};
use crate::input::{Frame, PadMode};
use crate::rules::{self, Battle, Dir, Event, Outcome, COLS, MAX_HP, OPTIONS, STAGES};
use raylib_sys::{Color, Texture2D};
use std::path::Path;

const BASE_W: f32 = 640.0;
const BASE_H: f32 = 480.0;
const FIGHTER_SCALE: f32 = 0.4;
pub const INTRO: f32 = 1.8;
const VS_TIME: f32 = 2.0;
const SHOT_TIME: f32 = 0.28;
const END_TIME: f32 = 2.2;
const GOLD: Color = rgb(255, 216, 77);
const INK: Color = rgb(12, 8, 30);
const P_COLOR: [Color; 2] = [rgb(62, 197, 255), rgb(255, 77, 106)];
const STAGE_TINT: [Color; 4] = [rgb(255, 255, 255), rgb(160, 190, 255), rgb(185, 255, 205), rgb(255, 225, 180)];

#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn right(self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(self) -> f32 {
        self.y + self.h
    }
}

/// Per-frame geometry derived from the real display or window dimensions so
/// 640×480 (R36S), 1024×768 (R36MAX2), 1:1 handhelds and wide desktop windows
/// all fill the screen crisply without stretching or letterboxing.
#[derive(Clone, Debug)]
pub struct Layout {
    pub w: f32,
    pub h: f32,
    /// Uniform UI scale unit: 1.0 at 640×480, 1.6 at 1024×768, 1.5 at 1280×720.
    pub u: f32,
    /// Extra top padding on screens taller than 4:3 (0 on 4:3 and wider).
    pub extra_top: f32,
    // Stage select
    pub stage_cards: [Rect; 4],
    // Hero select
    pub select_top: f32,
    pub select_hero_x: [f32; 2],
    pub select_cards: [Rect; 6],
    // Battle arena & HUD
    pub split_y: f32,
    pub ground_y: f32,
    pub fighter_x: [f32; 2],
    pub hud_avatar: [Rect; 2],
    pub hud_hp: [Rect; 2],
    pub hud_timer: Rect,
    // Battle question panel
    pub prompt: Rect,
    pub cells: [Rect; OPTIONS],
}

impl Layout {
    pub fn new(w: f32, h: f32) -> Layout {
        let w = w.max(1.0);
        let h = h.max(1.0);
        let u = (w / BASE_W).min(h / BASE_H);
        let extra_top = ((h - BASE_H * u) * 0.15).max(0.0);

        // Stage select: 2×2 card grid, expanding horizontally on wide screens
        // up to a comfortable max width so 3:1 stage art breathes naturally.
        let st_gap_x = 20.0 * u;
        let st_gap_y = 18.0 * u;
        let st_grid_w = (w - 60.0 * u).min(800.0 * u);
        let st_card_w = (st_grid_w - st_gap_x) / 2.0;
        let st_grid_x = (w - st_grid_w) / 2.0;
        let st_band_top = 116.0 * u + extra_top;
        let st_band_bot = h - 50.0 * u;
        let st_band_h = (st_band_bot - st_band_top).max(100.0 * u);
        let st_max_h = (st_band_h - st_gap_y) / 2.0;
        let st_card_h = st_max_h.min(st_card_w * 0.50).min(148.0 * u);
        let st_total_h = 2.0 * st_card_h + st_gap_y;
        let st_grid_y = st_band_top + ((st_band_h - st_total_h) * 0.5).max(0.0);
        let stage_cards = std::array::from_fn(|k| Rect {
            x: st_grid_x + (k % 2) as f32 * (st_card_w + st_gap_x),
            y: st_grid_y + (k / 2) as f32 * (st_card_h + st_gap_y),
            w: st_card_w,
            h: st_card_h,
        });

        // Hero select: centered 3×2 portrait grid flanked by 1P/2P full-body previews.
        let sel_body_top = 74.0 * u + extra_top;
        let sel_body_bot = h - 58.0 * u;
        let sel_body_h = (sel_body_bot - sel_body_top).max(1.0);
        let select_top = sel_body_top + ((sel_body_h - 348.0 * u) * 0.5).max(0.0);
        let sel_stage_w = w.min(840.0 * u);
        let sel_stage_x = (w - sel_stage_w) / 2.0;
        let sel_extra_w = (sel_stage_w - BASE_W * u).max(0.0);
        let sel_card_w = (70.0 * u + sel_extra_w * 0.14).min(92.0 * u);
        let sel_gap_x = 8.0 * u + (sel_extra_w * 0.03).min(6.0 * u);
        let sel_grid_w = 3.0 * sel_card_w + 2.0 * sel_gap_x;
        let sel_grid_x = (w - sel_grid_w) / 2.0;
        let sel_card_h = (sel_card_w * (104.0 / 70.0)).min(126.0 * u);
        let sel_gap_y = 14.0 * u + (sel_extra_w * 0.02).min(6.0 * u);
        let sel_grid_h = 2.0 * sel_card_h + sel_gap_y;
        let sel_grid_y = (select_top + 148.0 * u - sel_grid_h / 2.0).max(select_top + 24.0 * u);
        let sel_side_w = (sel_stage_w - sel_grid_w) / 2.0;
        let select_hero_x = [sel_stage_x + sel_side_w / 2.0, sel_stage_x + sel_stage_w - sel_side_w / 2.0];
        let select_cards = std::array::from_fn(|k| Rect {
            x: sel_grid_x + (k % 3) as f32 * (sel_card_w + sel_gap_x),
            y: sel_grid_y + (k / 3) as f32 * (sel_card_h + sel_gap_y),
            w: sel_card_w,
            h: sel_card_h,
        });

        // Battle: upper fighting arena + lower question/answer panel.
        let panel_h = (h * (230.0 / BASE_H)).clamp(230.0 * u, 280.0 * u).min(h * 0.52);
        let split_y = h - panel_h;
        let ground_y = split_y - 4.0 * u;
        let fighter_dx = (w * (150.0 / BASE_W)).min(205.0 * u);
        let fighter_x = [w / 2.0 - fighter_dx, w / 2.0 + fighter_dx];

        // Battle HUD: spans up to 920u centered so bars stay readable on ultrawide monitors.
        let hud_w = w.min(920.0 * u);
        let hud_x = (w - hud_w) / 2.0;
        let hud_m = 6.0 * u;
        let av = 40.0 * u;
        let tw = 48.0 * u;
        let th = 40.0 * u;
        let hud_timer = Rect { x: w / 2.0 - tw / 2.0, y: 4.0 * u, w: tw, h: th };
        let hud_avatar = [
            Rect { x: hud_x + hud_m, y: 6.0 * u, w: av, h: av },
            Rect { x: hud_x + hud_w - hud_m - av, y: 6.0 * u, w: av, h: av },
        ];
        let left_bx = hud_avatar[0].right() + 6.0 * u;
        let bw = (hud_timer.x - 8.0 * u - left_bx).max(40.0 * u);
        let right_bx = hud_timer.right() + 8.0 * u;
        let hud_hp = [
            Rect { x: left_bx, y: 8.0 * u, w: bw, h: 16.0 * u },
            Rect { x: right_bx, y: 8.0 * u, w: bw, h: 16.0 * u },
        ];

        // Question box and 2×3 answer grid.
        let q_w = w.min(920.0 * u);
        let q_x = (w - q_w) / 2.0;
        let prompt_h = (panel_h * (44.0 / 230.0)).clamp(44.0 * u, 58.0 * u);
        let prompt = Rect { x: q_x + 10.0 * u, y: split_y + 10.0 * u, w: q_w - 20.0 * u, h: prompt_h };
        let grid_pad_x = 12.0 * u;
        let col_gap = 11.0 * u;
        let row_gap = 8.0 * u;
        let grid_top = prompt.bottom() + 8.0 * u;
        let grid_bot = h - 8.0 * u;
        let cell_w = (q_w - 2.0 * grid_pad_x - (COLS as f32 - 1.0) * col_gap) / COLS as f32;
        let cell_h = ((grid_bot - grid_top - row_gap) / 2.0).max(20.0 * u);
        let cells = std::array::from_fn(|i| Rect {
            x: q_x + grid_pad_x + (i % COLS) as f32 * (cell_w + col_gap),
            y: grid_top + (i / COLS) as f32 * (cell_h + row_gap),
            w: cell_w,
            h: cell_h,
        });

        Layout {
            w,
            h,
            u,
            extra_top,
            stage_cards,
            select_top,
            select_hero_x,
            select_cards,
            split_y,
            ground_y,
            fighter_x,
            hud_avatar,
            hud_hp,
            hud_timer,
            prompt,
            cells,
        }
    }
}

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
    foe: usize,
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
                lane: if special { k as f32 - 1.0 } else { 0.0 },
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
                    foe,
                    age: 0.0,
                    color: if special { GOLD } else { WHITE },
                    size: if special { 34.0 } else { 30.0 },
                });
            }
        }
    }

    pub fn draw(&self, a: &Assets, l: &Layout) {
        match self.screen {
            Screen::Stage => self.draw_stage(a, l),
            Screen::Select => self.draw_select(a, l),
            Screen::Vs => self.draw_vs(a, l),
            Screen::Battle => {
                self.draw_battle(a, l);
                if self.paused {
                    self.draw_pause(a, l);
                }
            }
            Screen::Result => {
                self.draw_battle(a, l);
                self.draw_result(a, l);
            }
        }
    }

    fn draw_stage(&self, a: &Assets, l: &Layout) {
        let u = l.u;
        let (bg, tint) = a.stages[self.stage];
        gfx::cover(bg, 0.0, 0.0, l.w, l.h, tint);
        gfx::fill(0.0, 0.0, l.w, l.h, rgba(8, 4, 24, 170));
        a.text.center_outlined("知识擂台", l.w / 2.0, 16.0 * u + l.extra_top, 56.0 * u, GOLD, INK);
        a.text.center("STUDY PK · 选择对战场景", l.w / 2.0, 82.0 * u + l.extra_top, 18.0 * u, rgb(255, 233, 176));
        for (k, s) in STAGES.iter().enumerate() {
            let c = l.stage_cards[k];
            let (tex, tint) = a.stages[k];
            gfx::cover(tex, c.x, c.y, c.w, c.h, tint);
            gfx::vgrad(c.x, c.y + c.h * 0.23, c.w, c.h * 0.77, rgba(0, 0, 0, 0), rgba(0, 0, 0, 230));
            let on = k == self.stage;
            gfx::frame(
                c.x,
                c.y,
                c.w,
                c.h,
                (if on { 4.0 } else { 2.0 }) * u,
                if on { GOLD } else { rgba(255, 255, 255, 90) },
            );
            a.text.outlined(s.name_zh, c.x + 14.0 * u, c.bottom() - 66.0 * u, 30.0 * u, if on { GOLD } else { WHITE }, INK);
            a.text.right(s.name_en, c.right() - 12.0 * u, c.y + 8.0 * u, 15.0 * u, rgba(255, 255, 255, 200));
            a.text.draw(s.subject_zh, c.x + 14.0 * u, c.bottom() - 28.0 * u, 18.0 * u, rgb(230, 222, 255));
            a.text.right(&format!("{} 题", a.counts[k]), c.right() - 12.0 * u, c.bottom() - 28.0 * u, 16.0 * u, rgb(200, 190, 240));
        }
        let hint = self.hint(
            "十字键 选择场景　A 确认　B 退出",
            "摇杆/十字键 选择场景　A 确认　B 退出",
            "WASD/方向键 选择场景　Enter/Space 确认　Backspace/J 退出",
        );
        a.text.center_fit(hint, l.w / 2.0, l.h - 34.0 * u, l.w - 24.0 * u, 16.0 * u, rgb(221, 213, 255));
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
        let mut fy = y + dy * k_scale;
        if pose == Pose::Ko {
            fy -= s.ax * scale * 0.85;
        }
        let rot = rot * dir;
        let tint = if pose == Pose::Ko { rgb(150, 150, 175) } else { WHITE };
        if pose == Pose::Special {
            let glow = fade(HEROES[k].color, 0.55);
            gfx::additive(|| gfx::sprite(s, x, fy + 4.0 * k_scale, scale * 1.03, flip, rot, glow));
        }
        gfx::sprite(s, x, fy, scale, flip, rot, tint);
        if flash > 0.0 {
            let c = fade(WHITE, flash / 0.25);
            gfx::additive(|| gfx::sprite(s, x, fy, scale, flip, rot, c));
        }
    }

    fn draw_select(&self, a: &Assets, l: &Layout) {
        let u = l.u;
        let (bg, tint) = a.stages[self.stage];
        gfx::cover(bg, 0.0, 0.0, l.w, l.h, tint);
        gfx::fill(0.0, 0.0, l.w, l.h, rgba(8, 4, 24, 205));
        let glow_w = l.w * 0.33;
        gfx::hgrad(0.0, 0.0, glow_w, l.h, fade(P_COLOR[0], 0.3), rgba(0, 0, 0, 0));
        gfx::hgrad(l.w - glow_w, 0.0, glow_w, l.h, rgba(0, 0, 0, 0), fade(P_COLOR[1], 0.3));
        let s = &STAGES[self.stage];
        a.text.center_outlined("选择角色", l.w / 2.0, 12.0 * u + l.extra_top, 34.0 * u, GOLD, INK);
        a.text.center(&format!("场景：{} · {}", s.name_zh, s.subject_zh), l.w / 2.0, 56.0 * u + l.extra_top, 16.0 * u, rgb(230, 222, 255));
        let top = l.select_top;
        for p in 0..2 {
            let k = self.pick[p];
            let x = l.select_hero_x[p];
            let pose = if self.ready[p] { Pose::Win } else { PREVIEW[(self.t / 0.85) as usize % PREVIEW.len()] };
            self.draw_hero(a, k, pose, x, top + 256.0 * u, 0.5 * u, p == 1, 0.0);
            let h = &HEROES[k];
            a.text.center_outlined(h.name, x, top + 268.0 * u, 34.0 * u, GOLD, INK);
            a.text.center(h.tag, x, top + 308.0 * u, 15.0 * u, rgb(230, 222, 255));
            a.text.center(&format!("必杀技：{}", h.skill), x, top + 328.0 * u, 15.0 * u, GOLD);
            let (label, c) = if self.ready[p] { ("READY!", rgb(125, 255, 154)) } else { ("选择中…", rgb(216, 208, 255)) };
            gfx::fill(x - 50.0 * u, top, 100.0 * u, 24.0 * u, fade(P_COLOR[p], 0.85));
            a.text.center(&format!("{}P", p + 1), x, top + 2.0 * u, 20.0 * u, INK);
            a.text.center(label, x, top + 28.0 * u, 18.0 * u, c);
        }
        let badge_size = 13.0 * u;
        let badge_h = 14.0 * u;
        for (k, h) in HEROES.iter().enumerate() {
            let c = l.select_cards[k];
            gfx::fill(c.x, c.y, c.w, c.h, rgb(28, 19, 56));
            gfx::portrait(&a.heroes[k][0], c.x, c.y, c.w, c.h - 20.0 * u, false);
            gfx::fill(c.x, c.bottom() - 22.0 * u, c.w, 22.0 * u, rgba(0, 0, 0, 210));
            a.text.center(h.name, c.x + c.w / 2.0, c.bottom() - 20.0 * u, 16.0 * u, WHITE);
            let (c1, c2) = (self.pick[0] == k, self.pick[1] == k);
            if !c1 && !c2 {
                gfx::frame(c.x, c.y, c.w, c.h, 1.0 * u, rgba(255, 255, 255, 60));
            }
            if c1 {
                let o = 3.0 * u;
                let bw = a.text.width("1P", badge_size) + 8.0 * u;
                gfx::frame(c.x - o, c.y - o, c.w + 2.0 * o, c.h + 2.0 * o, 3.0 * u, P_COLOR[0]);
                gfx::fill(c.x - o, c.y - o - badge_h + 2.0 * u, bw, badge_h, P_COLOR[0]);
                a.text.center("1P", c.x - o + bw / 2.0, c.y - o - badge_h + 2.0 * u, badge_size, INK);
            }
            if c2 {
                let o = 7.0 * u;
                let bw = a.text.width("2P", badge_size) + 8.0 * u;
                gfx::frame(c.x - o, c.y - o, c.w + 2.0 * o, c.h + 2.0 * o, 3.0 * u, P_COLOR[1]);
                gfx::fill(c.right() + o - bw, c.y - o - badge_h + 2.0 * u, bw, badge_h, P_COLOR[1]);
                a.text.center("2P", c.right() + o - bw / 2.0, c.y - o - badge_h + 2.0 * u, badge_size, INK);
            }
        }
        let (l1, l2) = match self.pads {
            PadMode::Single => ("1P：左摇杆/十字键 选择，L1 确认", "2P：右摇杆 选择，R1 确认　B 返回"),
            PadMode::Dual => ("各自用摇杆或十字键选择", "A 确认　B 取消"),
            PadMode::None => ("1P：WASD/方向键 选择，Q 确认", "2P：R/F/U/I 选择，E 确认　Backspace/J 返回"),
        };
        a.text.center_fit(l1, l.w / 2.0, l.h - 52.0 * u, l.w - 24.0 * u, 15.0 * u, rgb(221, 213, 255));
        a.text.center_fit(l2, l.w / 2.0, l.h - 30.0 * u, l.w - 24.0 * u, 15.0 * u, rgb(221, 213, 255));
    }

    fn draw_vs(&self, a: &Assets, l: &Layout) {
        let u = l.u;
        let half_w = l.w / 2.0;
        let slide = (1.0 - (self.t / 0.3).min(1.0)) * half_w;
        gfx::fill(0.0, 0.0, l.w, l.h, rgb(0, 0, 0));
        gfx::hgrad(-slide, 0.0, half_w, l.h, rgb(11, 58, 106), rgb(0, 0, 0));
        gfx::hgrad(half_w + slide, 0.0, half_w, l.h, rgb(0, 0, 0), rgb(106, 11, 34));
        let s = &STAGES[self.stage];
        a.text.center(&format!("{} · {}", s.name_zh, s.subject_zh), half_w, 18.0 * u + l.extra_top, 18.0 * u, rgb(255, 233, 176));
        let dx = (l.w * 0.245).min(210.0 * u);
        let feet_y = l.h * 0.5 + 158.0 * u;
        for p in 0..2 {
            let k = self.pick[p];
            let x = if p == 0 { half_w - dx - slide } else { half_w + dx + slide };
            self.draw_hero(a, k, Pose::Win, x, feet_y, 0.62 * u, p == 1, 0.0);
            a.text.center_outlined(HEROES[k].name, x, feet_y + 6.0 * u, 40.0 * u, GOLD, INK);
            a.text.center(HEROES[k].tag, x, feet_y + 54.0 * u, 15.0 * u, rgb(230, 222, 255));
        }
        if self.t > 0.25 {
            let pop = 1.0 + (1.0 - ((self.t - 0.25) / 0.2).min(1.0)) * 1.2;
            a.text.center_outlined("VS", half_w, l.h * 0.40 - 48.0 * u * pop, 96.0 * u * pop, GOLD, INK);
        }
    }

    fn draw_battle(&self, a: &Assets, l: &Layout) {
        let Some(b) = self.battle.as_ref() else { return };
        let u = l.u;
        let sx = if self.shake > 0.0 { (self.t * 80.0).sin() * 6.0 * u * self.shake / 0.3 } else { 0.0 };
        let (bg, tint) = a.stages[self.stage];
        gfx::cover(bg, sx - 8.0 * u, 0.0, l.w + 16.0 * u, l.split_y + 2.0 * u, tint);
        for p in 0..2 {
            self.draw_hero(a, self.pick[p], self.pose_of(p), l.fighter_x[p] + sx, l.ground_y, FIGHTER_SCALE * u, p == 1, self.flash[p]);
        }
        self.draw_shots(l);
        for pp in &self.popups {
            let k = pp.age / 0.9;
            let alpha = 1.0 - k * k;
            let x = l.fighter_x[pp.foe];
            let y = l.ground_y - (150.0 + k * 50.0) * u;
            a.text.center_outlined(&pp.text, x, y, pp.size * u, fade(pp.color, alpha), fade(rgb(90, 10, 20), alpha));
        }
        self.draw_hud(a, b, l);
        self.draw_question(a, b, l);
        let arena_cy = l.split_y * 0.5;
        if self.screen == Screen::Battle && !self.ended && self.t < INTRO {
            let (txt, local) = if self.t < 0.9 { ("准备！", self.t) } else { ("开战！", self.t - 0.9) };
            let pop = 1.0 + (1.0 - (local / 0.18).min(1.0)) * 0.8;
            a.text.center_outlined(txt, l.w / 2.0, arena_cy - 5.0 * u - 32.0 * u * pop, 64.0 * u * pop, GOLD, INK);
        }
        if let Some((p, t0)) = self.cutin {
            let k = self.t - t0;
            if (0.0..0.8).contains(&k) {
                let h = &HEROES[self.pick[p]];
                let alpha = if k > 0.6 { (0.8 - k) / 0.2 } else { 1.0 };
                let band = (k / 0.12).min(1.0);
                let cy = arena_cy + 5.0 * u;
                let half_band = 28.0 * u * band;
                let border = 3.0 * u;
                gfx::fill(0.0, cy - half_band, l.w, 2.0 * half_band, fade(h.color, 0.85 * alpha));
                gfx::fill(0.0, cy - half_band, l.w, border, fade(WHITE, alpha));
                gfx::fill(0.0, cy + half_band - border, l.w, border, fade(WHITE, alpha));
                let slide = (1.0 - (k / 0.18).min(1.0)) * (l.w * 0.65) * if p == 0 { -1.0 } else { 1.0 };
                a.text.center_outlined(
                    &format!("{} · {}！", h.name, h.skill),
                    l.w / 2.0 + slide,
                    cy - 18.0 * u,
                    36.0 * u,
                    fade(WHITE, alpha),
                    fade(INK, alpha),
                );
            }
        }
        if self.ended && self.screen == Screen::Battle {
            let txt = match b.outcome {
                Some(Outcome::Draw) => "平局",
                _ if b.time_left <= 0.0 => "时间到",
                _ => "K.O.",
            };
            let pop = 1.0 + (1.0 - (self.end_t / 0.2).min(1.0)) * 1.2;
            a.text.center_outlined(txt, l.w / 2.0, arena_cy - 1.0 * u - 40.0 * u * pop, 80.0 * u * pop, GOLD, INK);
        }
    }

    fn draw_shots(&self, l: &Layout) {
        let u = l.u;
        for s in &self.shots {
            let k = (s.age - s.delay) / SHOT_TIME;
            if k < 0.0 {
                continue;
            }
            let h = &HEROES[self.pick[s.from]];
            let dir = if s.from == 0 { 1.0 } else { -1.0 };
            let (x0, x1) = (l.fighter_x[s.from] + dir * 60.0 * u, l.fighter_x[1 - s.from] - dir * 12.0 * u);
            let x = x0 + (x1 - x0) * k;
            let y = l.ground_y - 82.0 * u + s.lane * 22.0 * u;
            let r = (if s.special { 15.0 } else { 11.0 }) * u;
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
                            let tf = t as f32;
                            gfx::line(
                                x - dir * (20.0 + tf * 14.0) * u,
                                y + (-10.0 + tf * 6.0) * u,
                                x - dir * (40.0 + tf * 14.0) * u,
                                y + (-10.0 + tf * 6.0) * u,
                                2.0 * u,
                                fade(WHITE, 0.7),
                            );
                        }
                    }
                }
                Shot::Apple => {
                    gfx::additive(|| gfx::circle(x - dir * 10.0 * u, y, r * 1.6, fade(rgb(255, 120, 40), 0.5)));
                    gfx::circle(x, y, r, rgb(200, 20, 30));
                    gfx::circle(x - r * 0.35, y - r * 0.35, r * 0.3, rgb(255, 200, 200));
                    gfx::circle(x + 2.0 * u, y - r - 3.0 * u, r * 0.35, rgb(79, 194, 58));
                }
                Shot::Cannon => {
                    for t in 1..5 {
                        let tf = t as f32;
                        gfx::circle(
                            x - dir * tf * 9.0 * u,
                            y,
                            r * (1.0 - tf * 0.15),
                            fade(rgb(255, 150, 40), 0.7 - tf * 0.12),
                        );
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

    fn draw_hud(&self, a: &Assets, b: &Battle, l: &Layout) {
        let u = l.u;
        gfx::vgrad(0.0, 0.0, l.w, 58.0 * u, rgba(0, 0, 0, 170), rgba(0, 0, 0, 0));
        for p in 0..2 {
            let left = p == 0;
            let k = self.pick[p];
            let av = l.hud_avatar[p];
            gfx::fill(av.x, av.y, av.w, av.h, rgb(18, 12, 38));
            gfx::portrait(&a.heroes[k][0], av.x, av.y, av.w, av.h, !left);
            gfx::frame(av.x, av.y, av.w, av.h, 2.0 * u, P_COLOR[p]);
            let bar = l.hud_hp[p];
            gfx::fill(bar.x, bar.y, bar.w, bar.h, rgb(58, 0, 16));
            let fw = bar.w * b.hp[p] as f32 / MAX_HP as f32;
            let gw = bar.w * self.ghost[p] / MAX_HP as f32;
            let low = b.hp[p] * 10 <= MAX_HP * 3;
            let (top, bottom) = if low { (rgb(255, 176, 160), rgb(200, 40, 10)) } else { (rgb(255, 246, 160), rgb(232, 154, 0)) };
            if left {
                gfx::fill(bar.x, bar.y, gw, bar.h, rgb(255, 60, 60));
                gfx::vgrad(bar.x, bar.y, fw, bar.h, top, bottom);
            } else {
                gfx::fill(bar.right() - gw, bar.y, gw, bar.h, rgb(255, 60, 60));
                gfx::vgrad(bar.right() - fw, bar.y, fw, bar.h, top, bottom);
            }
            gfx::frame(bar.x, bar.y, bar.w, bar.h, 2.0 * u, WHITE);
            let name = HEROES[k].name;
            let combo = b.combo[p];
            let pips = combo % rules::COMBO_FOR_SPECIAL;
            let label = if combo >= 2 { format!("{name}  {combo} 连击") } else { name.to_string() };
            let name_size = 17.0 * u;
            if left {
                a.text.outlined(&label, bar.x, 27.0 * u, name_size, WHITE, INK);
            } else {
                a.text.outlined(&label, bar.right() - a.text.width(&label, name_size), 27.0 * u, name_size, WHITE, INK);
            }
            for n in 0..rules::COMBO_FOR_SPECIAL {
                let px = if left { bar.right() - (14.0 + n as f32 * 16.0) * u } else { bar.x + n as f32 * 16.0 * u };
                gfx::fill(px, 29.0 * u, 12.0 * u, 6.0 * u, if n < pips { GOLD } else { rgba(0, 0, 0, 150) });
            }
            if b.locked(p) {
                let lw = 80.0 * u * b.lock_left(p) as f32;
                let lx = if left { bar.x + 90.0 * u } else { bar.right() - 170.0 * u };
                a.text.draw("冷却", lx, 38.0 * u, 13.0 * u, rgb(255, 176, 184));
                gfx::fill(lx + 30.0 * u, 43.0 * u, lw, 5.0 * u, rgb(255, 122, 138));
            }
        }
        let tbox = l.hud_timer;
        gfx::fill(tbox.x, tbox.y, tbox.w, tbox.h, INK);
        gfx::frame(tbox.x, tbox.y, tbox.w, tbox.h, 2.0 * u, WHITE);
        a.text.center(&format!("{}", b.time_left.ceil() as i32), l.w / 2.0, tbox.y + 5.0 * u, 30.0 * u, GOLD);
    }

    fn draw_question(&self, a: &Assets, b: &Battle, l: &Layout) {
        let u = l.u;
        gfx::fill(0.0, l.split_y, l.w, l.h - l.split_y, rgb(16, 10, 40));
        gfx::fill(0.0, l.split_y, l.w, 3.0 * u, GOLD);
        let pr = l.prompt;
        gfx::fill(pr.x, pr.y, pr.w, pr.h, rgba(255, 255, 255, 18));
        gfx::frame(pr.x, pr.y, pr.w, pr.h, 2.0 * u, fade(GOLD, 0.6));
        let prompt = &b.round.prompt;
        let live = self.screen == Screen::Battle && self.t >= INTRO;
        if live || self.screen == Screen::Result {
            let preferred = if prompt.is_ascii() { 34.0 } else { 24.0 };
            a.text.in_box(
                prompt,
                gfx::rect(pr.x + 8.0 * u, pr.y + 3.0 * u, pr.w - 16.0 * u, pr.h - 6.0 * u),
                &[preferred * u, 19.0 * u, 16.0 * u, 13.0 * u],
                WHITE,
            );
        } else {
            a.text.in_box(
                "准备好你的摇杆……",
                gfx::rect(pr.x + 8.0 * u, pr.y + 3.0 * u, pr.w - 16.0 * u, pr.h - 6.0 * u),
                &[24.0 * u, 18.0 * u],
                rgb(200, 190, 240),
            );
        }
        let resolved = b.resolving.is_some() || self.ended;
        for i in 0..OPTIONS {
            let c = l.cells[i];
            let missed = [b.missed[0][i], b.missed[1][i]];
            let mut bg = rgb(42, 33, 96);
            if resolved && i == b.round.correct {
                bg = rgb(47, 174, 92);
            } else if missed[0] && missed[1] {
                bg = rgb(60, 40, 64);
            }
            gfx::fill(c.x, c.y, c.w, c.h, bg);
            gfx::frame(c.x, c.y, c.w, c.h, 2.0 * u, rgba(255, 255, 255, 40));
            if !live && self.screen != Screen::Result {
                continue;
            }
            let opt = &b.round.options[i];
            let col = if missed[0] && missed[1] { rgb(150, 140, 170) } else { WHITE };
            let padding = (if missed.contains(&true) { 24.0 } else { 10.0 }) * u;
            a.text.in_box(
                opt,
                gfx::rect(c.x + padding, c.y + 22.0 * u, c.w - 2.0 * padding, c.h - 28.0 * u),
                &[22.0 * u, 18.0 * u, 16.0 * u, 13.0 * u],
                col,
            );
            for p in 0..2 {
                if missed[p] {
                    let mx = if p == 0 { c.x + 10.0 * u } else { c.right() - 22.0 * u };
                    gfx::line(mx, c.bottom() - 20.0 * u, mx + 12.0 * u, c.bottom() - 8.0 * u, 3.0 * u, P_COLOR[p]);
                    gfx::line(mx + 12.0 * u, c.bottom() - 20.0 * u, mx, c.bottom() - 8.0 * u, 3.0 * u, P_COLOR[p]);
                }
            }
        }
        if !live {
            return;
        }
        let tag_size = 13.0 * u;
        for p in 0..2 {
            let c = l.cells[b.cursor[p]];
            let jitter = if self.panel_shake[p] > 0.0 { (self.t * 80.0).sin() * 4.0 * u } else { 0.0 };
            let locked = b.locked(p);
            let col = if locked { fade(P_COLOR[p], 0.45) } else { P_COLOR[p] };
            let inset = (if p == 0 { -3.0 } else { 2.0 }) * u;
            gfx::frame(c.x + inset + jitter, c.y + inset, c.w - 2.0 * inset, c.h - 2.0 * inset, 4.0 * u, col);
            let tag = match self.pads {
                PadMode::Single => ["1P · L1", "2P · R1"][p],
                PadMode::Dual => ["1P · A", "2P · A"][p],
                PadMode::None => ["1P · Q", "2P · E"][p],
            };
            let label = if locked { if p == 0 { "1P 冷却" } else { "2P 冷却" } } else { tag };
            let tw = a.text.width(label, tag_size) + 10.0 * u;
            let tx = if p == 0 { c.x + 4.0 * u } else { c.right() - tw - 4.0 * u };
            gfx::fill(tx + jitter, c.y + 5.0 * u, tw, 16.0 * u, col);
            a.text.draw(label, tx + 5.0 * u + jitter, c.y + 6.0 * u, tag_size, INK);
        }
    }

    fn draw_result(&self, a: &Assets, l: &Layout) {
        let Some(b) = self.battle.as_ref() else { return };
        let u = l.u;
        let panel_h = l.h - l.split_y;
        gfx::fill(0.0, l.split_y, l.w, panel_h, rgba(7, 4, 26, 245));
        gfx::fill(0.0, l.split_y, l.w, 3.0 * u, GOLD);
        let ry = l.split_y + ((panel_h - 230.0 * u) * 0.5).max(0.0);
        let (title, quote) = match b.outcome {
            Some(Outcome::Winner(w)) => {
                let h = &HEROES[self.pick[w]];
                (format!("{}P {} 胜利！", w + 1, h.name), h.quote)
            }
            _ => ("平局！".to_string(), "不分胜负，再来一局！"),
        };
        let cx = l.w / 2.0;
        a.text.center_outlined(&title, cx, ry + 8.0 * u, 40.0 * u, GOLD, INK);
        a.text.center(&format!("「{quote}」"), cx, ry + 54.0 * u, 18.0 * u, WHITE);
        let cols = [cx - 70.0 * u, cx + 70.0 * u];
        for p in 0..2 {
            gfx::fill(cols[p] - 18.0 * u, ry + 82.0 * u, 36.0 * u, 18.0 * u, P_COLOR[p]);
            a.text.center(&format!("{}P", p + 1), cols[p], ry + 82.0 * u, 16.0 * u, INK);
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
            let y = ry + (106.0 + r as f32 * 21.0) * u;
            a.text.right(label, cx - 120.0 * u, y, 16.0 * u, rgb(189, 180, 238));
            for p in 0..2 {
                a.text.center(&vals[p], cols[p], y, 16.0 * u, WHITE);
            }
        }
        let hint = self.hint("A 再来一局　B 重新选择", "A 再来一局　B 重新选择", "Enter/Space/K 再来一局　Backspace/J 重新选择");
        a.text.center_fit(hint, cx, l.h - 26.0 * u, l.w - 24.0 * u, 16.0 * u, rgb(217, 210, 255));
    }

    fn draw_pause(&self, a: &Assets, l: &Layout) {
        let u = l.u;
        gfx::fill(0.0, 0.0, l.w, l.h, rgba(0, 0, 0, 190));
        a.text.center_outlined("暂停", l.w / 2.0, l.h * 0.5 - 70.0 * u, 56.0 * u, GOLD, INK);
        let hint = self.hint("Start 继续　B 返回选角", "Start 继续　B 返回选角", "P 继续　Backspace/J 返回选角");
        a.text.center_fit(hint, l.w / 2.0, l.h * 0.5 + 10.0 * u, l.w - 24.0 * u, 18.0 * u, WHITE);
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

    fn overlaps(a: Rect, b: Rect) -> bool {
        a.x < b.right() && b.x < a.right() && a.y < b.bottom() && b.y < a.bottom()
    }

    fn inside(r: Rect, w: f32, h: f32) -> bool {
        r.w > 0.0 && r.h > 0.0 && r.x >= -0.01 && r.y >= -0.01 && r.right() <= w + 0.01 && r.bottom() <= h + 0.01
    }

    #[test]
    fn layout_fits_and_never_overlaps_across_screen_sizes() {
        let sizes = [
            (320.0, 240.0),
            (640.0, 480.0),
            (720.0, 720.0),
            (854.0, 480.0),
            (1024.0, 768.0),
            (1280.0, 720.0),
            (1920.0, 1080.0),
            (2560.0, 720.0),
        ];
        for (w, h) in sizes {
            let l = Layout::new(w, h);
            assert!(l.u > 0.0, "{w}x{h}");
            assert!(l.split_y > 0.0 && l.split_y < h, "{w}x{h}: split_y={}", l.split_y);
            assert!(l.ground_y > 0.0 && l.ground_y < l.split_y, "{w}x{h}");
            assert!(l.fighter_x[0] > 0.0 && l.fighter_x[0] < l.fighter_x[1] && l.fighter_x[1] < w, "{w}x{h}");

            // Stage select cards fit inside the screen and do not overlap.
            for (i, &c) in l.stage_cards.iter().enumerate() {
                assert!(inside(c, w, h), "{w}x{h}: stage card {i} out of bounds: {c:?}");
                for (j, &other) in l.stage_cards.iter().enumerate().skip(i + 1) {
                    assert!(!overlaps(c, other), "{w}x{h}: stage cards {i} and {j} overlap");
                }
            }

            // Hero select portrait cards fit inside the screen, do not overlap,
            // and sit between the 1P and 2P hero preview anchors.
            for (i, &c) in l.select_cards.iter().enumerate() {
                assert!(inside(c, w, h), "{w}x{h}: select card {i} out of bounds: {c:?}");
                assert!(l.select_hero_x[0] < c.x && c.right() < l.select_hero_x[1], "{w}x{h}: hero x vs card {i}");
                for (j, &other) in l.select_cards.iter().enumerate().skip(i + 1) {
                    assert!(!overlaps(c, other), "{w}x{h}: select cards {i} and {j} overlap");
                }
            }

            // Battle HUD elements stay inside the arena and never overlap.
            let hud = [l.hud_avatar[0], l.hud_hp[0], l.hud_timer, l.hud_hp[1], l.hud_avatar[1]];
            for (i, &r) in hud.iter().enumerate() {
                assert!(inside(r, w, l.split_y), "{w}x{h}: hud {i} out of arena: {r:?}");
                for (j, &other) in hud.iter().enumerate().skip(i + 1) {
                    assert!(!overlaps(r, other), "{w}x{h}: hud {i} and {j} overlap");
                }
            }

            // Battle prompt and 2×3 answer grid fit inside the lower panel and never overlap.
            assert!(inside(l.prompt, w, h) && l.prompt.y >= l.split_y, "{w}x{h}: prompt={:?}", l.prompt);
            for (i, &c) in l.cells.iter().enumerate() {
                assert!(inside(c, w, h) && c.y >= l.prompt.bottom(), "{w}x{h}: cell {i}={c:?}");
                for (j, &other) in l.cells.iter().enumerate().skip(i + 1) {
                    assert!(!overlaps(c, other), "{w}x{h}: cells {i} and {j} overlap");
                }
            }
        }
    }

    #[test]
    fn layout_scales_proportionally_between_r36s_and_r36max2() {
        let small = Layout::new(640.0, 480.0);
        let large = Layout::new(1024.0, 768.0);
        assert!((small.u - 1.0).abs() < 1e-5);
        assert!((large.u - 1.6).abs() < 1e-5);
        assert!((large.split_y - small.split_y * 1.6).abs() < 1e-3);
        assert!((large.prompt.w - small.prompt.w * 1.6).abs() < 1e-3);
        assert!((large.cells[0].w - small.cells[0].w * 1.6).abs() < 1e-3);
        assert!((large.cells[0].h - small.cells[0].h * 1.6).abs() < 1e-3);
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
