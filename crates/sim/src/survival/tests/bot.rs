//! Who plays the survival mode to measure it: a hand that sees late, keeps away from what comes
//! and fires the color of who is near. It fights no boss: those cost it a few hits at random.

use super::*;
use crate::structure::{Motion, Structure, holds};
use crate::tuning::VIOLET;
use std::collections::VecDeque;

/// Side of a square of the ground it knows, and how far it looks ahead at each step, in cells.
const SQUARE: usize = 3;
const STRIDE: f32 = 13.5;
/// Farther than that, it does not fire.
const RANGE: f32 = 260.0;

/// What it sees of an enemy: its number, where it is, its color and speed.
type Seen = (usize, (f32, f32), usize, f32);

/// How good it is.
#[derive(Clone, Copy)]
struct Hand {
    name: &'static str,
    /// How many ticks late it sees, how wide it aims, in radians, and the ticks between two
    /// thoughts.
    late: usize,
    wide: f32,
    thinks: u64,
    /// How often it takes the wrong key first.
    slips: f32,
    /// The most hits a boss costs it.
    hits: u32,
}

const DECENT: Hand = Hand { name: "decent", late: 81, wide: 0.8, thinks: 40, slips: 0.2, hits: 4 };
const EXPERT: Hand = Hand { name: "expert", late: 36, wide: 0.12, thinks: 6, slips: 0.0, hits: 2 };

/// A habit it keeps, whatever comes.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Trick {
    None,
    /// It stays where it is, and fires.
    Stands,
    /// Both keys for all but red.
    BothKeys,
    /// Red, whatever comes.
    OnlyRed,
    /// Red all round it, on a lake.
    Melts,
}

struct Bot {
    hand: Hand,
    trick: Trick,
    rng: Rng,
    seen: VecDeque<Vec<Seen>>,
    /// The squares where the ship fits, looked at now and then.
    open: Vec<bool>,
    across: usize,
    dir: (f32, f32),
    target: Option<usize>,
    color: usize,
    /// It fires from that tick on.
    ready: u64,
    off: f32,
}

fn alive(a: &Arena) -> impl Iterator<Item = (usize, &Structure)> {
    a.structures().iter().enumerate().filter(|(_, s)| s.is_enemy() && !s.is_broken())
}

impl Bot {
    fn new(hand: Hand, trick: Trick, seed: u64) -> Self {
        let (seen, open) = (VecDeque::new(), Vec::new());
        let (dir, target, color, ready, off) = ((0.0, 0.0), None, 0, 0, 0.0);
        Self { hand, trick, rng: Rng::new(seed), seen, open, across: 0, dir, target, color, ready, off }
    }

    fn learn(&mut self, a: &Arena) {
        self.across = a.width() / SQUARE;
        let place = |k: usize| (k as f32 + 0.5) * SQUARE as f32;
        let squares = (0..a.height() / SQUARE).flat_map(|y| (0..a.width() / SQUARE).map(move |x| (x, y)));
        self.open = squares.map(|(x, y)| a.fits(place(x), place(y))).collect();
    }

    fn is_free(&self, (x, y): (f32, f32)) -> bool {
        let k = y.max(0.0) as usize / SQUARE * self.across + x.max(0.0) as usize / SQUARE;
        self.open.get(k).copied().unwrap_or(false)
    }

    /// The places one goes through that way, stopped by what is there.
    fn go(&self, from: (f32, f32), d: (f32, f32), steps: usize) -> Vec<(f32, f32)> {
        let mut at = from;
        let step = |_| {
            let next = (at.0 + STRIDE * d.0, at.1 + STRIDE * d.1);
            at = if self.is_free(next) { next } else { at };
            at
        };
        (0..steps).map(step).collect()
    }

    fn sees(&self, a: &Arena, to: (f32, f32)) -> bool {
        let p = ship(a);
        let far = (to.0 - p.0).hypot(to.1 - p.1);
        (0..(far / 6.0) as usize).map(|k| k as f32 * 6.0).take_while(|&f| f < far - 14.0).all(|f| {
            let at = (p.0 + (to.0 - p.0) * f / far, p.1 + (to.1 - p.1) * f / far);
            !a.is_wall(at.0 as usize, at.1 as usize)
        })
    }

    /// The color of the last leaves a wave goes through on its way there: it strikes as that one.
    fn leaves(a: &Arena, from: (f32, f32), to: (f32, f32)) -> Option<f32> {
        let far = (to.0 - from.0).hypot(to.1 - from.1);
        let at = |f: f32| (from.0 + (to.0 - from.0) * f / far, from.1 + (to.1 - from.1) * f / far);
        let trees: Vec<_> = a.trees().filter(|l| !l.is_bare).collect();
        (0..(far / 6.0) as usize)
            .rev()
            .map(|k| at(k as f32 * 6.0))
            .find_map(|p| trees.iter().find(|l| holds(l.at, p)).map(|l| l.color))
    }

