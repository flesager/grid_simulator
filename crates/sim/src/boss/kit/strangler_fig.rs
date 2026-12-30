// SPDX-License-Identifier: GPL-3.0-or-later
//! The Strangler Fig, level 84: it holds a living tree, by three great roots. Each lets go for a moment as one
//! sings blue at its knot: all three in one breath, and the whole net falls slack. The big voice is wide enough,
//! once it wears blue: through the arbour.

use super::{ASIDE, Besides, Laid, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, strip};
use crate::arena::{Arena, Events, GardenSight, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of, with_specks};
use crate::structure::Rect;
use crate::tuning::SHOT_LEVELS;
use std::f32::consts::TAU;

const BLUE_FIG: &str = "blue fig";
const GREEN_FIG: &str = "green fig";
const RED_FIG: &str = "red fig";
const OPEN: &[&str] = &[BLUE_FIG, GREEN_FIG, RED_FIG];
/// Its great roots, by body from 1 on: left, middle, right.
const ROOTS: [&str; 3] = ["left root", "middle root", "right root"];

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 32.0,
        'g' => 8.0,
        _ => 5.0,
    }
}

macro_rules! shape {
    ($file:literal) => {
        include_str!(concat!("../../../../../art/monsters/boss-strangler-fig/", $file, ".txt"))
    };
}

fn trunk(at: Rect) -> Vec<Piece> {
    vec![
        Piece::new(BLUE_FIG, 'b', at, Role::Limb),
        Piece::new(GREEN_FIG, 'g', at, Role::Limb),
        Piece::new(RED_FIG, 'r', at, Role::Core),
        Piece::new("net", '#', at, Role::Armor),
    ]
}

/// A knot is no part to break: it lets go.
fn root(rows: &[&str]) -> Vec<String> {
    rows.iter().map(|r| r.replace('b', "o")).collect()
}

macro_rules! trunks {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || Blueprint {
                in_order: true,
                reads: |rows| with_specks(rows, "bgr"),
                pivots: vec![POINT],
                ..Blueprint::new(shape!($file), trunk(ALL), strength)
            },
            ..PLAIN
        };)*
    };
}
macro_rules! roots {
    ($($name:ident $k:literal $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || Blueprint {
                in_order: true,
                reads: root,
                pivots: vec![KNOT_AT[$k]],
                ..Blueprint::new(shape!($file), vec![Piece::new(ROOTS[$k], '#', ALL, Role::Armor)], strength)
            },
            ..PLAIN
        };)*
    };
}
const POINT: (f32, f32) = (50.0, 53.0);
const KNOT_AT: [(f32, f32); 3] = [(14.0, 55.0), (14.0, 29.0), (33.0, 55.0)];
trunks! {
    SLACK_GREEN "shape-slack-green";
    SLACK_RED "shape-slack-red";
    HOLDS "shape";
    HOLDS_GREEN "shape-green";
    HOLDS_RED "shape-red";
    REACHES "shape-reaches";
    REACHES_GREEN "shape-reaches-green";
    REACHES_RED "shape-reaches-red";
    HUMS "shape-hums";
    HUMS_GREEN "shape-hums-green";
    HUMS_RED "shape-hums-red";
    GROANS "shape-groans";
    GROANS_GREEN "shape-groans-green";
    GROANS_RED "shape-groans-red";
    STRETCHES "shape-stretches";
    STRETCHES_GREEN "shape-stretches-green";
    STRETCHES_RED "shape-stretches-red";
}
roots! {
    LEFT_OPEN 0 "shape-root-left-open";
    LEFT_CLENCHED 0 "shape-root-left-clenched";
    MIDDLE_OPEN 1 "shape-root-middle-open";
    MIDDLE_CLENCHED 1 "shape-root-middle-clenched";
    RIGHT_OPEN 2 "shape-root-right-open";
    RIGHT_CLENCHED 2 "shape-root-right-clenched";
}
/// By number, the first of three, one for each stage; then those of a root.
const SLACK: usize = 0;
const HOLDING: usize = 3;
const REACHING: usize = 6;
const HUMMING: usize = 9;
const GROANING: usize = 12;
const STRETCHING: usize = 15;
const LETS_GO: usize = 1;
const CLENCHED: usize = 2;

