// SPDX-License-Identifier: GPL-3.0-or-later
//! The Other Echo, level 99: a tree clipped into Echo, that does all one did a few seconds ago, across the
//! room. Who sings shuts his eyes: sing at nobody with both voices, for long, and it will too; it is blind
//! then, all its leaves open.

use super::{ASIDE, Besides, Move, NO_SHELTER, PLAIN, Play, Recipe, Shot, Stage, Step};
use crate::arena::{Arena, Events, SilenceSight, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, turn, with_specks_in};
use crate::footprint::Side;
use crate::structure::Rect;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The beads of its tail, from its end to its heart.
const BEADS: &[&str] = &["blue bead", "red bead", "second blue bead", "second red bead", "heart"];
const LETTERS: [char; 5] = ['b', 'r', 'b', 'r', 'g'];

/// More than those of others: as it is first drawn its beads are but specks, and their size counts.
fn strength(letter: char) -> f32 {
    match letter {
        'b' => 110.0,
        'r' => 44.0,
        _ => 90.0,
    }
}

/// Where each bead is in a drawing: under its leaves, a speck somewhere in its heads; open, or the next one
/// alone; and how many of them are gone.
const SHUT: [Rect; 5] = [(9, 60, 28, 71), (34, 60, 54, 70), (9, 71, 28, 84), (34, 71, 54, 84), (22, 46, 42, 60)];
const OPEN: [Rect; 5] = [(72, 36, 93, 54), (69, 2, 93, 34), (46, 0, 69, 20), (13, 4, 46, 30), (17, 30, 45, 62)];
const NEXT: [Rect; 5] = [(52, 44, 78, 68), (44, 30, 78, 58), (40, 19, 63, 41), (14, 16, 48, 42), (17, 30, 45, 62)];

const fn boxes(all: [Rect; 5], gone: usize, alone: bool) -> [Rect; 5] {
    let mut boxes = SHUT;
    let mut k = gone;
    while k < 5 && (k == gone || !alone) {
        boxes[k] = all[k];
        k += 1;
    }
    boxes
}

fn drawn(shape: &'static str, boxes: [Rect; 5], reads: fn(&[&str]) -> Vec<String>) -> Blueprint {
    let role = |k: usize| if k == 4 { Role::Core } else { Role::Limb };
    let beads = (0..5).map(|k| Piece::new(BEADS[k], LETTERS[k], boxes[k], role(k)));
    Blueprint {
        in_order: true,
        reads,
        pivots: vec![(31.0, 59.0)],
        ..Blueprint::new(shape, beads.chain([Piece::new("leaves", '#', ALL, Role::Armor)]).collect(), strength)
    }
}

