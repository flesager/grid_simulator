// SPDX-License-Identifier: GPL-3.0-or-later
//! The Carousel, level 69: eight beasts of wood round a boiler, their cloths down over what can be hurt.
//! Whoever stands on a brake stops it, and all is bare; but from there one hits nothing. The late one can
//! stand there. Once four beasts are down, the door of the boiler shows.

use super::{Besides, Laid, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, strip};
use crate::arena::{Arena, Events, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of, speck};
use crate::footprint::Side;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const DOOR: &str = "door of the boiler";
/// What each beast hides, by body, from 1; a dragon has nothing. Clockwise, from the first horse.
const HIDDEN: [Option<&str>; COUNT] = [
    Some("horse"),
    Some("cock"),
    None,
    Some("second horse"),
    Some("second cock"),
    Some("third horse"),
    None,
    Some("pig"),
];
const WOOD: [&str; COUNT] = ["wood 1", "wood 2", "dragon", "wood 4", "wood 5", "wood 6", "second dragon", "wood 8"];
const KINDS: [Kind; COUNT] =
    [Kind::Horse, Kind::Cock, Kind::Dragon, Kind::Horse, Kind::Cock, Kind::Horse, Kind::Dragon, Kind::Pig];
const COUNT: usize = 8;
/// In the order of `Play::acts`: those that hide something, then the door.
const OPEN: &[&str] = &["horse", "cock", "second horse", "second cock", "third horse", "pig", DOOR];

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Horse,
    Cock,
    Dragon,
    Pig,
}

impl Kind {
    const fn letter(self) -> char {
        match self {
            Kind::Horse => 'g',
            Kind::Cock => 'b',
            Kind::Pig | Kind::Dragon => 'r',
        }
    }

    /// The point of its drawing: the foot of its pole.
    const fn point(self) -> (usize, usize) {
        match self {
            Kind::Horse => (18, 24),
            Kind::Cock => (21, 26),
            Kind::Dragon => (18, 34),
            Kind::Pig => (22, 23),
        }
    }

    const fn size(self) -> (usize, usize) {
        match self {
            Kind::Horse => (31, 55),
            Kind::Cock => (42, 53),
            Kind::Dragon => (36, 66),
            Kind::Pig => (38, 54),
        }
    }
}

fn strength(letter: char) -> f32 {
    match letter {
        'g' => 34.0,
        'b' => 23.0,
        _ => 9.5,
    }
}

fn beast(k: usize, within: crate::structure::Rect, on: usize) -> Vec<Piece> {
    let wood = Piece::new(WOOD[k], '#', within, Role::Armor).of_body(on);
    match HIDDEN[k] {
        Some(name) => {
            vec![Piece::new(name, KINDS[k].letter(), within, Role::Limb).of_body(on), wood.hanging_on(name)]
        }
        None => vec![wood],
    }
}

macro_rules! shape {
    ($file:literal) => {
        include_str!(concat!("../../../../../art/monsters/boss-carousel/", $file, ".txt"))
    };
}

/// With a speck of what the cloth hides, so that the parts are the same.
macro_rules! with_a_speck {
    ($($name:ident $letter:literal;)*) => {
        $(fn $name(rows: &[&str]) -> Vec<String> {
            let mut all: Vec<String> = rows.iter().map(|r| r.replace($letter, "#")).collect();
            speck(&mut all, $letter);
            all
        })*
    };
}
with_a_speck! {
    green 'g';
    blue 'b';
    red 'r';
}

macro_rules! beasts {
    ($($name:ident $k:literal $reads:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || Blueprint {
                in_order: true,
                reads: $reads,
                pivots: vec![{
                    let (x, y) = KINDS[$k].point();
                    (x as f32, y as f32)
                }],
                ..Blueprint::new(shape!($file), beast($k, ALL, 0), strength)
            },
            ..PLAIN
        };)*
    };
}
beasts! {
    HORSE_DOWN 0 green "shape-horse";
    HORSE_LOOSE 0 green "shape-horse-loose";
    COCK_DOWN 1 blue "shape-cock";
    COCK_LOOSE 1 blue "shape-cock-loose";
    HORSE_2_DOWN 3 green "shape-horse";
    HORSE_2_LOOSE 3 green "shape-horse-loose";
    COCK_2_DOWN 4 blue "shape-cock";
    COCK_2_LOOSE 4 blue "shape-cock-loose";
    HORSE_3_DOWN 5 green "shape-horse";
    PIG_DOWN 7 red "shape-pig";
}
static BOILER_SHUT: Recipe = Recipe {
    blueprint: || Blueprint {
        in_order: true,
        reads: red,
        pivots: vec![(27.0, 22.0)],
        ..Blueprint::new(shape!("shape-boiler"), of_the_boiler(ALL), strength)
    },
    ..PLAIN
};
const CLOTH_UP: usize = 0;
const CLOTH_DOWN: usize = 1;
const LOOSE: usize = 2;

