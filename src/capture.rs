//! Capture mode: with `STUDY_PK_CAPTURE=DIR`, the game plays a scripted match
//! and writes a PNG of each key screen to DIR (1024×768 by default, or
//! `STUDY_PK_WINDOW=WxH`), then exits. Used to verify layouts across screen
//! sizes and to make the Store screenshots.

use crate::game::{Game, Screen, INTRO};
use crate::input::Frame;
use crate::rules::{Dir, OPTIONS};
use std::path::PathBuf;

pub struct Capture {
    pub dir: PathBuf,
    step: usize,
    n: u32,
    hits: u32,
    check_layout: bool,
}

fn aim(g: &mut Game, p: usize, right: bool) {
    if let Some(b) = g.battle_mut() {
        b.cursor[p] = if right { b.round.correct } else { (b.round.correct + 1) % OPTIONS };
    }
}

impl Capture {
    pub fn from_env() -> Option<Capture> {
        let dir = PathBuf::from(std::env::var_os("STUDY_PK_CAPTURE")?);
        std::fs::create_dir_all(&dir).ok()?;
        let check_layout = std::env::var_os("STUDY_PK_CAPTURE_LAYOUT").is_some();
        Some(Capture { dir, step: 0, n: 0, hits: 0, check_layout })
    }

    fn advance(&mut self) {
        self.step += 1;
        self.n = 0;
    }

    /// Input for this frame, the shot to save after drawing it, and whether
    /// the script is over.
    pub fn next(&mut self, g: &mut Game) -> (Frame, Option<&'static str>, bool) {
        let mut f = Frame::default();
        let mut shot = None;
        let n = self.n;
        self.n += 1;
        match self.step {
            0 if n > 50 => {
                shot = Some("1-stage");
                self.advance();
            }
            1 => {
                f.ok = true;
                self.advance();
            }
            2 => {
                if n == 0 {
                    f.players[1].dir = Some(Dir::Down);
                } else if n > 70 {
                    shot = Some("2-select");
                    self.advance();
                }
            }
            3 => {
                if n == 0 {
                    f.players[0].confirm = true;
                    f.players[1].confirm = true;
                }
                if g.screen == Screen::Vs && g.time() > 0.9 {
                    shot = Some("3-vs");
                    self.advance();
                }
            }
            4 if g.screen == Screen::Battle && g.time() > INTRO + 0.6 => {
                if self.check_layout {
                    let battle = g.battle_mut().unwrap();
                    let prompt = "如果在同一高度同时放开两个质量不同的小球，并且可以忽略空气阻力 air resistance，下面哪一种说法最符合实验结果？";
                    if battle.round.prompt != prompt {
                        battle.round.prompt = prompt.to_owned();
                        battle.round.options = [
                            "两个小球同时落地 at the same time", "质量较大的小球 first", "质量较小的小球 first",
                            "小球都不会落地 remain still", "先后顺序不确定", "需要知道颜色",
                        ].map(str::to_owned).into();
                        battle.round.correct = 0;
                        return (f, None, false);
                    }
                }
                aim(g, 1, false);
                shot = Some("4-battle");
                self.advance();
            }
            5 => {
                if n == 0 {
                    aim(g, 0, true);
                    f.players[0].confirm = true;
                }
                if n > 60 {
                    self.hits += 1;
                    if self.hits >= 2 {
                        self.advance();
                    } else {
                        self.n = 0;
                    }
                }
            }
            6 => {
                if n == 0 {
                    aim(g, 0, true);
                    f.players[0].confirm = true;
                }
                if n == 28 {
                    shot = Some("5-special");
                }
                if n > 75 {
                    self.advance();
                }
            }
            7 => {
                if n == 20 {
                    aim(g, 1, false);
                    f.players[1].confirm = true;
                } else if n.is_multiple_of(70) {
                    aim(g, 0, true);
                    f.players[0].confirm = true;
                }
                if g.screen == Screen::Result && g.time() > 0.8 {
                    return (f, Some("6-result"), true);
                }
                if n > 60 * 60 {
                    return (f, None, true);
                }
            }
            _ => {}
        }
        (f, shot, false)
    }
}