/// All of it drawn at once: the roots below, until it wakes.
const SIZE: (usize, usize) = (122, 164);
const TRUNK_AT: (usize, usize) = (61, 53);
const ROOTS_AT: [(usize, usize); 3] = [(14, 149), (61, 123), (108, 149)];

pub(crate) static STRANGLER_FIG: Recipe = Recipe {
    name: "THE STRANGLER FIG",
    epithet: "it is holding on",
    blueprint: || {
        let mut pieces = trunk((0, 0, SIZE.0, 94));
        for (k, (x0, x1)) in [(0, 47), (47, 75), (75, 122)].into_iter().enumerate() {
            pieces.push(Piece::new(ROOTS[k], '#', (x0, 94, x1, SIZE.1), Role::Armor).of_body(k + 1));
        }
        let point = |(x, y): (usize, usize)| (x as f32, y as f32);
        Blueprint {
            in_order: true,
            reads: |rows| {
                let mut all = Canvas::new(SIZE);
                all.lay(&with_specks(rows, "bgr"), (50, 53), TRUNK_AT);
                let files = [shape!("shape-root-left"), shape!("shape-root-middle"), shape!("shape-root-right")];
                for (k, file) in files.into_iter().enumerate() {
                    let at = (KNOT_AT[k].0 as usize, KNOT_AT[k].1 as usize);
                    let rows = rows_of(file);
                    all.lay(&root(&rows), at, ROOTS_AT[k]);
                }
                all.rows()
            },
            pivots: std::iter::once(TRUNK_AT).chain(ROOTS_AT).map(point).collect(),
            away: &ROOTS,
            ..Blueprint::new(shape!("shape-slack"), pieces, strength)
        }
    },
    medal: Some(shape!("shape")),
    poses: &[
        (0, &SLACK_GREEN),
        (0, &SLACK_RED),
        (0, &HOLDS),
        (0, &HOLDS_GREEN),
        (0, &HOLDS_RED),
        (0, &REACHES),
        (0, &REACHES_GREEN),
        (0, &REACHES_RED),
        (0, &HUMS),
        (0, &HUMS_GREEN),
        (0, &HUMS_RED),
        (0, &GROANS),
        (0, &GROANS_GREEN),
        (0, &GROANS_RED),
        (0, &STRETCHES),
        (0, &STRETCHES_GREEN),
        (0, &STRETCHES_RED),
        (1, &LEFT_OPEN),
        (1, &LEFT_CLENCHED),
        (2, &MIDDLE_OPEN),
        (2, &MIDDLE_CLENCHED),
        (3, &RIGHT_OPEN),
        (3, &RIGHT_CLENCHED),
    ],
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[RESTS, COMES_DOWN, RESTS, GROUND_ROOT, RESTS, WASPS] },
        Stage { standing: 2, pace: 1.0, steps: &[RESTS, GROUND_ROOT, COMES_DOWN, RESTS, WASPS, GROUND_ROOT] },
        Stage { standing: 0, pace: 1.0, steps: &[RESTS, COMES_DOWN, WASPS, RESTS, GROUND_ROOT, COMES_DOWN] },
    ],
    aside: &[FALLS_SLACK, NET_STRETCHES],
    keeps_aside: true,
    goes_on: true,
    one_by_one: true,
    along_a_wall: true,
    helpless: 0.4,
    in_turn: OPEN,
    room: RoomOf { larger: true, laid: &[strip(Laid::Clipped(SHOT_LEVELS[0]), (-8, 3), (8, 7))], ..NO_SHELTER },
    rule: Some(holds_on),
    besides: Some(|play, tick| Besides::Garden(knots(play, tick))),
    ..PLAIN
};