fn of_the_boiler(within: crate::structure::Rect) -> Vec<Piece> {
    vec![
        Piece::new(DOOR, 'r', within, Role::Core),
        Piece::new("boiler", '#', within, Role::Armor),
        Piece::new("mirrors", 'm', within, Role::Armor),
    ]
}

/// The drawing of all of it: the boiler, and the beasts round it, apart from each other.
const SIZE: (usize, usize) = (190, 200);
const BOILER: ((usize, usize), (usize, usize)) = ((27, 22), (95, 100));
const AT: [(usize, usize); COUNT] =
    [(150, 40), (150, 105), (150, 160), (90, 170), (40, 160), (30, 100), (30, 40), (90, 30)];

fn corner_of(k: usize) -> crate::structure::Rect {
    let ((x, y), (px, py), (w, h)) = (AT[k], KINDS[k].point(), KINDS[k].size());
    (x - px, y - py, x - px + w, y - py + h)
}

pub(crate) static CAROUSEL: Recipe = Recipe {
    name: "THE CAROUSEL",
    epithet: "everything comes round again",
    blueprint: || {
        let mut pieces = of_the_boiler((68, 78, 122, 127));
        (0..COUNT).for_each(|k| pieces.extend(beast(k, corner_of(k), k + 1)));
        let point = |(x, y): (usize, usize)| (x as f32, y as f32);
        Blueprint {
            in_order: true,
            reads: |boiler| {
                let mut all = Canvas::new(SIZE);
                all.lay(boiler, BOILER.0, BOILER.1);
                for (kind, at) in KINDS.iter().zip(AT) {
                    let shape = match kind {
                        Kind::Horse => shape!("shape-horse-up"),
                        Kind::Cock => shape!("shape-cock-up"),
                        Kind::Pig => shape!("shape-pig-up"),
                        Kind::Dragon => shape!("shape-dragon"),
                    };
                    all.lay(&rows_of(shape), kind.point(), at);
                }
                all.rows()
            },
            pivots: std::iter::once(point(BOILER.1)).chain(AT.map(point)).collect(),
            ..Blueprint::new(shape!("shape-boiler-open"), pieces, strength)
        }
    },
    medal: Some(shape!("shape")),
    poses: &[
        (0, &BOILER_SHUT),
        (1, &HORSE_DOWN),
        (1, &HORSE_LOOSE),
        (2, &COCK_DOWN),
        (2, &COCK_LOOSE),
        (4, &HORSE_2_DOWN),
        (4, &HORSE_2_LOOSE),
        (5, &COCK_2_DOWN),
        (5, &COCK_2_LOOSE),
        (6, &HORSE_3_DOWN),
        (8, &PIG_DOWN),
    ],
    stages: &[Stage { standing: 0, pace: 1.0, steps: &[TURNS, STEAM, TURNS, LETS_GO, TURNS, STEAM, TURNS, FASTER] }],
    only_cores: true,
    drawn: Some(Side::Bottom),
    in_turn: OPEN,
    room: RoomOf {
        fair: true,
        larger: true,
        // A board before each brake.
        storm: &[strip(Laid::Post, (-15, -5), (-14, 5)), strip(Laid::Post, (14, -5), (15, 5))],
        brakes: &[(-104.0, 0.0), (104.0, 0.0)],
        ..NO_SHELTER
    },
    rule: Some(turns_round),
    besides: Some(|play, _| Besides::Disc(play.notes[0] as f32 * STEP)),
    ..PLAIN
};

const TURNS: Step = Step { lasts: 330, moves: Move::Rule(0), does: &[], open: OPEN, warns: false, yields: false };
const STEAM: Step = Step { lasts: 230, moves: Move::Rule(1), warns: true, ..TURNS };
/// One of its beasts leaves its pole, runs, and comes back.
const LETS_GO: Step = Step { lasts: 700, moves: Move::Rule(2), warns: true, ..TURNS };
/// It speeds up: right against it, or far away.
const FASTER: Step = Step { lasts: 520, moves: Move::Rule(3), warns: true, ..TURNS };

