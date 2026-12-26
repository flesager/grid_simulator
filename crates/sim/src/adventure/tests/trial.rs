// SPDX-License-Identifier: GPL-3.0-or-later
//! The trial: any boss against simple players. Those who hide say where it
//! leaves someone in peace; the one who fights, whether it can be beaten by
//! someone who reacts in 0.45 s, in how long, and at what price.
//! `BOSS_LEVEL=18 cargo test --release trial -- --ignored --nocapture` tells all
//! of it for one boss.

use super::*;
use crate::rng::Rng;
use crate::structure::Structure;
use crate::tuning::PLAYER_HULL;
use std::time::Instant;

/// How long a fighter takes to see something, in ticks: 0.45 s, or `REACTION` in
/// hundredths of a second.
fn reaction() -> u64 {
    std::env::var("REACTION").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(45) * 180 / 100
}

/// How a player without a thought spends the fight.
#[derive(Clone, Copy, Debug)]
enum Idler {
    /// Where they came in.
    Still,
    /// In a corner of the room: its number.
    Corner(usize),
    /// Round it at full speed, that way.
    Round(f32),
    /// Right against it.
    Against,
}

const IDLERS: [Idler; 8] = [
    Idler::Still,
    Idler::Corner(0),
    Idler::Corner(1),
    Idler::Corner(2),
    Idler::Corner(3),
    Idler::Round(1.0),
    Idler::Round(-1.0),
    Idler::Against,
];

/// What a fight came to.
#[derive(Debug)]
pub(super) struct Outcome {
    /// Won, in so many seconds; else none.
    won: Option<f32>,
    hits: u32,
    deaths: u32,
    /// The slowest ticks: one in a hundred is slower, in milliseconds.
    slow: f64,
}

impl Outcome {
    /// Without dying first.
    pub(super) fn is_won_at_once(&self) -> bool {
        self.won.is_some() && self.deaths == 0
    }
}

/// The middle of what stands of the boss.
fn boss_at(a: &Adventure) -> (f32, f32) {
    let boss = a.arena.boss().unwrap();
    if boss.kind().name() == "THE KITE AND ITS REEL" {
        // What one goes round is what does not fly.
        return a.arena.reel().unwrap_or(middle(room_of(a)));
    }
    let standing = boss.parts.iter().filter(|p| !p.beside).map(|p| &a.arena.structures()[p.number]);
    let boxes = standing.filter(|s| !s.is_broken()).map(Structure::bounds);
    // Nothing left, if both died at once.
    let all = boxes.reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)));
    middle(all.unwrap_or(room_of(a)))
}

fn room_of(a: &Adventure) -> Rect {
    a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds
}

/// The way to go round the boss at that distance: along the circle, and back to
/// it.
fn round(a: &Adventure, far: f32, way: f32) -> (f32, f32) {
    let ((cx, cy), p) = (boss_at(a), a.arena.player());
    let (dx, dy) = (p.x - cx, p.y - cy);
    let away = dx.hypot(dy).max(1.0);
    let back = (far - away) * 0.05;
    ((-dy * way + dx * back) / away, (dx * way + dy * back) / away)
}

/// The nearest way to this one that is not blocked just ahead.
fn round_what_is_there(a: &Adventure, (dx, dy): (f32, f32)) -> (f32, f32) {
    let p = a.arena.player();
    let long = dx.hypot(dy);
    if long < 0.01 {
        return (0.0, 0.0);
    }
    let turned = |by: f32| {
        let (sin, cos) = by.sin_cos();
        ((dx * cos - dy * sin) / long, (dx * sin + dy * cos) / long)
    };
    let ways = [0.0, 0.5, -0.5, 1.0, -1.0, 1.6, -1.6, 2.2, -2.2].map(turned);
    let free = |(x, y): &(f32, f32)| [5.0, 10.0].iter().all(|far| a.arena.fits(p.x + far * x, p.y + far * y));
    ways.into_iter().find(free).unwrap_or((dx, dy))
}