const RESTS: Step = Step { lasts: 300, moves: Move::Rule(0), does: &[], open: OPEN, warns: false, yields: false };
/// Three times, where one will be.
const COMES_DOWN: Step = Step { lasts: 2 * APART + SHOWS + 6, moves: Move::Rule(1), warns: true, ..RESTS };
/// Along the ground, from wall to wall.
const GROUND_ROOT: Step = Step { lasts: SHOWS + 40, moves: Move::Rule(2), warns: true, ..RESTS };
const WASPS: Step = Step { lasts: 340, moves: Move::Rule(3), warns: true, ..RESTS };
const FALLS_SLACK: Step = Step { lasts: 810, moves: Move::Rule(4), ..RESTS };
const NET_STRETCHES: Step = Step { lasts: 400, moves: Move::Rule(5), ..RESTS };

const SHOWS: u64 = 171;
const APART: u64 = 90;
/// Its knots, from its point, before it: how far on each side, how far out.
const KNOTS: (f32, f32) = (72.0, 54.0);
/// How much blue a knot has to hear to let go, and how much of what it heard is left a tick later.
const ENOUGH: f32 = 0.55;
const KEPT: f32 = 0.985;
const SWELL: f32 = 9.0;
/// How long it holds tighter after the big voice hurt the tree.
const TIGHT: i32 = 720;
const ROOT_HALF: f32 = 20.0;
/// How much of the arbour it has overgrown in the last stage, in cells.
const OVERGROWN: usize = 24;
const NEAR: (f32, i32) = (66.0, 420);
const WASP: Shot = Shot { color: 0, speed: 0.7, radius: 4.5, waits: 72, bounces: 0 };

/// `runs[1..4]`: its knots; `prey`, `aimed.0`: how much each heard.
fn knots(play: &Play, tick: u64) -> Option<GardenSight> {
    if play.runs[1].at == (0.0, 0.0) {
        return None;
    }
    let heard = [play.prey.0, play.prey.1, play.aimed.0];
    let knots = [0, 1, 2].map(|n| (play.runs[n + 1].at, (heard[n] / ENOUGH).min(1.0)));
    let since = tick.saturating_sub(play.from);
    let runs = STRANGLER_FIG.step(*play).is_some_and(|s| s.moves == Move::Rule(2));
    let out = since.saturating_sub(SHOWS - 12) as f32 / 12.0;
    let root = (runs && out > 0.0).then_some((play.runs[4].at, play.runs[4].to, out.min(1.0)));
    Some(GardenSight::Knots { knots, is_slack: play.aside() == Some(0), root })
}