/// How far the beasts are from the middle; a step of their turn, every so many ticks.
const ORBIT: f32 = 58.0;
const EVERY: u64 = 5;
const STEP: f32 = TAU / 240.0;
const SHOWS: u64 = 171;
const LANE: f32 = 17.0;
/// The boiler from its middle.
const BOILER_WIDE: f32 = 26.0;
/// The two circles the ring is between, how often, and how far apart.
const RING: (f32, f32) = (90.0, 120.0);
const RING_WARNS: u64 = 216;
const RINGS: [u64; 3] = [0, 126, 252];
/// What a jolt takes off each of three beasts, or off the door.
const JOLT: f32 = 0.12;
/// The cloth of who passes the music box lifts, at the top: within so much of it.
const LIFTS: f32 = 0.32;
/// How long somebody has to stand on a brake for it to grip.
const GRIPS: u64 = 60;
/// How long the ship may stand on a brake before the steam comes there.
const PATIENCE: i32 = 468;
/// For how long the door is ajar after steam.
const AJAR: u64 = 270;
/// How fast a loose beast runs, and comes back.
const RUNS: f32 = 1.2;
const COMES_BACK: f32 = 0.7;
const EMBER: Shot = Shot { color: 2, speed: 0.8, radius: 5.0, waits: 0, bounces: 0 };

fn standing(arena: &Arena, k: usize) -> bool {
    HIDDEN[k].is_none_or(|name| arena.stands(name))
}

/// `notes`: how far it turned, in steps; whether it was stopped a tick ago; for how long the ship has
/// stood on a brake; the beast that is loose, from 1. `each[0].until`: that the door is ajar for;
/// `each[1]`: what the loose one does; `each[2].from`: for how long somebody has
/// stood on a brake. `aimed`, `left`: where it runs to, and where it is.
fn turns_round(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let step = CAROUSEL.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let c = arena.point_of(0);
    let (stopped, by_the_ship) = arena.on_the_brakes();
    // Who only flies over a brake does not stop it.
    play.each[2].from = if stopped { play.each[2].from + 1 } else { 0 };
    let stopped = play.each[2].from > GRIPS && step.is_some();
    let left: Vec<usize> = (0..COUNT).filter(|&k| HIDDEN[k].is_some() && standing(arena, k)).collect();
    let shows_the_door = left.len() <= 2;

    if stopped && play.notes[1] == 0 {
        // It jolts.
        for &k in left.iter().take(if shows_the_door { 1 } else { 3 }) {
            arena.wear_down(HIDDEN[k].expect("one that hides something"), JOLT, events);
        }
        if shows_the_door {
            arena.wear_down(DOOR, JOLT, events);
        }
    }
    play.notes[1] = i32::from(stopped);
    play.notes[2] = if by_the_ship { play.notes[2] + 1 } else { 0 };

    let loose = (play.notes[3] - 1).max(-1);
    let way = if shows_the_door { -1.0 } else { 1.0 };
    let angle = |k: usize, turned: i32| turned as f32 * STEP + k as f32 * TAU / COUNT as f32;
    if tick.is_multiple_of(if shows_the_door { EVERY - 1 } else { EVERY }) || since == 0 {
        if !stopped && step.is_some() {
            play.notes[0] = (play.notes[0] + way as i32).rem_euclid(240);
        }
        // Its door to the side where one is.
        let me = arena.player_soon_at(0);
        let mut there = vec![(0, c, (me.1 - c.1).atan2(me.0 - c.0))];
        arena.take_the_pose(0, usize::from(!(shows_the_door && (stopped || tick < play.each[0].until))));
        let turning: Vec<usize> = (0..COUNT).filter(|&k| arena.has_a_body(k + 1) && k as i32 != loose).collect();
        for k in turning {
            let a = angle(k, play.notes[0]);
            let near_the_box = ((a + FRAC_PI_2 + PI).rem_euclid(TAU) - PI).abs() < LIFTS;
            let bare = HIDDEN[k].is_some() && (stopped || near_the_box) && step.is_some();
            if HIDDEN[k].is_some() {
                arena.take_the_pose(k + 1, if bare { CLOTH_UP } else { CLOTH_DOWN });
            }
            bares(play, k, bare, tick);
            there.push((k + 1, (c.0 + ORBIT * a.cos(), c.1 + ORBIT * a.sin()), a + FRAC_PI_2));
        }
        let door = shows_the_door && (stopped || tick < play.each[0].until) && step.is_some();
        (play.acts[6], play.bare[6]) = if door { (tick, tick + EVERY + 1) } else { (0, 0) };
        arena.put_all(&there);
    }
    if step.is_none() {
        return;
    }

    // The steam: at whoever has stood on a brake for long, else as its turn comes.
    let called = play.notes[2] == PATIENCE;
    if (is(1) && since == 0) || called {
        let me = arena.player_soon_at(if called { 0 } else { 60 });
        let far = (me.0 - c.0).hypot(me.1 - c.1).max(1.0);
        let from = (c.0 + BOILER_WIDE * (me.0 - c.0) / far, c.1 + BOILER_WIDE * (me.1 - c.1) / far);
        arena.call_strike(Zone::Lane { from, to: arena.on_to_the_wall(from, me), half: LANE }, SHOWS);
        play.each[0].until = tick + SHOWS + AJAR;
        play.each[0].from = tick;
    }
    if is(1) && since == SHOWS + 30 && shows_the_door {
        arena.ring_from(c, 7, EMBER);
    }
    if is(3) && since == 0 && !stopped {
        for after in RINGS {
            arena.call_strike(Zone::Ring { at: c, inner: RING.0, outer: RING.1 }, RING_WARNS + after);
        }
    }
    if is(3) && stopped && since < RING_WARNS {
        arena.call_off_the_strikes();
    }
    if is(2) && since == 0 && play.notes[3] == 0 {
        // The nearest of the first five to them: the others are held faster.
        let me = arena.player_soon_at(0);
        let far = |k: &usize| {
            let at = arena.point_of(k + 1);
            (at.0 - me.0).hypot(at.1 - me.1)
        };
        let first = left.iter().copied().filter(|&k| k < 5).min_by(|a, b| far(a).total_cmp(&far(b)));
        if let Some(k) = first {
            play.notes[3] = k as i32 + 1;
            play.left = arena.point_of(k + 1);
            arena.take_the_pose(k + 1, LOOSE);
            bares(play, k, false, tick);
            let to = arena.on_to_the_wall(play.left, arena.player_soon_at(60));
            let long = (to.0 - play.left.0).hypot(to.1 - play.left.1).max(1.0);
            let short = |by: f32| (to.0 - by * (to.0 - play.left.0) / long, to.1 - by * (to.1 - play.left.1) / long);
            play.aimed = arena.spot_for(k + 1, short(20.0));
            arena.call_strike(Zone::Lane { from: play.left, to: play.aimed, half: 13.0 }, SHOWS);
            play.each[1] = super::Does { what: 1, from: tick, until: tick + SHOWS };
        }
    }
    if play.notes[3] > 0 {
        runs_loose(arena, play, tick, angle(play.notes[3] as usize - 1, play.notes[0]), c, events);
    }
}