/// How many times a player who idles is hit in so many seconds, and for how many
/// seconds one who means to move did not.
fn hits_of(seed: u64, level: u32, idler: Idler, seconds: u64) -> (u32, f32) {
    let (mut a, _) = facing_boss(seed, level);
    a.step(Input::default());
    let (x0, y0, x1, y1) = room_of(&a);
    let corners = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)].map(|(x, y)| (x as f32, y as f32));
    let start = (a.arena.player().x, a.arena.player().y);
    let (mut hits, mut stopped) = (0, 0);
    for _ in 0..180 * seconds {
        let p = *a.arena.player();
        let to = |(x, y): (f32, f32)| {
            let far = (x - p.x).hypot(y - p.y);
            if far < 3.0 { (0.0, 0.0) } else { ((x - p.x) / far, (y - p.y) / far) }
        };
        let move_dir = match idler {
            Idler::Still => to(start),
            Idler::Corner(k) => to(corners[k]),
            Idler::Round(way) => round_what_is_there(&a, round(&a, 88.0, way)),
            Idler::Against => to(boss_at(&a)),
        };
        hits += a.step(Input { move_dir, ..Input::default() }).0.hit as u32;
        a.arena.add_hull(1);
        let q = a.arena.player();
        let rounds = matches!(idler, Idler::Round(_));
        stopped += (rounds && (q.x - p.x).hypot(q.y - p.y) < 0.2) as u32;
    }
    (hits, stopped as f32 / 180.0)
}

/// Someone who aims at what can be hurt, and gets out of the way of what they
/// have seen for long enough.
struct Fighter {
    rng: Rng,
    /// How far off they aim, in radians.
    off: f32,
    /// Which way they go round, and where they were when they last thought of it.
    way: f32,
    was: (f32, f32),
    /// How long they take to see something, in ticks.
    reacts: u64,
    /// The harm done to the boss, and when it last grew.
    harm: (f32, u64),
}

impl Fighter {
    fn new(seed: u64, reacts: u64) -> Self {
        Self { rng: Rng::new(seed), off: 0.0, way: 1.0, was: (0.0, 0.0), reacts, harm: (0.0, 0) }
    }

