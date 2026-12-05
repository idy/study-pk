//! Battle rules, question banks and the option grid, kept apart from drawing
//! so they can be tested without a window.

pub const MAX_HP: i32 = 100;
pub const HIT_DAMAGE: i32 = 10;
pub const SPECIAL_DAMAGE: i32 = 25;
pub const COMBO_FOR_SPECIAL: u32 = 3;
pub const LOCKOUT: f64 = 1.0;
pub const ROUND_TIME: f64 = 99.0;
pub const RESOLVE_TIME: f64 = 0.7;
pub const OPTIONS: usize = 6;
pub const COLS: usize = 3;

/// xorshift64*: small, seedable and the same on every platform.
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed ^ 0x9E37_79B9_7F4A_7C15 | 1)
    }

    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for k in (1..items.len()).rev() {
            let r = self.below(k + 1);
            items.swap(k, r);
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    pub prompt: String,
    pub answer: String,
    pub wrongs: Vec<String>,
}

/// One question per line: `prompt | answer | wrong | wrong ...`. Lines that
/// are blank or start with `#` are skipped. Missing wrong answers are filled
/// from the other answers in the same bank.
pub fn parse_bank(text: &str) -> Result<Vec<Question>, String> {
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<String> = line.split('|').map(|p| p.trim().to_string()).collect();
        if parts.len() < 2 || parts.iter().any(|p| p.is_empty()) {
            return Err(format!("line {}: needs a prompt and an answer", n + 1));
        }
        let wrongs = parts[2..].to_vec();
        if wrongs.contains(&parts[1]) {
            return Err(format!("line {}: the answer is also listed as wrong", n + 1));
        }
        out.push(Question { prompt: parts[0].clone(), answer: parts[1].clone(), wrongs });
    }
    Ok(out)
}

pub struct Stage {
    pub id: &'static str,
    pub name_zh: &'static str,
    pub name_en: &'static str,
    pub subject_zh: &'static str,
    #[allow(dead_code)]
    pub subject_en: &'static str,
    pub bank: &'static str,
}

pub const STAGES: [Stage; 4] = [
    Stage {
        id: "palace",
        name_zh: "紫禁宫门",
        name_en: "Palace Gate",
        subject_zh: "古诗词 · 中国历史",
        subject_en: "Classical poetry · Chinese history",
        bank: include_str!("../assets/questions/palace.txt"),
    },
    Stage {
        id: "observatory",
        name_zh: "星空天文台",
        name_en: "Observatory",
        subject_zh: "自然科学",
        subject_en: "Natural science",
        bank: include_str!("../assets/questions/observatory.txt"),
    },
    Stage {
        id: "maphall",
        name_zh: "万国地图厅",
        name_en: "Map Hall",
        subject_zh: "世界与中国地理",
        subject_en: "Geography",
        bank: include_str!("../assets/questions/maphall.txt"),
    },
    Stage {
        id: "academy",
        name_zh: "书院学堂",
        name_en: "Academy",
        subject_zh: "英语单词",
        subject_en: "English words",
        bank: include_str!("../assets/questions/academy.txt"),
    },
];

pub fn stage_bank(stage: usize) -> Vec<Question> {
    parse_bank(STAGES[stage].bank).expect("built-in question bank")
}

#[derive(Clone, Debug)]
pub struct Round {
    pub prompt: String,
    pub options: Vec<String>,
    pub correct: usize,
}