/// One whose turn it is, or no longer.
fn bares(play: &mut Play, k: usize, bare: bool, tick: u64) {
    if let Some(n) = HIDDEN[k].and_then(|name| OPEN.iter().position(|o| *o == name)) {
        (play.acts[n], play.bare[n]) = if bare { (tick, tick + EVERY + 1) } else { (0, 0) };
    }
}

/// It rears, runs to the wall, then comes back to its pole, bare.
fn runs_loose(arena: &mut Arena, play: &mut Play, tick: u64, home: f32, c: (f32, f32), events: &mut Events) {
    let k = play.notes[3] as usize - 1;
    if !arena.has_a_body(k + 1) {
        play.notes[3] = 0;
        return;
    }
    let to = if play.each[1].what == 2 { play.aimed } else { (c.0 + ORBIT * home.cos(), c.1 + ORBIT * home.sin()) };
    let (dx, dy) = (to.0 - play.left.0, to.1 - play.left.1);
    let far = dx.hypot(dy);
    match play.each[1].what {
        1 => {
            if tick >= play.each[1].until {
                play.each[1].what = 2;
            }
        }
        what => {
            let speed = if what == 2 { RUNS } else { COMES_BACK };
            if far <= 2.0 * speed {
                if what == 2 {
                    play.each[1].what = 3;
                    arena.take_the_pose(k + 1, CLOTH_UP);
                } else {
                    play.notes[3] = 0;
                }
                return;
            }
            play.left = (play.left.0 + speed * dx / far, play.left.1 + speed * dy / far);
            if tick.is_multiple_of(2) {
                arena.put_all(&[(k + 1, play.left, dy.atan2(dx))]);
            }
            if what == 2 {
                arena.run_over(k + 1, events);
            } else {
                bares(play, k, true, tick);
            }
        }
    }
}