    /// What they fire at, with which cannons, and from where.
    fn aims(&self, a: &Adventure) -> ((f32, f32), [bool; 2], (f32, f32)) {
        let (arena, boss) = (&a.arena, a.arena.boss().unwrap());
        let (st, p, c) = (arena.structures(), arena.player(), boss_at(a));
        let away = |q: (f32, f32)| (q.0 - p.x).hypot(q.1 - p.y);
        let nearest =
            |all: Vec<usize>| all.into_iter().min_by(|&i, &j| away(st[i].center()).total_cmp(&away(st[j].center())));
        let standing = |role: Role| boss.parts(role).filter(|&i| !st[i].is_broken()).collect::<Vec<_>>();
        let open = |all: Vec<usize>| all.into_iter().filter(|&i| !arena.is_sheltered(i)).collect::<Vec<_>>();
        // A bare stump first: it would grow back.
        let bare = if boss.has_necks() { nearest(open(standing(Role::Core))) } else { None };
        let target = bare
            .or_else(|| nearest(open(standing(Role::Limb))))
            .or_else(|| nearest(standing(Role::Limb)))
            .or_else(|| nearest(open(standing(Role::Core))))
            .or_else(|| nearest(standing(Role::Core)));
        let Some(target) = target else { return (c, [false; 2], c) };
        // Out of reach, and there are lamps: the nearest that is not lit.
        let lamps = arena.lamps();
        if arena.is_sheltered(target) && !lamps.is_empty() && lamps.iter().all(|&i| !st[i].is_on()) {
            let lamp = nearest(lamps).expect("a lamp");
            let ((x, y), color) = (st[lamp].center(), st[lamp].as_trigger().expect("a lamp").color);
            let fire = [[true, false], [true, true], [false, true]]
                [SHOT_LEVELS.iter().position(|&l| l == color).expect("a color of the cannons")];
            let (cx, cy) = middle(room_of(a));
            let far = (cx - x).hypot(cy - y).max(1.0);
            return ((x, y), fire, (x + 60.0 * (cx - x) / far, y + 60.0 * (cy - y) / far));
        }
        // What she stands on, while she does.
        if arena.is_sheltered(target) && !arena.net().0.is_empty() {
            let at = arena.boss_body(0).map_or(c, |b| b.0);
            let left = arena.knots_round(at).filter(|k| k.broke_at.is_none());
            let first = left.min_by(|a, b| away(a.at).total_cmp(&away(b.at)));
            if let Some(k) = first {
                let out = ((k.at.0 - at.0).signum() * 0.8, (k.at.1 - at.1).signum() * 0.6);
                return (k.at, [true, false], (k.at.0 + 40.0 * out.0, k.at.1 + 40.0 * out.1));
            }
        }
        let (color, q) = (st[target].color(), st[target].center());
        if color == Some(VIOLET) {
            // By the exchanger nearest to it: a mirror, from here to there.
            let exchangers = (0..st.len()).filter(|&i| !st[i].is_broken() && st[i].exchange().is_some());
            let near = |i: &usize| (st[*i].center().0 - q.0).hypot(st[*i].center().1 - q.1);
            let Some(e) = exchangers.min_by(|i, j| near(i).total_cmp(&near(j))) else { return (q, [false; 2], c) };
            let ((x, y), (ox, oy)) = (st[e].center(), outward(st[e].exchange().unwrap().face));
            let (far, aside) = ((q.0 - x) * ox + (q.1 - y) * oy, (q.0 - x) * -oy + (q.1 - y) * ox);
            let (out, back) = (26.0, (-aside * 26.0 / far.max(26.0)).clamp(-40.0, 40.0));
            return ((x, y), [false, true], (x + out * ox - back * oy, y + out * oy + back * ox));
        }
        let fire = match SHOT_LEVELS.iter().position(|&l| Some(l) == color) {
            Some(0) => [true, false],
            Some(1) => [true, true],
            _ => [false, true],
        };
        // Beyond it, on its side of the boss.
        let (dx, dy) = (q.0 - c.0, q.1 - c.1);
        let far = dx.hypot(dy);
        let (ux, uy) = if far > 4.0 { (dx / far, dy / far) } else { ((p.x - c.0) / away(c), (p.y - c.1) / away(c)) };
        let core = color == Some(SHOT_LEVELS[1]);
        let (from, (ux, uy)) = match boss.kind().name() {
            // Not in the cage with the bird.
            "THE BIRDCAGE" if core => (80.0, (ux, uy)),
            // Its back is only bare from above.
            "THE KELPIE" if core => (70.0, (0.0, -1.0)),
            // Its reel is only bare before and behind.
            "THE KITE AND ITS REEL" if core => (64.0, (0.0, if p.y > q.1 { 1.0 } else { -1.0 })),
            // Straight before the mouth of the pipe.
            "THE ORGAN" => (44.0, outward(boss.facing())),
            // Behind it, whichever way it holds its mast.
            "THE HIDEBEHIND" if core => {
                let angle = arena.boss_body(0).map_or(0.0, |b| b.1);
                (52.0, (angle.sin(), -angle.cos()))
            }
            // Before him, once his coat is open.
            "THE ANKOU" if arena.boss_has("man") => (50.0, (0.0, 1.0)),
            // Not on its spines.
            "THE SEA URCHIN" => (92.0, (ux, uy)),
            _ => (50.0, (ux, uy)),
        };
        (q, fire, (q.0 + from * ux, q.1 + from * uy))
    }