/// Six distinct options for `bank[index]` in a random order.
pub fn make_round(bank: &[Question], index: usize, rng: &mut Rng) -> Round {
    let q = &bank[index];
    let mut wrongs = q.wrongs.clone();
    rng.shuffle(&mut wrongs);
    let mut pool: Vec<&String> = bank.iter().map(|o| &o.answer).collect();
    rng.shuffle(&mut pool);
    for extra in pool {
        if wrongs.len() >= OPTIONS - 1 {
            break;
        }
        if *extra != q.answer && !wrongs.contains(extra) {
            wrongs.push(extra.clone());
        }
    }
    wrongs.truncate(OPTIONS - 1);
    let mut options = wrongs;
    options.push(q.answer.clone());
    rng.shuffle(&mut options);
    let correct = options.iter().position(|o| *o == q.answer).unwrap();
    Round { prompt: q.prompt.clone(), options, correct }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

/// Moves a cursor in the 2×3 grid, wrapping at the edges.
pub fn move_cursor(cursor: usize, dir: Dir) -> usize {
    let rows = OPTIONS / COLS;
    let (row, col) = (cursor / COLS, cursor % COLS);
    match dir {
        Dir::Left => row * COLS + (col + COLS - 1) % COLS,
        Dir::Right => row * COLS + (col + 1) % COLS,
        Dir::Up => (row + rows - 1) % rows * COLS + col,
        Dir::Down => (row + 1) % rows * COLS + col,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Winner(usize),
    Draw,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Hit { attacker: usize, damage: i32, special: bool },
    Wrong { player: usize },
    Ignored,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub correct: u32,
    pub wrong: u32,
    pub best_combo: u32,
}

pub struct Battle {
    pub hp: [i32; 2],
    pub combo: [u32; 2],
    pub cursor: [usize; 2],
    pub stats: [Stats; 2],
    pub round: Round,
    pub time_left: f64,
    pub now: f64,
    pub locked_until: [f64; 2],
    /// Options each player already got wrong on this question.
    pub missed: [[bool; OPTIONS]; 2],
    /// Who took the last question, while its result is still on screen.
    pub resolving: Option<(usize, f64)>,
    pub outcome: Option<Outcome>,
    bank: Vec<Question>,
    order: Vec<usize>,
    next: usize,
    rng: Rng,
}

impl Battle {
    pub fn new(bank: Vec<Question>, seed: u64) -> Battle {
        assert!(!bank.is_empty(), "a battle needs questions");
        let mut rng = Rng::new(seed);
        let mut order: Vec<usize> = (0..bank.len()).collect();
        rng.shuffle(&mut order);
        let round = make_round(&bank, order[0], &mut rng);
        Battle {
            hp: [MAX_HP; 2],
            combo: [0; 2],
            cursor: [0, 2],
            stats: [Stats::default(); 2],
            round,
            time_left: ROUND_TIME,
            now: 0.0,
            locked_until: [0.0; 2],
            missed: [[false; OPTIONS]; 2],
            resolving: None,
            outcome: None,
            bank,
            order,
            next: 1,
            rng,
        }
    }

    pub fn locked(&self, player: usize) -> bool {
        self.now < self.locked_until[player]
    }

    /// Fraction of the lockout still to wait, 0 when free.
    pub fn lock_left(&self, player: usize) -> f64 {
        ((self.locked_until[player] - self.now) / LOCKOUT).clamp(0.0, 1.0)
    }

    pub fn steer(&mut self, player: usize, dir: Dir) {
        if self.outcome.is_none() {
            self.cursor[player] = move_cursor(self.cursor[player], dir);
        }
    }

    /// The player locks in the option under their cursor.
    pub fn confirm(&mut self, player: usize) -> Event {
        let choice = self.cursor[player];
        if self.outcome.is_some() || self.resolving.is_some() || self.locked(player) || self.missed[player][choice] {
            return Event::Ignored;
        }
        let s = &mut self.stats[player];
        if choice == self.round.correct {
            s.correct += 1;
            self.combo[player] += 1;
            s.best_combo = s.best_combo.max(self.combo[player]);
            let special = self.combo[player].is_multiple_of(COMBO_FOR_SPECIAL);
            let damage = if special { SPECIAL_DAMAGE } else { HIT_DAMAGE };
            let foe = 1 - player;
            self.hp[foe] = (self.hp[foe] - damage).max(0);
            if self.hp[foe] == 0 {
                self.outcome = Some(Outcome::Winner(player));
            } else {
                self.resolving = Some((player, self.now + RESOLVE_TIME));
            }
            Event::Hit { attacker: player, damage, special }
        } else {
            s.wrong += 1;
            self.combo[player] = 0;
            self.missed[player][choice] = true;
            self.locked_until[player] = self.now + LOCKOUT;
            Event::Wrong { player }
        }
    }

    /// Advances the clock. The round timer pauses while a result is shown.
    pub fn tick(&mut self, dt: f64) {
        if self.outcome.is_some() {
            return;
        }
        self.now += dt;
        if let Some((_, until)) = self.resolving {
            if self.now >= until {
                self.resolving = None;
                self.next_question();
            }
            return;
        }
        self.time_left = (self.time_left - dt).max(0.0);
        if self.time_left == 0.0 {
            self.outcome = Some(match self.hp[0].cmp(&self.hp[1]) {
                std::cmp::Ordering::Greater => Outcome::Winner(0),
                std::cmp::Ordering::Less => Outcome::Winner(1),
                std::cmp::Ordering::Equal => Outcome::Draw,
            });
        }
    }

    fn next_question(&mut self) {
        if self.next >= self.order.len() {
            let last = self.order[self.order.len() - 1];
            self.rng.shuffle(&mut self.order);
            if self.order.len() > 1 && self.order[0] == last {
                self.order.swap(0, 1);
            }
            self.next = 0;
        }
        let index = self.order[self.next];
        self.next += 1;
        self.round = make_round(&self.bank, index, &mut self.rng);
        self.missed = [[false; OPTIONS]; 2];
        self.locked_until = [self.now; 2];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tiny() -> Vec<Question> {
        parse_bank("a | 1 | 2 | 3 | 4 | 5 | 6\nb | 7\nc | 8\nd | 9\ne | 10\nf | 11").unwrap()
    }

    fn answer(b: &mut Battle, player: usize) -> Event {
        b.cursor[player] = b.round.correct;
        b.confirm(player)
    }

    fn miss(b: &mut Battle, player: usize) -> Event {
        b.cursor[player] = (b.round.correct + 1) % OPTIONS;
        b.confirm(player)
    }

    fn settle(b: &mut Battle) {
        b.tick(RESOLVE_TIME + 0.01);
    }

    #[test]
    fn every_stage_has_thirty_valid_questions() {
        for (k, stage) in STAGES.iter().enumerate() {
            let bank = stage_bank(k);
            assert!(bank.len() >= 30, "{} has {} questions", stage.id, bank.len());
            let mut prompts: Vec<&str> = bank.iter().map(|q| q.prompt.as_str()).collect();
            prompts.sort();
            prompts.dedup();
            assert_eq!(prompts.len(), bank.len(), "{} repeats a prompt", stage.id);
            for q in &bank {
                let mut w = q.wrongs.clone();
                w.sort();
                w.dedup();
                assert_eq!(w.len(), q.wrongs.len(), "{}: {} repeats an option", stage.id, q.prompt);
                assert!(q.prompt.chars().count() <= 24, "{}: prompt too long: {}", stage.id, q.prompt);
                for o in q.wrongs.iter().chain([&q.answer]) {
                    assert!(o.chars().count() <= 8, "{}: option too long: {}", stage.id, o);
                }
            }
        }
    }

    #[test]
    fn rounds_have_six_distinct_options_with_the_answer() {
        for k in 0..STAGES.len() {
            let bank = stage_bank(k);
            for seed in 0..20 {
                let mut rng = Rng::new(seed);
                for i in 0..bank.len() {
                    let r = make_round(&bank, i, &mut rng);
                    assert_eq!(r.options.len(), OPTIONS);
                    assert_eq!(r.options[r.correct], bank[i].answer);
                    let mut o = r.options.clone();
                    o.sort();
                    o.dedup();
                    assert_eq!(o.len(), OPTIONS, "{:?}", r.options);
                }
            }
        }
    }

    #[test]
    fn parse_rejects_answer_listed_as_wrong() {
        assert!(parse_bank("q | a | a").is_err());
        assert!(parse_bank("q").is_err());
        assert_eq!(parse_bank("# note\n\nq | a | b").unwrap().len(), 1);
    }

    #[test]
    fn cursor_wraps_in_the_grid() {
        assert_eq!(move_cursor(0, Dir::Left), 2);
        assert_eq!(move_cursor(2, Dir::Right), 0);
        assert_eq!(move_cursor(1, Dir::Down), 4);
        assert_eq!(move_cursor(4, Dir::Down), 1);
        assert_eq!(move_cursor(3, Dir::Up), 0);
    }

    #[test]
    fn first_correct_answer_attacks_and_takes_the_question() {
        let mut b = Battle::new(tiny(), 1);
        assert_eq!(answer(&mut b, 1), Event::Hit { attacker: 1, damage: HIT_DAMAGE, special: false });
        assert_eq!(b.hp, [MAX_HP - HIT_DAMAGE, MAX_HP]);
        assert_eq!(answer(&mut b, 0), Event::Ignored, "the question is already taken");
        let prompt = b.round.prompt.clone();
        settle(&mut b);
        assert_ne!(b.round.prompt, prompt);
        assert!(matches!(answer(&mut b, 0), Event::Hit { attacker: 0, .. }));
    }

    #[test]
    fn third_correct_in_a_row_is_a_special() {
        let mut b = Battle::new(tiny(), 2);
        for k in 1..=6 {
            let e = answer(&mut b, 0);
            let special = k % 3 == 0;
            let damage = if special { SPECIAL_DAMAGE } else { HIT_DAMAGE };
            assert_eq!(e, Event::Hit { attacker: 0, damage, special });
            settle(&mut b);
        }
        assert_eq!(b.hp[1], MAX_HP - 4 * HIT_DAMAGE - 2 * SPECIAL_DAMAGE);
        assert_eq!(b.stats[0].best_combo, 6);
    }

    #[test]
    fn wrong_answer_locks_out_while_the_rival_can_still_answer() {
        let mut b = Battle::new(tiny(), 3);
        answer(&mut b, 0);
        settle(&mut b);
        assert_eq!(miss(&mut b, 0), Event::Wrong { player: 0 });
        assert_eq!(b.combo[0], 0, "a miss breaks the combo");
        assert_eq!(answer(&mut b, 0), Event::Ignored, "locked out");
        b.tick(LOCKOUT * 0.5);
        assert_eq!(answer(&mut b, 0), Event::Ignored, "still locked out");
        assert!(matches!(answer(&mut b, 1), Event::Hit { attacker: 1, .. }));
    }

    #[test]
    fn after_the_lockout_the_same_miss_is_refused_but_others_count() {
        let mut b = Battle::new(tiny(), 4);
        miss(&mut b, 1);
        b.tick(LOCKOUT + 0.01);
        assert_eq!(miss(&mut b, 1), Event::Ignored);
        assert!(matches!(answer(&mut b, 1), Event::Hit { attacker: 1, .. }));
    }

    #[test]
    fn knockout_ends_the_battle() {
        let mut b = Battle::new(tiny(), 5);
        while b.outcome.is_none() {
            assert!(matches!(answer(&mut b, 1), Event::Hit { .. }));
            settle(&mut b);
        }
        assert_eq!(b.outcome, Some(Outcome::Winner(1)));
        assert_eq!(b.hp[0], 0);
        assert_eq!(answer(&mut b, 0), Event::Ignored);
    }

    #[test]
    fn time_up_goes_to_the_healthier_player_or_a_draw() {
        let mut b = Battle::new(tiny(), 6);
        b.tick(ROUND_TIME + 1.0);
        assert_eq!(b.outcome, Some(Outcome::Draw));
        let mut b = Battle::new(tiny(), 7);
        answer(&mut b, 0);
        settle(&mut b);
        b.tick(ROUND_TIME);
        assert_eq!(b.outcome, Some(Outcome::Winner(0)));
    }

    #[test]
    fn the_clock_pauses_while_a_hit_is_shown() {
        let mut b = Battle::new(tiny(), 8);
        answer(&mut b, 0);
        b.tick(0.5);
        assert_eq!(b.time_left, ROUND_TIME);
    }

    #[test]
    fn questions_cycle_through_the_whole_bank_before_repeating() {
        let bank = stage_bank(0);
        let mut b = Battle::new(bank.clone(), 9);
        let mut seen = vec![b.round.prompt.clone()];
        for _ in 1..bank.len() {
            answer(&mut b, 0);
            settle(&mut b);
            b.hp = [MAX_HP; 2];
            seen.push(b.round.prompt.clone());
        }
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), bank.len());
    }
}