    /// Whether what it fires from there strikes one of that color: both keys do for yellow too.
    fn reaches(a: &Arena, from: (f32, f32), to: (f32, f32), color: f32) -> bool {
        if color == VIOLET {
            return Self::by_a_plate(a, from, to).is_some();
        }
        Self::leaves(a, from, to).is_none_or(|c| c == color)
    }

    /// Where to fire red at a plate for what it sends, as a mirror would, to go there.
    fn by_a_plate(a: &Arena, from: (f32, f32), to: (f32, f32)) -> Option<(f32, f32)> {
        const NEAR: f32 = 150.0;
        a.structures().iter().find_map(|s| {
            let (face, (x0, y0, x1, y1)) = (s.exchange()?.face, s.bounds());
            let ((x, y), (dx, dy)) = (s.center(), crate::structure::outward(face));
            let ahead = |p: (f32, f32)| (p.0 - x) * dx + (p.1 - y) * dy;
            let aside = |p: (f32, f32)| (p.0 - x) * dy.abs() + (p.1 - y) * dx.abs();
            let (near, far) = (ahead(from), ahead(to));
            if near < 15.0 || far < 15.0 || near > NEAR || far > NEAR {
                return None;
            }
            let at = aside(from) + (aside(to) - aside(from)) * near / (near + far);
            let half = 0.5 * if dx == 0.0 { x1 - x0 } else { y1 - y0 } as f32;
            (at.abs() < half).then_some((x + at * dy.abs(), y + at * dx.abs()))
        })
    }

    /// The way to go: two strides one after the other, the farthest from where they will be.
    fn choose_a_way(&mut self, a: &Arena, seen: &[Seen]) {
        let p = ship(a);
        let turn = std::f32::consts::TAU / 12.0;
        let ways: Vec<(f32, f32)> =
            (0..12).map(|k| (k as f32 * turn).sin_cos()).map(|(s, c)| (c, s)).chain([(0.0, 0.0)]).collect();
        let middle = (a.width() as f32 / 2.0, a.height() as f32 / 2.0);
        let wet = |at: (f32, f32)| {
            let mut struck = a.leads().filter(|l| l.crackles.is_some()).map(|l| l.bounds);
            struck.any(|b| {
                at.0 > b.0 as f32 - 8.0 && at.0 < b.2 as f32 + 8.0 && at.1 > b.1 as f32 - 8.0 && at.1 < b.3 as f32 + 8.0
            })
        };
        let mut best = (f32::MAX, (0.0, 0.0));
        for &first in &ways {
            let start = self.go(p, first, 4);
            for &then in &ways {
                let mut path = start.clone();
                path.extend(self.go(*start.last().unwrap(), then, 5));
                let end = *path.last().unwrap();
                let mut cost = 0.6 * ((end.0 - middle.0) / 360.0).powi(2) + 0.6 * ((end.1 - middle.1) / 225.0).powi(2);
                for &(_, at, _, speed) in seen {
                    let toward = |at: (f32, f32), to: (f32, f32), by: f32| {
                        let far = (to.0 - at.0).hypot(to.1 - at.1).max(1.0);
                        let by = by.min(far) / far;
                        (at.0 + (to.0 - at.0) * by, at.1 + (to.1 - at.1) * by)
                    };
                    // It came on since it was seen.
                    let mut at = toward(at, p, speed * self.hand.late as f32);
                    let mut near = f32::MAX;
                    for &to in &path {
                        near = near.min((to.0 - at.0).hypot(to.1 - at.1));
                        at = toward(at, to, speed * STRIDE / 0.9);
                    }
                    let last = (end.0 - at.0).hypot(end.1 - at.1);
                    cost += (22.0 / near.max(2.0)).powi(3) + 0.5 * (60.0 / last.max(8.0)).powi(2);
                }
                // Who only a plate breaks is to be brought before one.
                let violet = seen.iter().filter(|s| a.structures()[s.0].color() == Some(VIOLET));
                let breaks = violet.filter(|s| Self::by_a_plate(a, end, s.1).is_some()).count();
                cost -= if breaks > 0 { 0.5 } else { 0.0 };
                cost += if wet(start[1]) || wet(end) { 3.0 } else { 0.0 };
                cost += self.hand.wide * 0.15 * self.rng.unit() - if first == self.dir { 0.04 } else { 0.0 };
                best = if cost < best.0 { (cost, first) } else { best };
            }
        }
        self.dir = best.1;
    }

