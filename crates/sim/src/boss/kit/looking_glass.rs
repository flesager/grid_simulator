// SPDX-License-Identifier: GPL-3.0-or-later
//! The Looking Glass, level 65: a frame of carved wood that stands across a great glass, its face on
//! this side, its back on the other one. One's image is over there: where it looks into the leaf that is
//! ajar, one fires at the glass, and it goes in.

use super::{ASIDE, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step};
use crate::arena::{Arena, Events, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, turn, with_specks};
use std::f32::consts::FRAC_PI_2;

const NAMES: [&str; 3] = ["blue back", "green back", "lock"];
const OPEN: &[&str] = &NAMES;

/// The parts that a drawing does not show are specks there: as strong as if they were whole.
fn strength(letter: char) -> f32 {
    match letter {
        'b' => 62.0,
        'g' => 88.0 * 298.0 / 9.0,
        _ => 24.0 * 452.0 / 9.0,
    }
}

fn drawn(shape: &'static str) -> Blueprint {
    Blueprint {
        in_order: true,
        reads: |rows| with_specks(rows, "bgr"),
        pivots: vec![(59.0, 55.0)],
        ..Blueprint::new(
            shape,
            vec![
                Piece::new(NAMES[0], 'b', ALL, Role::Limb),
                Piece::new(NAMES[1], 'g', ALL, Role::Limb),
                Piece::new(NAMES[2], 'r', ALL, Role::Core),
                Piece::new("frame", '#', ALL, Role::Armor),
                Piece::new("pane", 'm', ALL, Role::Armor),
            ],
            strength,
        )
    }
}

macro_rules! poses {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || drawn(include_str!(concat!("../../../../../art/monsters/boss-looking-glass/", $file, ".txt"))),
            ..PLAIN
        };)*
    };
}
poses! {
    BLUE "shape";
    BLUE_LEFT "shape-left";
    BLUE_RIGHT "shape-right";
    GREEN_FALLEN "shape-green-fallen";
    GREEN "shape-green";
    GREEN_LEFT "shape-green-left";
    GREEN_RIGHT "shape-green-right";
    RED_FALLEN "shape-red-fallen";
    RED "shape-red";
    RED_LEFT "shape-red-left";
    RED_RIGHT "shape-red-right";
}
/// By number, four for each of its stages: a leaf fallen, both shut, the left one ajar, the right one.
const FALLEN: usize = 0;
const SHUT: usize = 1;
const LEFT: usize = 2;
const RIGHT: usize = 3;

pub(crate) static LOOKING_GLASS: Recipe = Recipe {
    name: "THE LOOKING GLASS",
    epithet: "somebody is looking back",
    blueprint: || drawn(include_str!("../../../../../art/monsters/boss-looking-glass/shape-fallen.txt")),
    medal: Some(include_str!("../../../../../art/monsters/boss-looking-glass/shape.txt")),
    poses: &[
        (0, &BLUE),
        (0, &BLUE_LEFT),
        (0, &BLUE_RIGHT),
        (0, &GREEN_FALLEN),
        (0, &GREEN),
        (0, &GREEN_LEFT),
        (0, &GREEN_RIGHT),
        (0, &RED_FALLEN),
        (0, &RED),
        (0, &RED_LEFT),
        (0, &RED_RIGHT),
    ],
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[RESTS, LOOKS, RESTS, SLIDES, RESTS, LOOKS, RESTS, SPLINTERS] },
        Stage { standing: 2, pace: 1.0, steps: &[RESTS, SPLINTERS, RESTS, LOOKS, RESTS, SLIDES, RESTS, LOOKS] },
        Stage { standing: 0, pace: 1.0, steps: &[RESTS, LOOKS, RESTS, SPLINTERS, RESTS, SLIDES] },
    ],
    aside: &[LEAF_FALLS],
    keeps_aside: true,
    goes_on: true,
    one_by_one: true,
    along_a_wall: true,
    in_turn: OPEN,
    room: RoomOf { larger: true, glass: Some(GLASS), ..NO_SHELTER },
    rule: Some(looks_back),
    ..PLAIN
};

