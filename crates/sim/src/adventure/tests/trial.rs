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
use std::f32::consts::{FRAC_PI_2, PI};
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

pub(super) fn room_of(a: &Adventure) -> Rect {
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
pub(super) struct Fighter {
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
    pub(super) fn new(seed: u64, reacts: u64) -> Self {
        Self { rng: Rng::new(seed), off: 0.0, way: 1.0, was: (0.0, 0.0), reacts, harm: (0.0, 0) }
    }

    /// What they fire at, with which cannons, and from where.
    fn aims(&self, a: &Adventure) -> ((f32, f32), [bool; 2], (f32, f32)) {
        if let Some(trick) = knows(a) {
            return trick;
        }
        let (arena, boss) = (&a.arena, a.arena.boss().unwrap());
        let (st, p, c) = (arena.structures(), arena.player(), boss_at(a));
        let away = |q: (f32, f32)| (q.0 - p.x).hypot(q.1 - p.y);
        let nearest =
            |all: Vec<usize>| all.into_iter().min_by(|&i, &j| away(st[i].center()).total_cmp(&away(st[j].center())));
        let standing = |role: Role| boss.parts(role).filter(|&i| !st[i].is_broken()).collect::<Vec<_>>();
        let open = |all: Vec<usize>| all.into_iter().filter(|&i| !arena.is_sheltered(i)).collect::<Vec<_>>();
        // A bare stump first: it would grow back.
        let bare = if boss.has_necks() || boss.kind().name() == "THE RAT KING" {
            nearest(open(standing(Role::Core)))
        } else {
            None
        };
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
        // Her road, at their feet: red cuts it.
        if boss.kind().name() == "SKOLL AND HATI"
            && let Some((from, ..)) = arena.runs()
            && arena.boss_body(1).is_some_and(|b| b.0 == from)
        {
            return (from, [false, true], (p.x, p.y));
        }
        // Past the end of the rank that nobody covers, beside it.
        if boss.kind().name() == "THE SNOW QUEEN"
            && let (Some(end), Some(first)) = (
                (1..9).rev().find(|&b| arena.rank(b..b + 1).len() == 1),
                (1..9).find(|&b| arena.rank(b..b + 1).len() == 1),
            )
        {
            let (at, angle) = arena.boss_body(end).expect("a flake");
            // Drawn downward: its right is on the left of who looks at the drawing.
            let (ux, uy) = (-angle.cos(), -angle.sin());
            let along = if first == end {
                (ux, uy)
            } else {
                let other = arena.boss_body(first).expect("a flake").0;
                let far = (at.0 - other.0).hypot(at.1 - other.1).max(1.0);
                ((at.0 - other.0) / far, (at.1 - other.1) / far)
            };
            let q = st[target].center();
            let color = st[target].color();
            let red = color == Some(SHOT_LEVELS[2]);
            let blue = color == Some(SHOT_LEVELS[0]);
            return (q, [!red, !blue], (q.0 + 42.0 * along.0, q.1 + 42.0 * along.1));
        }
        // The lake she sits behind: cold first, all of it; then red through it.
        if boss.kind().name() == "THE SNOW QUEEN" && boss.named("heart").any(|i| i == target) {
            let c = middle(room_of(a));
            let near = |w: &(f32, f32)| (w.0 - c.0).hypot(w.1 - c.1) < 60.0;
            let water = arena.ice().filter(|b| !b.frozen).map(|b| middle(b.bounds)).filter(near).collect::<Vec<_>>();
            let far = away(c).max(1.0);
            let from = (c.0 + 80.0 * (p.x - c.0) / far, c.1 + 80.0 * (p.y - c.1) / far);
            if water.len() > 80 {
                // Here and there, a while each.
                return (water[(arena.tick() / 70) as usize * 37 % water.len()], [true, false], from);
            }
            return (st[target].center(), [false, true], from);
        }
        // Ice before her bow, where it will be, from the bank it goes to.
        if boss.kind().name() == "NAGLFAR"
            && boss.to_break().all(|i| st[i].is_broken() || arena.is_sheltered(i) || boss.named("oar").any(|o| o == i))
            && let Some(((x, y), turned)) = arena.boss_body(0)
        {
            let angle = match boss.facing() {
                Side::Bottom => FRAC_PI_2,
                Side::Top => -FRAC_PI_2,
                Side::Left => PI,
                Side::Right => 0.0,
            } + turned;
            let bow = (x + 150.0 * angle.cos(), y + 150.0 * angle.sin());
            let room = room_of(a);
            let c = middle(room);
            let out = ((bow.0 - c.0) / 170.0, (bow.1 - c.1) / 120.0);
            let from = if out.0.abs() > out.1.abs() {
                (if out.0 > 0.0 { room.2 as f32 - 12.0 } else { room.0 as f32 + 12.0 }, bow.1)
            } else {
                (bow.0, if out.1 > 0.0 { room.3 as f32 - 12.0 } else { room.1 as f32 + 12.0 })
            };
            return (bow, [true, false], from);
        }
        // To the isle, by a bridge of theirs; then before the mouth of the well.
        if boss.kind().name() == "THE GIANT WITHOUT A HEART" {
            let (q, c) = (st[target].center(), middle(room_of(a)));
            let side = if q.0 < c.0 { 1.0 } else { -1.0 };
            let mouth = (q.0 + side * 44.0, q.1);
            if arena.dry_way((p.x, p.y), mouth) < away(mouth) - 6.0 {
                // From the bank right above it, or below.
                let bank = if p.y < c.1 { -1.0 } else { 1.0 };
                return (mouth, [true, false], (mouth.0, c.1 + bank * 90.0));
            }
            let red = st[target].color() == Some(SHOT_LEVELS[2]);
            let blue = st[target].color() == Some(SHOT_LEVELS[0]);
            return (q, [!red, !blue], mouth);
        }
        // Between its halves, in the middle, until they stick.
        if boss.kind().name() == "THE MAGNETIC MOUNTAIN" && arena.is_sheltered(target) {
            return (c, [false; 2], middle(room_of(a)));
        }
        // Out of a bell of their own; blue on his while it glows; its color once it is cold.
        if boss.kind().name() == "THE GLASSBLOWER"
            && let crate::boss::Mood::Fighting(crate::boss::Act::Kit(play)) = boss.mood
        {
            if play.bare[0] > 0 {
                return ((p.x + 20.0, p.y), [true, false], (p.x, p.y));
            }
            let q = arena.boss_body(0).map_or(c, |b| b.0);
            let far = away(q).max(1.0);
            let from = (q.0 + 80.0 * (p.x - q.0) / far, q.1 + 80.0 * (p.y - q.1) / far);
            match play.notes[0] {
                4 => {
                    let angle = arena.front_of(0);
                    let from = (q.0 + 92.0 * angle.cos(), q.1 + 92.0 * angle.sin());
                    return ((q.0 + 14.0 * angle.cos(), q.1 + 14.0 * angle.sin()), [true, true], from);
                }
                1..=3 if play.notes[1] > 0 => return (q, [true, false], from),
                _ => {}
            }
        }
        // What hands do not cover; else red on the dust that will let the right voice by.
        if boss.kind().name() == "THE COLOSSI OF MEMNON" {
            let is_seen = |i: &usize| {
                let b = st[*i].bounds();
                (b.2 - b.0) * (b.3 - b.1) > 300 && !arena.is_sheltered(*i)
            };
            let all: Vec<usize> = boss.to_break().filter(|&i| !st[i].is_broken()).filter(is_seen).collect();
            let m = middle(room_of(a));
            if let Some(i) = nearest(all) {
                let (q, color) = (st[i].center(), st[i].color());
                let far = (m.0 - q.0).hypot(m.1 - q.1).max(1.0);
                let from = (q.0 + 60.0 * (m.0 - q.0) / far, q.1 + 60.0 * (m.1 - q.1) / far);
                return (q, [color != Some(SHOT_LEVELS[2]), color != Some(SHOT_LEVELS[0])], from);
            }
            if let crate::boss::Mood::Fighting(crate::boss::Act::Kit(play)) = boss.mood {
                use crate::arena::{Dust, SandState};
                let dust = if play.notes[0] == 1 { Dust::Red } else { Dust::Blue };
                let heaps = arena.sand().filter(|s| s.dust == dust && s.state == SandState::Heap);
                let bed = heaps.map(|s| middle(s.bounds)).min_by(|a, b| away(*a).total_cmp(&away(*b)));
                if let Some(q) = bed {
                    let far = away(q).max(1.0);
                    return (q, [false, true], (q.0 + 45.0 * (p.x - q.0) / far, q.1 + 45.0 * (p.y - q.1) / far));
                }
            }
            return (m, [false; 2], (p.x, p.y));
        }
        // A heart whose pane lets its color by.
        if boss.kind().name() == "THE MAGIC LANTERN" {
            let angle = arena.front_of(0);
            let lets_by = |&i: &usize| {
                let q = st[i].center();
                let pane = arena.panes().iter().min_by(|a, b| {
                    let far = |p: &crate::arena::Pane| {
                        let (y, x0, x1) = p.runs[p.runs.len() / 2];
                        ((x0 + x1) as f32 / 2.0 - q.0).hypot(y as f32 - q.1)
                    };
                    far(a).total_cmp(&far(b))
                });
                match (pane.map(|p| p.dust), st[i].color()) {
                    (Some(crate::arena::Dust::Red), Some(l)) => l == SHOT_LEVELS[2],
                    (Some(crate::arena::Dust::Blue), Some(l)) => l == SHOT_LEVELS[0],
                    _ => true,
                }
            };
            let hearts: Vec<usize> = standing(Role::Core).into_iter().filter(lets_by).collect();
            if let Some(i) = nearest(hearts).or_else(|| nearest(standing(Role::Core))) {
                let (q, color) = (st[i].center(), st[i].color());
                let fire = [color != Some(SHOT_LEVELS[2]), color != Some(SHOT_LEVELS[0])];
                return (q, fire, (q.0 + 62.0 * angle.cos(), q.1 + 62.0 * angle.sin()));
            }
        }
        // The gap in its wall first; then red on it, until what it holds is bare.
        if boss.kind().name() == "THE SIMOOM"
            && let Some(whirl) = arena.whirl_of_sand()
        {
            if let Some(gust) = arena.wall_of_wind() {
                return (whirl.at, [false, true], (p.x, gust.gap.0));
            }
            if !whirl.thin {
                let ((x, y), far) = (whirl.at, away(whirl.at).max(1.0));
                return ((x, y), [false, true], (x + 90.0 * (p.x - x) / far, y + 90.0 * (p.y - y) / far));
            }
        }
        // Its neck, from its open side, until time stands still; then what is bare.
        if boss.kind().name() == "THE HOURGLASS" {
            let bare = nearest(open(standing(Role::Core)));
            let neck = boss.parts(Role::Limb).next().filter(|&i| !arena.is_sheltered(i));
            if let Some(i) = bare.or(neck) {
                let (q, color) = (st[i].center(), st[i].color());
                let fire = [color != Some(SHOT_LEVELS[2]), color != Some(SHOT_LEVELS[0])];
                let angle = arena.boss_body(0).map_or(0.0, |b| b.1) + FRAC_PI_2;
                let (dx, dy) = (q.0 - c.0, q.1 - c.1);
                let far = dx.hypot(dy).max(1.0);
                let way = match color {
                    Some(l) if l == SHOT_LEVELS[2] => (angle.cos(), angle.sin()),
                    Some(l) if l == SHOT_LEVELS[1] => (-angle.cos(), -angle.sin()),
                    _ => (dx / far, dy / far),
                };
                return (q, fire, (q.0 + 56.0 * way.0, q.1 + 56.0 * way.1));
            }
        }
        // The heap round its sting: red.
        if boss.kind().name() == "THE SCORPION"
            && let Some(((x, y), _, false)) = arena.heap_round_the_sting()
        {
            let far = (p.x - x).hypot(p.y - y).max(1.0);
            return ((x, y), [false, true], (x + 60.0 * (p.x - x) / far, y + 60.0 * (p.y - y) / far));
        }
        // Its ball: red until it is glass, then blue; but what is bare on its back first.
        if boss.kind().name() == "THE DUNG BEETLE"
            && let Some(((x, y), radius, glass)) = arena.ball()
        {
            let far = (p.x - x).hypot(p.y - y).max(1.0);
            let from = radius + 38.0;
            return (
                (x, y),
                [glass.is_some(), glass.is_none()],
                (x + from * (p.x - x) / far, y + from * (p.y - y) / far),
            );
        }
        // The one that has a shade.
        if boss.kind().name() == "THE MIRAGE" {
            let feet = open(standing(Role::Core));
            let Some(i) = nearest(feet) else { return (c, [false; 2], (p.x, p.y)) };
            let (q, color) = (st[i].center(), st[i].color());
            return (q, [color != Some(SHOT_LEVELS[2]), color != Some(SHOT_LEVELS[0])], (q.0, q.1 + 50.0));
        }
        // The shell it is in, not those it left; its belly first, while it runs.
        if boss.kind().name() == "THE HERMIT CRAB" {
            let belly = boss.named("belly").find(|&i| !arena.is_sheltered(i));
            let at = arena.boss_body(0).map_or(c, |b| b.0);
            let apart = |i: &usize| (st[*i].center().0 - at.0).hypot(st[*i].center().1 - at.1);
            let house = open(standing(Role::Limb)).into_iter().min_by(|i, j| apart(i).total_cmp(&apart(j)));
            if let Some(i) = belly.or(house) {
                let (q, color) = (st[i].center(), st[i].color());
                let from = away(q).max(1.0);
                let from = (q.0 + 60.0 * (p.x - q.0) / from, q.1 + 60.0 * (p.y - q.1) / from);
                return (q, [color != Some(SHOT_LEVELS[2]), color != Some(SHOT_LEVELS[0])], from);
            }
        }
        // His children, before they are there: each by its color.
        if boss.kind().name() == "THE SNOWMAN" {
            let children = arena.porters_at().filter(|&(q, _)| (q.0 - c.0).hypot(q.1 - c.1) < 110.0);
            let near = |q: (f32, f32)| (q.0 - c.0).hypot(q.1 - c.1);
            if let Some((q, color)) = children.min_by(|a, b| near(a.0).total_cmp(&near(b.0))) {
                let far = away(q).max(1.0);
                let from = (q.0 + 50.0 * (p.x - q.0) / far, q.1 + 50.0 * (p.y - q.1) / far);
                return (q, [color != SHOT_LEVELS[2], color != SHOT_LEVELS[0]], from);
            }
        }
        // Ice for her to slip on: the nearest water that is not, cold enough from there.
        if boss.kind().name() == "THE FOX OF THE NORTHERN LIGHTS" && !arena.boss_has("tip") | !arena.boss_has("ring") {
            let water = arena.ice().filter(|b| !b.frozen).map(|b| middle(b.bounds));
            let shut = boss.named("flank").any(|i| arena.is_sheltered(i));
            if let Some(w) = water.filter(|_| shut).min_by(|&a, &b| away(a).total_cmp(&away(b))) {
                let far = away(w).max(1.0);
                return (w, [true, false], (w.0 + 40.0 * (p.x - w.0) / far, w.1 + 40.0 * (p.y - w.1) / far));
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
        if let Some(way) = super::fair_bots::keeps_to(a) {
            return Some(way);
        }
        // Who knows her lets the Magpie have what she comes for.
        let lets_it = |s: &&crate::arena::Strike| !(s.is_a_shove() && super::garden_bots::is_robbed_on_purpose(a));
        let seen = arena.strikes().iter().filter(|s| s.progress(tick) < 1.0 && s.seen_for(tick) >= self.reacts);
        for s in seen.filter(lets_it) {
            if s.zone.depth(at) > -8.0 {
                return Some(s.zone.way_out(at));
            }
        }
        if let Some(way) = super::storm_bots::off_the_live_ground(a, self.reacts) {
            return Some(way);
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
        for (from, to, half) in arena.all_runs() {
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
                // From its line, not from where they are: else they would turn back halfway.
                let more = (left(1.0) + aside) - (left(-1.0) - aside);
                let side = if aside.abs() < 0.5 * half && more.abs() > 2.0 { more > 0.0 } else { aside > 0.0 };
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

    pub(super) fn input(&mut self, a: &Adventure, t: u64) -> Input {
        if t.is_multiple_of(90) {
            self.off = (self.rng.unit() * 2.0 - 1.0) * 0.09;
        }
        let (mut target, mut fire, (mut gx, mut gy)) = self.aims(a);
        // Sand in between: a window first, from close by.
        if let Some(heap) = heap_before(a, target) {
            let p = a.arena.player();
            let far = (p.x - heap.0).hypot(p.y - heap.1).max(1.0);
            (gx, gy) = (heap.0 + 40.0 * (p.x - heap.0) / far, heap.1 + 40.0 * (p.y - heap.1) / far);
            (target, fire) = (heap, [false, true]);
        }
        let boss = a.arena.boss().unwrap();
        let harm = boss.every_part().map(|i| a.arena.structures()[i].damage()).sum::<f32>();
        if harm > self.harm.0 + 0.02 || harm < self.harm.0 - 0.02 {
            self.harm = (harm, t);
        }
        // Nothing gives way for a while: they try red, then blue, for a second.
        let stuck = t - self.harm.1;
        if stuck > 540 && stuck % 540 < 180 && knows(a).is_none() {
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
        let toward = if let Some(back) = back_in(a) {
            back
        } else if far < 4.0 {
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
        let action = super::wood_bots::acts(a) || super::silence_bots::acts(a);
        Input { move_dir: dodge.unwrap_or(toward), fire, aim: (aim.cos(), aim.sin()), action, ..Input::default() }
    }
}

/// Which way it is back through the door, for who strayed out of the boss's room.
fn back_in(a: &Adventure) -> Option<(f32, f32)> {
    let (p, room) = (a.arena.player(), room_of(a));
    let within = |v: f32, from: usize, to: usize| v.clamp(from as f32 + 14.0, to as f32 - 14.0);
    let is_in = (room.0 as f32..room.2 as f32).contains(&p.x) && (room.1 as f32..room.3 as f32).contains(&p.y);
    let end = a.path.rooms.iter().position(|r| r.kind == RoomKind::End)?;
    let gate = middle(a.path.passages.iter().find(|g| g.to == end)?.gate);
    let inside = (within(gate.0, room.0, room.2), within(gate.1, room.1, room.3));
    let long = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1).max(1.0);
    let to = if long((p.x, p.y), inside) < long(gate, inside) + 2.0 { inside } else { gate };
    let far = long((p.x, p.y), to);
    (!is_in).then_some(((to.0 - p.x) / far, (to.1 - p.y) / far))
}

/// The first heap of sand on the way from the player to there.
fn heap_before(a: &Adventure, to: (f32, f32)) -> Option<(f32, f32)> {
    let p = a.arena.player();
    let heaps: Vec<Rect> =
        a.arena.sand().filter(|s| s.state == crate::arena::SandState::Heap).map(|s| s.bounds).collect();
    let far = (to.0 - p.x).hypot(to.1 - p.y);
    let on = |k: usize| (p.x + (to.0 - p.x) * k as f32 / far, p.y + (to.1 - p.y) * k as f32 / far);
    let holds = |(x, y): (f32, f32)| {
        let holds = |b: &&Rect| (b.0 as f32..b.2 as f32).contains(&x) && (b.1 as f32..b.3 as f32).contains(&y);
        heaps.iter().find(holds).map(|&b| middle(b))
    };
    (0..far as usize).step_by(2).find_map(|k| holds(on(k)))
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
        // Every second, or every so many ticks.
        let every = std::env::var("WATCH").ok().map(|w| w.parse().ok().filter(|&w| w > 1).unwrap_or(180));
        if every.is_some_and(|every: u64| events.hit || t.is_multiple_of(every)) {
            let (b, p) = (boss_at(&a), a.arena.player());
            let harm: Vec<String> = a
                .arena
                .boss()
                .unwrap()
                .to_break()
                .map(|i| format!("{:.2}", a.arena.structures()[i].damage()))
                .collect();
            println!(
                "{:.1} s {} {} at {:?} from it, {:?} in the room, {:?}, {harm:?} fires {:?} toward {:?}",
                t as f32 / 180.0,
                if events.hit { "HIT" } else { "" },
                if a.arena.is_held() { "held" } else { "" },
                ((p.x - b.0) as i32, (p.y - b.1) as i32),
                ((p.x - middle(room_of(&a)).0) as i32, (p.y - middle(room_of(&a)).1) as i32),
                a.arena.boss().map(|b| match b.mood {
                    crate::boss::Mood::Fighting(crate::boss::Act::Kit(play)) => play.step as i32,
                    _ => -1,
                }),
                (
                    knows(&a).map(|t| ((t.2.0 - middle(room_of(&a)).0) as i32, (t.2.1 - middle(room_of(&a)).1) as i32)),
                    input.move_dir,
                    input.fire
                ),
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
/// told second by second; `BOSS_SEED=3` for another.
#[test]
#[ignore = "a tool: one fight, told"]
fn one_fight() {
    let level = std::env::var("BOSS_LEVEL").ok().and_then(|l| l.parse().ok()).expect("BOSS_LEVEL=n");
    let seed = std::env::var("BOSS_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    let seconds = std::env::var("SECONDS").ok().and_then(|s| s.parse().ok()).unwrap_or(90);
    println!("{:?}", fight(seed, level, seconds));
}

/// `BOSS_LEVEL=88 cargo test --release from_where -- --ignored --nocapture`: how much of each part the shots
/// that suit it take in a second, from all round, as the boss lies open: in tenths of all it has, by fifteen
/// degrees from its front; from 48 cells, then 66, then 84.
#[test]
#[ignore = "a tool: from where a part is hurt"]
fn from_where() {
    let level = std::env::var("BOSS_LEVEL").ok().and_then(|l| l.parse().ok()).expect("BOSS_LEVEL=n");
    let aside = std::env::var("ASIDE").ok().and_then(|l| l.parse().ok()).unwrap_or(0);
    let (mut a, _) = facing_boss(1, level);
    let parts: Vec<usize> = a.arena.boss().unwrap().to_break().collect();
    for (k, &part) in parts.iter().enumerate() {
        parts[..k]
            .iter()
            .filter(|&&i| !a.arena.structures()[i].is_broken())
            .copied()
            .collect::<Vec<_>>()
            .into_iter()
            .for_each(|i| a.arena.break_part(i));
        let mut fighter = Fighter::new(1, 60);
        let is_open =
            |a: &Adventure| play_of(a).is_some_and(|p| p.aside() == Some(aside)) && !a.arena.is_sheltered(part);
        for t in 0..180 * 60 {
            let input = fighter.input(&a, t);
            a.step(input);
            a.arena.add_hull(1);
            if is_open(&a) {
                break;
            }
        }
        if !is_open(&a) {
            println!("{part}: never open");
            continue;
        }
        let color = a.arena.structures()[part].color().expect("a color");
        let fire = [color != SHOT_LEVELS[2], color != SHOT_LEVELS[0]];
        // What it takes at each place, while it stays as it is.
        let took = |a: &mut Adventure, by: f32, far: f32| {
            let mut all = 0.0;
            for t in 0..200 {
                a.arena.hold_the_step();
                let at = a.arena.structures()[part].center();
                let c = a.arena.boss_body(0).map_or(at, |b| b.0);
                let way = a.arena.boss_front(0) + by;
                let from = (c.0 + far * way.cos(), c.1 + far * way.sin());
                if !a.arena.fits(from.0, from.1) || !a.arena.is_in_the_room(from) {
                    return None;
                }
                if t == 0 {
                    a.arena.move_player_to(from);
                }
                let input = Input {
                    fire: if t < 150 { fire } else { [false; 2] },
                    aim: (at.0 - from.0, at.1 - from.1),
                    ..Input::default()
                };
                a.step(input);
                a.arena.add_hull(1);
                let now = a.arena.structures()[part].damage();
                if (60..150).contains(&t) {
                    all += now;
                }
                a.arena.make_whole(part);
            }
            Some(all * 2.0)
        };
        println!("part {part}, {color}:");
        for far in [48.0, 66.0, 84.0] {
            let all = (0..24).map(|n| took(&mut a, (n as f32 - 12.0) * std::f32::consts::PI / 12.0, far));
            let all: Vec<String> = all.map(|t| t.map_or(" --".into(), |t| format!("{:3.0}", 10.0 * t))).collect();
            println!("  {far:3}: {}", all.join(" "));
        }
    }
}

/// `BOSS_LEVEL=34 cargo test --release still_there -- --ignored --nocapture`: where its bodies go,
/// second by second, for someone who does nothing.
#[test]
#[ignore = "a tool: what it does, told"]
fn still_there() {
    let level = std::env::var("BOSS_LEVEL").ok().and_then(|l| l.parse().ok()).expect("BOSS_LEVEL=n");
    let (mut a, _) = facing_boss(1, level);
    let room = room_of(&a);
    let mut costs = std::collections::BTreeMap::new();
    for t in 0..180 * 40u64 {
        // `BREAK=blue ridge,...`: without these from the start.
        if t == 200 {
            for name in std::env::var("BREAK").unwrap_or_default().split(',') {
                let parts: Vec<usize> =
                    a.arena.boss().unwrap().parts.iter().filter(|p| p.name == name).map(|p| p.number).collect();
                parts.into_iter().for_each(|i| a.arena.break_part(i));
            }
        }
        let start = Instant::now();
        let hit = a.step(Input::default()).0.hit;
        let took = start.elapsed().as_secs_f64() * 1e3;
        a.arena.add_hull(1);
        if let crate::boss::Mood::Fighting(crate::boss::Act::Kit(play)) = a.arena.boss().unwrap().mood {
            costs.entry((play.stage, play.step)).or_insert_with(Vec::new).push(took);
        }
        if t % 60 != 0 && !hit {
            continue;
        }
        let there = |(x, y): (f32, f32)| ((x - room.0 as f32) as i32, (y - room.1 as f32) as i32);
        let boss = a.arena.boss().unwrap();
        let step = match boss.mood {
            crate::boss::Mood::Fighting(crate::boss::Act::Kit(play)) => {
                (play.stage as i32, play.step as i32, play.body)
            }
            _ => (-1, -1, 0),
        };
        let bodies = (0..boss.bodies.len()).filter_map(|b| a.arena.boss_body(b));
        let bodies: Vec<_> = bodies.map(|(at, turned)| (there(at), (turned.to_degrees()) as i32)).collect();
        let p = a.arena.player();
        let ice = a.arena.ice().filter(|i| i.frozen).count();
        println!(
            "{:5.1} {}{step:?} me {:?} {bodies:?} ice {ice}",
            t as f32 / 180.0,
            if hit { "HIT " } else { "" },
            there((p.x, p.y))
        );
    }
    for (step, mut all) in costs {
        all.sort_by(f64::total_cmp);
        let at = |share: usize| all[(all.len() - 1) * share / 100];
        println!("COST {step:?}: {:.2} ms, one in ten {:.2}, the slowest {:.2}", at(50), at(90), at(100));
    }
}

/// Only the fights: with the trick, and with `PLAIN=1` without it.
#[test]
#[ignore = "a report, to read: one boss at a time"]
fn duels() {
    for level in levels_with_a_boss() {
        // Without the trick it is long: fewer of them.
        let (seeds, seconds) = if std::env::var("PLAIN").is_ok() { (1..3, 130) } else { (1..5, 110) };
        for seed in seeds {
            println!("  fight {seed}: {:?}", fight(seed, level, seconds));
        }
    }
}

/// What who knows the trick of this boss does now, if there is one.
fn knows(a: &Adventure) -> Option<super::storm_bots::Aim> {
    super::storm_bots::trick(a)
        .or_else(|| super::fair_bots::trick(a))
        .or_else(|| super::wood_bots::trick(a))
        .or_else(|| super::garden_bots::trick(a))
        .or_else(|| super::silence_bots::trick(a))
}