    /// The way out of what is about to hit them, if they have seen it.
    fn dodge(&self, a: &Adventure) -> Option<(f32, f32)> {
        let (arena, p) = (&a.arena, a.arena.player());
        let tick = arena.tick();
        let at = (p.x, p.y);
        for s in arena.strikes().iter().filter(|s| s.progress(tick) < 1.0 && s.seen_for(tick) >= self.reacts) {
            if s.zone.depth(at) > -8.0 {
                return Some(s.zone.way_out(at));
            }
        }
        // They read the shape the birds make.
        if let Some(way) = arena.way_out_of_the_flock(self.reacts) {
            return Some(way);
        }
        // Off the ruts of the cart, before it comes along them.
        if let Some((ruts, at)) = arena.ruts() {
            let ahead = ruts.iter().enumerate().skip((at as usize).saturating_sub(50));
            let near = ahead.map(|(k, r)| (k, (p.x - r.0).hypot(p.y - r.1))).min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((k, far)) = near.filter(|n| n.1 < 66.0) {
                let (r, next) = (ruts[k], ruts[(k + 1).min(ruts.len() - 1)]);
                let room = room_of(a);
                let away =
                    if far > 2.0 { ((p.x - r.0) / far, (p.y - r.1) / far) } else { (next.1 - r.1, r.0 - next.0) };
                let to = (r.0 + 72.0 * away.0, r.1 + 72.0 * away.1);
                let holds = |v: f32, low: usize, high: usize| v > low as f32 + 5.0 && v < high as f32 - 5.0;
                let holds = holds(to.0, room.0, room.2) && holds(to.1, room.1, room.3);
                return Some(if holds { away } else { (-away.0, -away.1) });
            }
        }
        // Off the rails, on the side they are already on: the train comes, half as wide.
        const SOON: usize = 90;
        let rails = arena.rails_ahead();
        let near = rails.iter().take(SOON).enumerate().map(|(k, r)| (k, (p.x - r.0).hypot(p.y - r.1)));
        if let Some((k, far)) = near.min_by(|a, b| a.1.total_cmp(&b.1)).filter(|n| n.1 < 24.0) {
            let (r, next) = (rails[k], rails[(k + 1).min(rails.len() - 1)]);
            // On the very middle of them: to the left.
            let aside = if far > 1.0 { ((p.x - r.0) / far, (p.y - r.1) / far) } else { (next.1 - r.1, r.0 - next.0) };
            return Some(aside);
        }
        // Out of the way of what runs through the room, on the side where there is more of it.
        if let Some((from, to, half)) = arena.runs() {
            let (dx, dy) = (to.0 - from.0, to.1 - from.1);
            let long = dx.hypot(dy).max(1.0);
            let (ux, uy) = (dx / long, dy / long);
            let aside = (p.x - from.0) * -uy + (p.y - from.1) * ux;
            let ahead = (p.x - from.0) * ux + (p.y - from.1) * uy;
            if ahead > -20.0 && aside.abs() < half + 12.0 {
                // Across its line, where there is more room.
                let room = room_of(a);
                let left = |s: f32| {
                    let along = |v: f32, d: f32, low: usize, high: usize| match d {
                        d if d > 0.05 => (high as f32 - v) / d,
                        d if d < -0.05 => (low as f32 - v) / d,
                        _ => f32::MAX,
                    };
                    along(p.x, -uy * s, room.0, room.2).min(along(p.y, ux * s, room.1, room.3))
                };
                let side = if aside.abs() < 0.5 * half { left(1.0) > left(-1.0) } else { aside > 0.0 };
                let s = if side { 1.0 } else { -1.0 };
                return Some((-uy * s, ux * s));
            }
        }
        let threat = arena.projectiles().iter().filter(|q| q.seen_for() as u64 >= self.reacts).filter_map(|q| {
            let (dx, dy) = (p.x - q.at.0, p.y - q.at.1);
            let speed = q.velocity.0.hypot(q.velocity.1).max(0.01);
            let (ux, uy) = (q.velocity.0 / speed, q.velocity.1 / speed);
            let (ahead, aside) = (dx * ux + dy * uy, dx * uy - dy * ux);
            let near = ahead > -4.0 && ahead < speed * 90.0 && aside.abs() < q.radius() + 7.0;
            near.then_some((ahead, aside, ux, uy))
        });
        let (_, aside, ux, uy) = threat.min_by(|a, b| a.0.total_cmp(&b.0))?;
        let side = if aside >= 0.0 { 1.0 } else { -1.0 };
        Some((uy * side, -ux * side))
    }