macro_rules! shape {
    ($file:literal) => {
        include_str!(concat!("../../../../../art/monsters/boss-other-echo/", $file, ".txt"))
    };
}
macro_rules! look {
    ($file:literal, $boxes:expr) => {
        || {
            const BOXES: [Rect; 5] = $boxes;
            const PARTS: [(char, Rect); 5] = [
                (LETTERS[0], BOXES[0]),
                (LETTERS[1], BOXES[1]),
                (LETTERS[2], BOXES[2]),
                (LETTERS[3], BOXES[3]),
                (LETTERS[4], BOXES[4]),
            ];
            drawn(shape!($file), BOXES, |rows| with_specks_in(rows, &PARTS))
        }
    };
}
macro_rules! poses {
    ($($name:ident $file:literal $boxes:expr;)*) => {
        $(static $name: Recipe = Recipe { blueprint: look!($file, $boxes), ..PLAIN };)*
        const POSES: &[(usize, &Recipe)] = &[$((0, &$name)),*];
    };
}
poses! {
    FLIES_FOUR "shape-four" SHUT;
    FLIES_THREE "shape-three" SHUT;
    FLIES_TWO "shape-two" SHUT;
    FLIES_ONE "shape-one" SHUT;
    SMALL_FIVE "shape-sings-small" SHUT;
    SMALL_FOUR "shape-sings-small-four" SHUT;
    SMALL_THREE "shape-sings-small-three" SHUT;
    SMALL_TWO "shape-sings-small-two" SHUT;
    SMALL_ONE "shape-sings-small-one" SHUT;
    BIG_FIVE "shape-sings-big" SHUT;
    BIG_FOUR "shape-sings-big-four" SHUT;
    BIG_THREE "shape-sings-big-three" SHUT;
    BIG_TWO "shape-sings-big-two" SHUT;
    BIG_ONE "shape-sings-big-one" SHUT;
    BOTH_FIVE "shape-sings-both" boxes(OPEN, 0, false);
    BOTH_FOUR "shape-sings-both-four" boxes(OPEN, 1, false);
    BOTH_THREE "shape-sings-both-three" boxes(OPEN, 2, false);
    BOTH_TWO "shape-sings-both-two" boxes(OPEN, 3, false);
    BOTH_ONE "shape-sings-both-one" boxes(OPEN, 4, false);
    SHAKES_FIVE "shape-shakes" boxes(NEXT, 0, true);
    SHAKES_FOUR "shape-shakes-four" boxes(NEXT, 1, true);
    SHAKES_THREE "shape-shakes-three" boxes(NEXT, 2, true);
    SHAKES_TWO "shape-shakes-two" boxes(NEXT, 3, true);
    SHAKES_ONE "shape-shakes-one" boxes(NEXT, 4, true);
    RUSHES_FIVE "shape-rushes" SHUT;
    RUSHES_FOUR "shape-rushes-four" SHUT;
    RUSHES_THREE "shape-rushes-three" SHUT;
    RUSHES_TWO "shape-rushes-two" SHUT;
    RUSHES_ONE "shape-rushes-one" SHUT;
}
/// Its drawings, the first of five: one for each bead that is gone.
const FLYING: usize = 0;
const SMALL_SINGS: usize = 5;
const BIG_SINGS: usize = 10;
const BLINDLY: usize = 15;
const SHAKING: usize = 20;
const RUSHING: usize = 25;

pub(crate) static OTHER_ECHO: Recipe = Recipe {
    name: "THE OTHER ECHO",
    epithet: "it was to go in your place",
    blueprint: look!("shape", SHUT),
    poses: POSES,
    stages: &[
        Stage { standing: 4, pace: 1.0, steps: &[COPIES, RUSH] },
        Stage { standing: 2, pace: 1.0, steps: &[COPIES, RUSH] },
        Stage { standing: 0, pace: 1.0, steps: &[COPIES, RUSH] },
    ],
    aside: &[BLIND, SHAKES],
    keeps_aside: true,
    helpless: 0.75,
    goes_on: true,
    one_by_one: true,
    drawn: Some(Side::Bottom),
    in_turn: BEADS,
    room: NO_SHELTER,
    rule: Some(does_it_too),
    besides: Some(|play, _| Besides::Silence(track(play))),
    ..PLAIN
};

const COPIES: Step = Step { lasts: 1080, moves: Move::Rule(0), does: &[], open: BEADS, warns: false, yields: false };
/// It comes itself.
const RUSH: Step = Step { lasts: 480, moves: Move::Rule(1), warns: true, ..COPIES };
/// It sings with both: as long as one did.
const BLIND: Step = Step { lasts: LONGEST, moves: Move::Rule(2), ..COPIES };
const SHAKES: Step = Step { lasts: 390, moves: Move::Rule(3), ..COPIES };

/// How late it is, by stage: in the last one it only has to draw breath to sing.
const LATE: [usize; 3] = [666, 540, 666];
/// Both keys have to be down for that long to blind it; it stays so for that long at most.
const ENOUGH: usize = 200;
const LONGEST: u64 = 810;
const SHOWS: u64 = 171;
const WARNS: u64 = 162;
const RUSH_HALF: f32 = 22.0;
const RUSHES: f32 = 1.5;
/// How fast it flies, how fast it turns; how far its middle stays from the walls, and with its tail unrolled.
const FLIES: f32 = 1.4;
const TURNS: f32 = 0.05;
const WALLS: f32 = 46.0;
const WALLS_OPEN: f32 = 62.0;
/// Who does nothing for that long gets its leaves (3 s), from all round but behind it.
const IDLE: i32 = 540;
const LEAVES: usize = 12;
const BEHIND: f32 = 0.5;
/// Its mouths, from its point, as it is drawn.
const MOUTHS: [(f32, f32); 2] = [(-15.0, 16.0), (14.4, 19.0)];
const DARTS: [Shot; 2] = [
    Shot { color: 0, speed: 0.95, radius: 3.0, waits: 0, bounces: 0 },
    Shot { color: 2, speed: 0.6, radius: 5.0, waits: 0, bounces: 0 },
];
const LEAF: Shot = Shot { color: 1, speed: 0.75, radius: 4.0, waits: 0, bounces: 0 };