/// How far beyond the middle of the room the glass is, in cells: there is more room on this side.
const GLASS: f32 = -33.0;

const RESTS: Step = Step { lasts: 330, moves: Move::Rule(0), does: &[], open: OPEN, warns: false, yields: false };
/// A glint runs down its face, then it looks at one.
const LOOKS: Step = Step { lasts: 230, moves: Move::Rule(1), warns: true, ..RESTS };
/// It leans, then slides to the other end, and swings there: its back is on this side for a while.
const SLIDES: Step = Step { lasts: 900, moves: Move::Rule(2), warns: true, ..RESTS };
const SPLINTERS: Step = Step { lasts: 280, moves: Move::Rule(3), warns: true, ..RESTS };
const LEAF_FALLS: Step = Step { lasts: 900, moves: Move::Rule(4), ..RESTS };

const SPLINTER: Shot = Shot { color: 0, speed: 0.8, radius: 4.0, waits: 60, bounces: 1 };
const SHOWS: u64 = 162;
const LANE: f32 = 19.0;
const LEANS: u64 = 171;
/// How fast it slides, and how far from the walls it stops, its middle.
const SLIDE: f32 = 1.3;
const APART: f32 = 74.0;
/// How long it shows its back, and how fast it swings, in radians a tick.
const SWINGS: u64 = 330;
const SWING: f32 = 0.05;
/// How long a leaf is ajar; how long it bears one's image before it.
const AJAR: i32 = 1080;
const BEARS: i32 = 540;
/// What has to be taken off its back for a leaf to fall, in thousandths of it, by stage: red is slow.
const FALLS_AT: [i32; 3] = [45, 45, 14];