    fn input(&mut self, a: &Adventure, t: u64) -> Input {
        if t.is_multiple_of(90) {
            self.off = (self.rng.unit() * 2.0 - 1.0) * 0.09;
        }
        let (target, mut fire, (gx, gy)) = self.aims(a);
        let boss = a.arena.boss().unwrap();
        let harm = boss.every_part().map(|i| a.arena.structures()[i].damage()).sum::<f32>();
        if harm > self.harm.0 + 0.02 || harm < self.harm.0 - 0.02 {
            self.harm = (harm, t);
        }
        // Nothing gives way for a while: they try red, then blue, for a second.
        let stuck = t - self.harm.1;
        if stuck > 540 && stuck % 540 < 180 {
            fire = if (stuck / 540).is_multiple_of(3) { [true, false] } else { [false, true] };
        }
        let (p, room) = (*a.arena.player(), room_of(a));
        let goal =
            (gx.clamp(room.0 as f32 + 8.0, room.2 as f32 - 8.0), gy.clamp(room.1 as f32 + 8.0, room.3 as f32 - 8.0));
        let (dx, dy) = (goal.0 - p.x, goal.1 - p.y);
        let far = dx.hypot(dy);
        // Round what is in the way.
        let steps = (far / 6.0) as usize;
        let blocked = (1..steps).any(|k| {
            let share = k as f32 / steps as f32;
            !a.arena.fits(p.x + dx * share, p.y + dy * share)
        });
        let toward = if far < 4.0 {
            (0.0, 0.0)
        } else if blocked {
            if t.is_multiple_of(80) {
                if (p.x - self.was.0).hypot(p.y - self.was.1) < 10.0 {
                    self.way = -self.way;
                }
                self.was = (p.x, p.y);
            }
            // Between it and a wall too, where that circle does not fit.
            round_what_is_there(a, round(a, 92.0, self.way))
        } else {
            (dx / far, dy / far)
        };
        let aim = (target.1 - p.y).atan2(target.0 - p.x) + self.off;
        // Out of the way, but not out of the fight: along the wall or by the door,
        // aside.
        let stays = |(dx, dy): &(f32, f32)| {
            let (x, y) = (p.x + 14.0 * dx, p.y + 14.0 * dy);
            let within = |v: f32, low: usize, high: usize| v > low as f32 + 4.0 && v < high as f32 - 4.0;
            within(x, room.0, room.2) && within(y, room.1, room.3)
        };
        let dodge = self.dodge(a).map(|(dx, dy)| {
            let ways = [(dx, dy), (-dy, dx), (dy, -dx), (-dx, -dy)];
            ways.into_iter().find(stays).unwrap_or((dx, dy))
        });
        Input { move_dir: dodge.unwrap_or(toward), fire, aim: (aim.cos(), aim.sin()), ..Input::default() }
    }
}

/// A fight, to the end or for so many seconds; a death starts it again.
fn fight(seed: u64, level: u32, seconds: u64) -> Outcome {
    fight_with(seed, level, seconds, reaction())
}

/// The same, for someone who takes so many ticks to react.
pub(super) fn fight_with(seed: u64, level: u32, seconds: u64, reacts: u64) -> Outcome {
    let (mut a, _) = facing_boss(seed, level);
    let mut fighter = Fighter::new(seed, reacts);
    let mut outcome = Outcome { won: None, hits: 0, deaths: 0, slow: 0.0 };
    let mut took = Vec::new();
    for t in 0..180 * seconds {
        let input = fighter.input(&a, t);
        let start = Instant::now();
        let (events, progress) = a.step(input);
        took.push(start.elapsed().as_secs_f64() * 1e3);
        outcome.hits += events.hit as u32;
        if std::env::var("WATCH").is_ok() && (events.hit || t % 180 == 0) {
            let (b, p) = (boss_at(&a), a.arena.player());
            let harm: Vec<String> = a
                .arena
                .boss()
                .unwrap()
                .to_break()
                .map(|i| format!("{:.2}", a.arena.structures()[i].damage()))
                .collect();
            println!(
                "{:.1} s {} {} at {:?} from it, {:?}, {harm:?} fires {:?} toward {:?}",
                t as f32 / 180.0,
                if events.hit { "HIT" } else { "" },
                if a.arena.is_held() { "held" } else { "" },
                ((p.x - b.0) as i32, (p.y - b.1) as i32),
                a.arena.boss().map(|b| match b.mood {
                    crate::boss::Mood::Fighting(crate::boss::Act::Kit(play)) => play.step as i32,
                    _ => -1,
                }),
                input.fire,
                ((input.aim.0 * 100.0) as i32, (input.aim.1 * 100.0) as i32)
            );
        }
        if progress.came_back {
            outcome.deaths += 1;
            a.go_to_boss();
        }
        if progress.completed {
            outcome.won = Some(t as f32 / 180.0);
            break;
        }
    }
    took.sort_by(f64::total_cmp);
    outcome.slow = took[took.len() * 99 / 100];
    outcome
}