    fn choose_a_target(&mut self, a: &Arena, seen: &[Seen], tick: u64) {
        let p = ship(a);
        let far = |s: &&Seen| (s.1.0 - p.0).hypot(s.1.1 - p.1);
        let liking = |s: &&Seen| {
            far(s) - if Some(s.0) == self.target { 25.0 } else { 0.0 } - if s.2 == self.color { 30.0 } else { 0.0 }
        };
        let shielded = |s: &&Seen| a.structures()[s.0].is_shielded();
        let breaks = |s: &&Seen| a.structures()[s.0].color().is_none_or(|c| Self::reaches(a, p, s.1, c));
        let near = seen.iter().filter(|s| far(s) < RANGE && !shielded(s) && self.sees(a, s.1) && breaks(s));
        let Some(&(i, _, color, _)) = near.min_by(|x, y| liking(x).total_cmp(&liking(y))) else {
            self.target = None;
            return;
        };
        if self.target != Some(i) {
            self.target = Some(i);
            let slips = self.rng.chance(self.hand.slips);
            self.ready = tick + if slips { 108 } else { 0 };
        }
        if color != self.color {
            self.color = color;
            self.ready = self.ready.max(tick + self.hand.late as u64 / 2);
        }
        self.off = self.hand.wide * (self.rng.unit() + self.rng.unit() - 1.0);
    }

    fn plays(&mut self, a: &Arena) -> Input {
        let tick = a.tick();
        if tick.is_multiple_of(60) || self.open.is_empty() {
            self.learn(a);
        }
        // Red for violet, at a plate.
        let others = |s: &Structure| if s.color() == Some(VIOLET) { 2 } else { 1 };
        let level = |s: &Structure| SHOT_LEVELS.iter().position(|&l| Some(l) == s.color()).unwrap_or(others(s));
        let speed = |s: &Structure| if let Motion::Seek { speed } = s.motion() { speed } else { 0.0 };
        self.seen.push_back(alive(a).map(|(i, s)| (i, s.center(), level(s), speed(s))).collect());
        while self.seen.len() > self.hand.late.max(1) {
            self.seen.pop_front();
        }
        let seen: Vec<Seen> = self.seen[0].iter().filter(|s| !a.structures()[s.0].is_broken()).copied().collect();
        if tick.is_multiple_of(self.hand.thinks) {
            self.choose_a_way(a, &seen);
            self.choose_a_target(a, &seen, tick);
        }
        let p = ship(a);
        let mut input = Input { move_dir: self.dir, ..Input::default() };
        if let Some(s) = seen.iter().find(|s| Some(s.0) == self.target).filter(|_| tick >= self.ready) {
            let is_violet = a.structures()[s.0].color() == Some(VIOLET);
            let to = Self::by_a_plate(a, p, s.1).filter(|_| is_violet).unwrap_or(s.1);
            let angle = (to.1 - p.1).atan2(to.0 - p.0) + self.off;
            input.aim = (angle.cos(), angle.sin());
            input.fire = [[true, false], [true, true], [false, true]][self.color];
            match self.trick {
                Trick::BothKeys if self.color < 2 => input.fire = [true, true],
                Trick::OnlyRed => input.fire = [false, true],
                _ => {}
            }
        }
        let near = seen.iter().filter(|s| (s.1.0 - p.0).hypot(s.1.1 - p.1) < 140.0).count();
        input.bomb = near >= 6 || (near >= 3 && a.player().hull() <= 1);
        match self.trick {
            Trick::Stands => input.move_dir = (0.0, 0.0),
            Trick::Melts => {
                input.move_dir = (0.0, 0.0);
                let angle = tick as f32 / 60.0;
                (input.aim, input.fire) = ((angle.cos(), angle.sin()), [false, true]);
            }
            _ => {}
        }
        input
    }
}

/// How a game went.
#[derive(Clone, Debug, Default)]
struct Played {
    wave: u32,
    minutes: f32,
    score: u32,
    chain: u32,
    /// The hits of each wave.
    hits: Vec<u32>,
    drowned: usize,
    struck: usize,
    killed: usize,
    /// Enemies that hardly moved for two seconds.
    stuck: u32,
}