/// `runs[4]`: a root along the ground, from where to where; `notes[0]`: for how much longer it holds tighter;
/// `notes[1]`: for how long somebody has been between its roots.
fn holds_on(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let k = arena.first_left(&[BLUE_FIG, GREEN_FIG]);
    let step = STRANGLER_FIG.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let (c, front) = (arena.point_of(0), arena.front_of(0));
    let (sin, cos) = front.sin_cos();
    // From its point: aside, and out before it.
    let on = |x: f32, y: f32| (c.0 + y * cos + x * sin, c.1 + y * sin - x * cos);
    let knot = [on(-KNOTS.0, KNOTS.1), on(0.0, KNOTS.1), on(KNOTS.0, KNOTS.1)];
    if play.runs[1].at == (0.0, 0.0) {
        for (n, &at) in knot.iter().enumerate() {
            play.runs[n + 1].at = at;
            arena.puts_a_body(n + 1, at, front, false);
        }
        arena.take_the_pose(0, HOLDING);
        arena.overgrow(0, 0);
    }
    let bare = is(4) || is(5);
    play.lays_bare(3, bare, tick);
    if step.is_none() {
        return;
    }
    let me = arena.player_soon_at(0);
    if is(4) {
        arena.take_the_pose(0, SLACK + k);
        if tick + 1 >= play.until {
            play.stage = arena.stage_of(&STRANGLER_FIG);
            (play.prey, play.aimed.0) = ((0.0, 0.0), 0.0);
            for (n, &at) in knot.iter().enumerate() {
                arena.puts_a_body(n + 1, at, front, false);
                arena.take_the_pose(n + 1, 0);
            }
            arena.take_the_pose(0, HOLDING + k);
        }
        return;
    }
    arena.overgrow(0, if k == 2 { OVERGROWN } else { 0 });

    // What each knot hears of blue, right before it; and the tree, of the big voice as it is.
    // A broad swell loosens it far better than fine ripples.
    let before = |n: usize| {
        let (at, half) = (on((n as f32 - 1.0) * KNOTS.0, KNOTS.1 + 16.0), (10.0, 5.0));
        let swell = if arena.is_broad_there(at, half) { SWELL } else { 1.0 };
        swell * arena.sung_there(at, half, SHOT_LEVELS[0])
    };
    let heard = [before(0), before(1), before(2)];
    play.prey = (KEPT * play.prey.0 + heard[0], KEPT * play.prey.1 + heard[1]);
    play.aimed.0 = KEPT * play.aimed.0 + heard[2];
    let hurts = arena.sung_there(on(0.0, 52.0), (22.0, 6.0), SHOT_LEVELS[2]) > 0.02;
    play.notes[0] = if hurts { TIGHT } else { (play.notes[0] - 1).max(0) };
    let open = [play.prey.0, play.prey.1, play.aimed.0].map(|h| h > ENOUGH && play.notes[0] == 0);
    if tick.is_multiple_of(9) {
        for (n, &lets_go) in open.iter().enumerate() {
            arena.take_the_pose(
                n + 1,
                if lets_go {
                    LETS_GO
                } else if play.notes[0] > 0 {
                    CLENCHED
                } else {
                    0
                },
            );
        }
    }
    if open == [true; 3] {
        arena.call_off_the_strikes();
        (1..4).for_each(|b| arena.send_away(b));
        arena.take_the_pose(0, SLACK + k);
        play.begins(ASIDE, tick + 1, FALLS_SLACK.lasts);
        return;
    }

    let in_there = (me.0 - knot[1].0).hypot(me.1 - knot[1].1) < NEAR.0;
    play.notes[1] = if in_there { play.notes[1] + 1 } else { (play.notes[1] - 2).max(0) };
    if play.notes[1] >= NEAR.1 {
        play.notes[1] = 0;
        arena.strike_there(knot[1], NEAR.0, SHOWS);
    }
    if is(5) {
        arena.take_the_pose(0, STRETCHING + k);
        if tick + 1 >= play.until {
            play.stage = arena.stage_of(&STRANGLER_FIG);
        }
        return;
    }
    if is(1) && since.is_multiple_of(APART) && since <= 2 * APART {
        arena.strike_the_player(30.0, 50, SHOWS);
    }
    if is(2) && since == 0 {
        let ahead = arena.player_soon_at(45);
        let from = on(0.0, 48.0);
        let to = arena.on_to_the_wall(from, ahead);
        (play.runs[4].at, play.runs[4].to) = (from, to);
        arena.call_strike(Zone::Lane { from, to, half: ROOT_HALF }, SHOWS);
    }
    if is(3) && since >= 90 && (since - 90).is_multiple_of(18) && since < 90 + 9 * 18 {
        let n = (since - 90) / 18;
        let way = front - 1.3 + n as f32 * TAU / 21.0;
        let from = on(0.0, 74.0);
        let to = (from.0 + 60.0 * way.cos(), from.1 + 60.0 * way.sin());
        arena.throw_there(from, to, Shot { color: k.min(2), ..WASP });
    }
    if tick.is_multiple_of(9) {
        let pose = match () {
            _ if play.notes[0] > TIGHT - 120 => GROANING,
            _ if is(1) || is(2) => REACHING,
            _ if is(3) => HUMMING,
            _ => HOLDING,
        };
        arena.take_the_pose(0, pose + k);
    }
    if (is(1) || is(2) || is(3)) && tick + 1 >= play.until {
        play.goes_on_to(ASIDE + 1, tick, NET_STRETCHES.lasts);
    }
}