/// Where it goes for who was there: through the middle of the room, or a quarter of a turn round it.
fn across(arena: &Arena, stage: usize, (x, y): (f32, f32)) -> (f32, f32) {
    let (m, (wide, high)) = (arena.middle_of_the_lair(), arena.size_of_the_lair());
    let (dx, dy) = (x - m.0, y - m.1);
    if stage == 1 { (m.0 - dy * wide / high, m.1 + dx * high / wide) } else { (m.0 - dx, m.1 - dy) }
}

/// The way it aims for who aimed that way.
fn aims(stage: usize, (x, y): (f32, f32)) -> f32 {
    if stage == 1 { x.atan2(-y) } else { (-y).atan2(-x) }
}

/// Where it will be for a while: dots along what one did.
fn track(play: &Play) -> Option<SilenceSight> {
    let dots: Vec<_> = play.runs.iter().map(|r| r.to).filter(|&p| p != (0.0, 0.0)).collect();
    (play.aside().is_none() && !dots.is_empty()).then_some(SilenceSight::Track(dots))
}

/// `runs[0].at`: where it is; `runs[..].to`: where it will be, for who looks; `swings`: the way its front is;
/// `notes[0]`: for how long one has done nothing; `notes[1]`: how many small shots it let by; `each[0]`: its
/// leaves, about to go.
fn does_it_too(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let gone = arena.first_left(BEADS);
    let step = OTHER_ECHO.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    if play.runs[0].at == (0.0, 0.0) {
        arena.takes_its_mark(play, 0);
        play.swings = arena.front_of(0);
    }
    play.lays_bare(BEADS.len(), is(2) || is(3), tick);
    if step.is_none() {
        return;
    }
    let (stage, c) = (play.stage, play.runs[0].at);
    let late = LATE[stage];
    let did = arena.done_ago(late).copied();
    let now = arena.done_ago(0).copied();
    let me = arena.player_soon_at(0);

    if is(1) {
        if since == 0 {
            play.prey = c;
            play.aimed = arena.on_to_the_wall(c, arena.player_soon_at(40));
            play.swings = (play.aimed.1 - c.1).atan2(play.aimed.0 - c.0);
            arena.call_strike(Zone::Lane { from: c, to: play.aimed, half: RUSH_HALF }, SHOWS);
        }
        let end = arena.within_the_walls(play.aimed, WALLS);
        let (dx, dy) = (end.0 - c.0, end.1 - c.1);
        let left = dx.hypot(dy);
        if since >= SHOWS && left > RUSHES {
            play.runs[0].at = (c.0 + RUSHES * dx / left, c.1 + RUSHES * dy / left);
        }
        if since >= SHOWS && left <= RUSHES || tick + 1 >= play.until {
            // The next bead toward who fires at it.
            let bead = [0.9, 0.0, -0.5, -FRAC_PI_2 - 0.4, PI][gone.min(4)];
            play.swings = (me.1 - end.1).atan2(me.0 - end.0) + bead;
            arena.take_the_pose(0, SHAKING + gone);
            arena.puts_a_body(0, play.runs[0].at, play.swings, false);
            play.goes_on_to(ASIDE + 1, tick, SHAKES.lasts);
            return;
        }
        if tick.is_multiple_of(3) {
            arena.take_the_pose(0, RUSHING + gone);
            arena.puts_a_body(0, play.runs[0].at, play.swings, true);
        }
        return;
    }
    if is(3) {
        if tick.is_multiple_of(3) {
            arena.take_the_pose(0, SHAKING + gone);
        }
        if tick + 1 >= play.until {
            play.stage = arena.stage_of(&OTHER_ECHO);
        }
        return;
    }

    // All that one did, the other way round: in the last stage at once, but for the singing.
    let there = if stage == 2 { now } else { did };
    let walls = if is(2) { WALLS_OPEN } else { WALLS };
    if let Some(d) = there {
        let to = arena.within_the_walls(across(arena, stage, d.at), walls);
        let (dx, dy) = (to.0 - c.0, to.1 - c.1);
        let left = dx.hypot(dy).max(1e-3);
        let goes = left.min(FLIES);
        play.runs[0].at = (c.0 + goes * dx / left, c.1 + goes * dy / left);
        play.swings += turn(play.swings, aims(stage, d.aim)).clamp(-TURNS, TURNS);
    }
    for (k, run) in play.runs.iter_mut().enumerate().skip(1) {
        let next = arena.done_ago(late.saturating_sub(100 * k)).filter(|_| stage < 2);
        run.to = next.map_or((0.0, 0.0), |d| arena.within_the_walls(across(arena, stage, d.at), WALLS));
    }
    let c = play.runs[0].at;
    let on = |(x, y): (f32, f32)| {
        let (sin, cos) = (play.swings - FRAC_PI_2).sin_cos();
        (c.0 + x * cos - y * sin, c.1 + x * sin + y * cos)
    };
    let keys = did.map_or([false; 2], |d| d.keys);
    for cannon in (0..2).filter(|&k| did.is_some_and(|d| d.fired[k])) {
        // Of the small voice, that fires so often, one dart in two.
        play.notes[1] += i32::from(cannon == 0);
        if cannon == 1 || play.notes[1] % 2 == 0 {
            let mouth = on(MOUTHS[cannon]);
            let to = (mouth.0 + 100.0 * play.swings.cos(), mouth.1 + 100.0 * play.swings.sin());
            arena.throw_there(mouth, to, DARTS[cannon]);
        }
    }

    if is(0) {
        let long = arena.sang_with_both_from(late);
        if long >= ENOUGH {
            arena.take_the_pose(0, BLINDLY + gone);
            arena.puts_a_body(0, c, play.swings, false);
            play.each[0].from = 0;
            play.begins(ASIDE, tick + 1, (long as u64).min(LONGEST));
            return;
        }
        sheds(arena, play, now.map(|d| d.keys), tick, events);
    }
    if tick.is_multiple_of(3) {
        let pose = match (is(2), keys) {
            (true, _) => BLINDLY,
            _ if play.each[0].from > 0 => RUSHING,
            (_, [true, _]) => SMALL_SINGS,
            (_, [_, true]) => BIG_SINGS,
            _ => FLYING,
        };
        arena.take_the_pose(0, pose + gone);
        arena.puts_a_body(0, c, play.swings, !is(2));
    }
    if is(2) && tick + 1 >= play.until {
        play.stage = arena.stage_of(&OTHER_ECHO);
    }
}

/// Who does nothing has nothing it could do: it shakes its leaves off, all round but behind it.
fn sheds(arena: &mut Arena, play: &mut Play, keys: Option<[bool; 2]>, tick: u64, _: &mut Events) {
    let (vx, vy) = arena.player().velocity();
    let does_nothing = keys == Some([false; 2]) && vx.hypot(vy) < 0.3;
    play.notes[0] = if does_nothing { play.notes[0] + 1 } else { 0 };
    let leaves = &mut play.each[0];
    if leaves.from == 0 && play.notes[0] >= IDLE {
        leaves.from = tick;
        play.notes[0] = 0;
    }
    if leaves.from == 0 || tick < leaves.from + WARNS {
        return;
    }
    leaves.from = 0;
    let c = play.runs[0].at;
    for n in 0..LEAVES {
        let way = play.swings + PI + (n as f32 + 0.5) * TAU / LEAVES as f32;
        if turn(play.swings + PI, way).abs() < BEHIND {
            continue;
        }
        let on = |far: f32| (c.0 + far * way.cos(), c.1 + far * way.sin());
        arena.throw_there(on(34.0), on(90.0), LEAF);
    }
}