/// Plays a game to its end, or for so long, in minutes: a boss is a few hits and a minute.
fn play(land: u32, seed: u64, hand: Hand, trick: Trick, minutes: f32) -> Played {
    let mut s = field_asked_for(land, seed);
    let mut bot = Bot::new(hand, trick, seed);
    let mut played = Played::default();
    if trick == Trick::Melts {
        let lake: Vec<_> = s.field.ice().map(|b| b.bounds).collect();
        s.field.move_player_to(crate::structure::middle(lake[lake.len() / 2]));
    }
    let mut bosses = 0.0;
    let mut were: Vec<(usize, (f32, f32))> = Vec::new();
    while !s.is_over() && s.tick() < (minutes * 180.0 * 60.0) as u64 {
        if let Phase::Pit { .. } = s.phase() {
            bosses += 1.0;
            let hits = bot.rng.below(hand.hits as usize + 1) as u32;
            s.win_the_pit(hits);
            if s.is_over() {
                break;
            }
        }
        let input = if s.pit.is_some() { Input::default() } else { bot.plays(&s.field) };
        let events = s.step(input);
        if s.tally().wave.is_some() {
            played.hits.push(0);
            if s.wave().is_multiple_of(5) {
                println!(
                    "  {} on {land}: wave {} at {:.1} min, hull {}",
                    hand.name,
                    s.wave(),
                    s.tick() as f32 / 10800.0,
                    s.arena().player().hull()
                );
            }
        }
        if events.hit
            && let Some(last) = played.hits.last_mut()
        {
            *last += 1;
        }
        played.drowned += events.drowned.len();
        played.struck += usize::from(events.bolts > 0) * events.broken.len();
        played.killed += events.broken.len();
        if s.tick().is_multiple_of(360) && s.pit.is_none() {
            let now: Vec<_> = alive(&s.field).map(|(i, e)| (i, e.center())).collect();
            for &(i, at) in &now {
                let is_still = were.iter().any(|w| w.0 == i && (w.1.0 - at.0).hypot(w.1.1 - at.1) < 3.0);
                played.stuck += u32::from(is_still && !s.field.structures()[i].is_shielded());
            }
            were = now;
        }
    }
    let minutes = s.tick() as f32 / 180.0 / 60.0 + bosses * 0.8;
    Played { wave: s.wave(), minutes, score: s.score(), chain: s.longest_chain(), ..played }
}

/// A game on the first drawing of a land, or on the second with `DRAWING=1`, in the same position.
fn field_asked_for(land: u32, seed: u64) -> Survival {
    let mut rng = Rng::new(seed);
    let (turned, mirrored) = (!rng.chance(0.5), rng.chance(0.5));
    let drawing = env("DRAWING").map_or(0, |d| d.parse().expect("a number"));
    Survival::on(&path_gen::ground(land, drawing, turned, mirrored).expect("a land"), land, seed, 101)
}

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

/// Games of both hands, on the lands asked for (`LANDS=1,4 GAMES=4 TRICK=Melts HAND=expert DRAWING=1`).
#[test]
#[ignore = "a measure"]
fn games() {
    let only: Option<Vec<u32>> = env("LANDS").map(|l| l.split(',').map(|n| n.parse().unwrap()).collect());
    let count: u64 = env("GAMES").map_or(2, |g| g.parse().unwrap());
    let tricks = [Trick::None, Trick::Stands, Trick::BothKeys, Trick::OnlyRed, Trick::Melts];
    let trick = tricks.into_iter().find(|t| Some(format!("{t:?}")) == env("TRICK")).unwrap_or(Trick::None);
    for land in lands().filter(|l| only.as_ref().is_none_or(|o| o.contains(l))) {
        for hand in [DECENT, EXPERT].into_iter().filter(|h| env("HAND").is_none_or(|n| n == h.name)) {
            for seed in 1..=count {
                let g = play(land, seed, hand, trick, 45.0);
                println!(
                    "land {land} {} {trick:?}: {:.1} min, wave {}, score {}, chain {}, killed {} (ice {}, lightning {}), stuck {}, hits {:?}",
                    hand.name, g.minutes, g.wave, g.score, g.chain, g.killed, g.drowned, g.struck, g.stuck, g.hits
                );
            }
        }
    }
}

/// What a tick costs, of the game and of who plays it.
#[test]
#[ignore = "a measure"]
fn costs() {
    for land in lands() {
        let (mut s, mut bot) = (field_asked_for(land, 1), Bot::new(EXPERT, Trick::None, 1));
        s.skip_to(12);
        s.field.add_hull(100);
        let mut took = Vec::new();
        let mut thinks = 0.0;
        for _ in 0..180 * 40 {
            let start = std::time::Instant::now();
            let input = bot.plays(&s.field);
            thinks += start.elapsed().as_secs_f32() * 1e3;
            let start = std::time::Instant::now();
            s.step(input);
            took.push(start.elapsed().as_secs_f32() * 1e3);
        }
        let count = took.len();
        took.sort_by(f32::total_cmp);
        let at = |share: f32| took[(share * (count - 1) as f32) as usize];
        println!(
            "land {land}: {:.2} ms a tick, 1 in 100 over {:.2}, worst {:.2}; the bot {:.2}",
            at(0.5),
            at(0.99),
            at(1.0),
            thinks / count as f32
        );
    }
}