/// `notes`: the leaf that is ajar, 0 the left one; for how long; how worn its back was as it opened;
/// for how long one's image has stood before it. `aimed`: where along the glass it goes.
/// `each[0]`: `what` 1 while it shows its back on this side, since `from`.
fn looks_back(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let n = NAMES.iter().position(|name| arena.stands(name)).unwrap_or(2);
    let step = LOOKING_GLASS.step(*play).filter(|_| play.from <= tick);
    let is = |k: u8| step.is_some_and(|s| s.moves == Move::Rule(k));
    let since = tick.saturating_sub(play.from);
    let front = {
        let down = arena.in_its_frame((0.0, 1.0)).1 - arena.in_its_frame((0.0, 0.0)).1;
        FRAC_PI_2 * down
    };
    if play.runs[0].at == (0.0, 0.0) {
        // Out of the wall over there, onto the glass.
        play.runs[0].at = arena.in_its_frame((0.0, GLASS));
        play.aimed = play.runs[0].at;
        arena.take_the_pose(0, SHUT);
        arena.puts_a_body(0, play.runs[0].at, front, false);
    }
    arena.crack_the_glass(n == 2);
    if !is(2) {
        // One back broke while it showed it: it turns round again, as it would have.
        let off = turn(arena.front_of(0), front);
        if off.abs() > 0.05 && tick.is_multiple_of(3) {
            let by = off.clamp(-3.0 * SWING, 3.0 * SWING);
            arena.puts_a_body(0, play.runs[0].at, arena.front_of(0) + by, false);
        }
        play.each[0].what = u8::from(off.abs() > FRAC_PI_2);
    }
    let at = play.runs[0].at;
    let fallen = play.aside().is_some();
    let turned = play.each[0].what == 1;

    // The leaves.
    let worn = (1000.0 * arena.wear_of(NAMES[n])) as i32;
    if fallen || step.is_none() || turned {
        play.notes[2] = worn;
    } else {
        play.notes[1] += 1;
        let image = arena.image().map(|i| arena.as_in_its_frame((i.0.x, i.0.y)));
        let here = arena.as_in_its_frame(at);
        // Seen from this side: its left leaf is on the left of who looks at the drawing.
        let before = |leaf: i32| image.is_some_and(|i| (i.0 - here.0) * if leaf == 0 { -1.0 } else { 1.0 } > 20.0);
        play.notes[3] = if n == 1 && before(play.notes[0]) { play.notes[3] + 1 } else { 0 };
        if play.notes[1] > AJAR || play.notes[3] > BEARS {
            play.notes = [1 - play.notes[0], 0, worn, 0];
        }
        if worn > play.notes[2] + FALLS_AT[n] {
            play.notes = [1 - play.notes[0], 0, worn, 0];
            play.begins(ASIDE, tick, LEAF_FALLS.lasts);
            return;
        }
    }
    for k in 0..3 {
        (play.acts[k], play.bare[k]) = if k == n && step.is_some() { (tick, tick + 2) } else { (0, 0) };
    }
    if tick.is_multiple_of(6) {
        let leaf = match () {
            _ if fallen || turned => FALLEN,
            _ if step.is_none() => SHUT,
            _ if play.notes[0] == 0 => LEFT,
            _ => RIGHT,
        };
        arena.take_the_pose(0, 4 * n + leaf);
    }
    if step.is_none() || fallen {
        return;
    }

    if is(1) && since == 0 {
        let me = arena.player_soon_at(70);
        let from = arena.in_its_frame((arena.as_in_its_frame(at).0, GLASS + 26.0));
        arena.call_strike(Zone::Lane { from, to: arena.on_to_the_wall(from, me), half: LANE }, SHOWS);
    }
    if is(3) && since == 20 {
        // From the glass, across from the ship: they hang there first.
        let me = arena.as_in_its_frame(arena.player_soon_at(30));
        for k in -3..=3 {
            let to = arena.in_its_frame((me.0 + 26.0 * k as f32, GLASS + 90.0));
            let out = arena.in_its_frame((me.0 + 9.0 * k as f32, GLASS + 12.0));
            arena.throw_there(out, to, SPLINTER);
        }
    }
    if is(2) {
        let (wide, _) = arena.size_of_the_lair();
        if since == 0 {
            let here = arena.as_in_its_frame(at).0;
            let end = wide / 2.0 - APART;
            play.aimed = arena.in_its_frame((if here > 0.0 { -end } else { end }, GLASS));
            // Along the glass, on both sides of it.
            let (from, to) = (at, play.aimed);
            arena.call_strike(Zone::Lane { from, to, half: 24.0 }, LEANS);
        }
        if since < LEANS {
            return;
        }
        let (dx, far) = (play.aimed.0 - at.0, (play.aimed.0 - at.0).abs());
        if far > SLIDE {
            play.runs[0].at.0 += SLIDE * dx.signum();
            if tick.is_multiple_of(2) {
                arena.puts_a_body(0, play.runs[0].at, front, false);
                arena.run_over(0, events);
            }
            play.each[0].from = tick;
            return;
        }
        // There: it swings right round, and back.
        play.runs[0].at.0 = play.aimed.0;
        let gone = (tick - play.each[0].from) as f32;
        let half = std::f32::consts::PI / SWING;
        let turn = if gone < half {
            gone * SWING
        } else if gone < half + SWINGS as f32 {
            std::f32::consts::PI
        } else {
            std::f32::consts::PI + (gone - half - SWINGS as f32) * SWING
        };
        play.each[0].what = u8::from(turn > 2.0 && turn < 4.3);
        let turn = turn.min(std::f32::consts::TAU);
        if tick.is_multiple_of(3) && gone < 2.0 * half + SWINGS as f32 + 6.0 {
            arena.puts_a_body(0, play.runs[0].at, front + turn, false);
        }
        if gone > 2.0 * half + SWINGS as f32 + 6.0 {
            play.each[0].what = 0;
            play.until = tick + 1;
        }
    }
}