#[test]
#[ignore = "a report, to read: one boss at a time"]
fn trial() {
    for level in levels_with_a_boss() {
        println!("level {level}: {:?}", boss_of(level).unwrap());
        // Three at once: the waves share the machine between them.
        for idler in IDLERS {
            let games: Vec<(u32, f32)> = std::thread::scope(|s| {
                let games: Vec<_> = (1..4).map(|seed| s.spawn(move || hits_of(seed, level, idler, 20))).collect();
                games.into_iter().map(|g| g.join().unwrap()).collect()
            });
            let hits: Vec<u32> = games.iter().map(|g| g.0).collect();
            // Two at the least: one may be bad luck.
            let peace = if hits.iter().any(|&h| h < 2) { "   <- IN PEACE" } else { "" };
            let stopped = games.iter().map(|g| g.1).fold(0.0, f32::max);
            let peace = if stopped > 3.0 { format!("{peace}   (stopped {stopped:.0} s)") } else { peace.to_owned() };
            println!("  {idler:?}: {hits:?} hits in 20 s{peace}");
        }
        for seed in 1..5 {
            let o = fight(seed, level, 150);
            let hard = if o.won.is_none() || o.deaths > 1 { "   <- TOO HARD" } else { "" };
            println!("  fight {seed}: {o:?} (hull {PLAYER_HULL}){hard}");
        }
    }
}

/// Where everything is, second by second, for one fixed list of inputs: what a change
/// that should change nothing is compared by, before and after, with the same compiler.
#[test]
#[ignore = "a trace, to compare before and after a change"]
fn trace() {
    use std::hash::{Hash, Hasher};
    let of = |level: u32| {
        let (mut a, _) = facing_boss(3, level);
        let mut fighter = Fighter::new(3, reaction());
        let inside = (a.arena.player().x, a.arena.player().y);
        let mut line = String::new();
        let mut all = std::hash::DefaultHasher::new();
        for t in 0..180 * 40u64 {
            let mut input = fighter.input(&a, t);
            input.bomb = t == 180 * 20;
            // Out of the room for a while, too: it goes home.
            if t == 180 * 28 {
                a.arena.move_player_to(middle(
                    a.path.rooms.iter().rev().find(|r| r.kind != RoomKind::End).unwrap().bounds,
                ));
            }
            if t == 180 * 34 {
                a.arena.move_player_to(inside);
            }
            // A limb, then all of them, then all the rest.
            let whole = a.arena.boss().unwrap();
            let armor = whole.parts(Role::Armor).filter(|&i| !a.arena.structures()[i].is_broken());
            let has_armor = armor.count() > 0;
            let limbs = || a.arena.boss().unwrap().parts(Role::Limb).collect::<Vec<_>>();
            let broken: Vec<usize> = match t {
                1800 => limbs().into_iter().take(1).collect(),
                6480 => limbs(),
                // But for one with nothing else: broken from outside, it would act once more
                // with no part left.
                6840 if has_armor => a.arena.boss().unwrap().to_break().collect(),
                _ => Vec::new(),
            };
            broken.into_iter().for_each(|i| {
                a.arena.break_part(i);
            });
            a.step(input);
            a.arena.add_hull(1);
            let p = a.arena.player();
            (p.x.to_bits(), p.y.to_bits()).hash(&mut all);
            for s in a.arena.structures() {
                (s.bounds(), s.is_broken(), s.damage().to_bits(), s.is_aloft()).hash(&mut all);
            }
            for q in a.arena.projectiles() {
                (q.at.0.to_bits(), q.at.1.to_bits()).hash(&mut all);
            }
            if t % 360 == 359 {
                line += &format!(" {:04x}", all.finish() & 0xffff);
            }
        }
        format!("{level}:{line}")
    };
    let levels: Vec<u32> = levels_with_a_boss().collect();
    for some in levels.chunks(3) {
        let lines: Vec<String> = std::thread::scope(|s| {
            let games: Vec<_> = some.iter().map(|&level| s.spawn(move || of(level))).collect();
            games.into_iter().map(|g| g.join().unwrap()).collect()
        });
        println!("TRACE {}", lines.join("\nTRACE "));
    }
}

/// `WATCH=1 BOSS_LEVEL=22 cargo test --release one_fight -- --ignored --nocapture`: one fight,
/// told second by second.
#[test]
#[ignore = "a tool: one fight, told"]
fn one_fight() {
    let level = std::env::var("BOSS_LEVEL").ok().and_then(|l| l.parse().ok()).expect("BOSS_LEVEL=n");
    println!("{:?}", fight(1, level, 90));
}
