// SPDX-License-Identifier: GPL-3.0-or-later
//! The Telegraph, level 53, along a wall: a desk, a key, three drums. A message runs down one of its
//! lines, over two wet gaps in the wire. Dried before it, a gap sends it back up the wire, and the
//! drum it came from bursts open.

use super::{Besides, Do, Laid, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, Strip, Timed, strip};
use crate::arena::{Arena, Events, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece};

const DRUMS: &[&str] = &["blue drum", "green drum", "red drum"];

fn drawn(shape: &'static str) -> Blueprint {
    Blueprint {
        in_order: true,
        pivots: vec![(85.0, 23.0)],
        ..Blueprint::new(
            shape,
            vec![
                Piece::new(DRUMS[0], 'b', ALL, Role::Core),
                Piece::new(DRUMS[1], 'g', ALL, Role::Core),
                Piece::new(DRUMS[2], 'r', ALL, Role::Core),
                Piece::new("desk", '#', ALL, Role::Armor),
            ],
            |letter| match letter {
                'b' => 52.0,
                'g' => 88.0,
                _ => 21.0,
            },
        )
    }
}

macro_rules! poses {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || drawn(include_str!(concat!("../../../../../art/monsters/boss-telegraph/", $file, ".txt"))),
            ..PLAIN
        };)*
    };
}
poses! {
    SHUT "shape";
    BLUE_OPEN "shape-blue";
    GREEN_OPEN "shape-green";
    RED_OPEN "shape-red";
}

pub(crate) static TELEGRAPH: Recipe = Recipe {
    name: "THE TELEGRAPH",
    epithet: "in a storm it writes by itself",
    // All open at first: its parts are as strong as they are large there.
    blueprint: || drawn(include_str!("../../../../../art/monsters/boss-telegraph/shape-open.txt")),
    medal: Some(include_str!("../../../../../art/monsters/boss-telegraph/shape.txt")),
    poses: &[(0, &SHUT), (0, &BLUE_OPEN), (0, &GREEN_OPEN), (0, &RED_OPEN)],
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[TAPS, WAITS, TAPE, RESTS, TAPS, WAITS, TAPE, SPILLS] },
        Stage { standing: 2, pace: 1.0, steps: &[TAPS, WAITS, TAPE, RESTS, TAPS, WAITS, TAPE, SPILLS] },
        Stage { standing: 0, pace: 1.0, steps: &[TAPS, WAITS, TAPE, SPILLS] },
    ],
    along_a_wall: true,
    in_turn: DRUMS,
    room: RoomOf { storm: ROOM, ..NO_SHELTER },
    besides: Some(sends),
    rule: Some(writes),
    ..PLAIN
};

/// How far beside the middle each line is, in cells.
const LINES: [f32; 3] = [-57.0, 3.0, 57.0];
/// From the desk to a post: a wire, two gaps in it, wet at first.
macro_rules! line {
    ($wire:literal, $left:literal, $post:literal) => {
        [
            strip(Laid::Wire, ($wire, -9), ($wire + 1, -7)),
            strip(Laid::Wet, ($left, -7), ($left + 2, -1)),
            strip(Laid::Wire, ($wire, -1), ($wire + 1, 1)),
            strip(Laid::Wet, ($left, 1), ($left + 2, 7)),
            strip(Laid::Wire, ($wire, 7), ($wire + 1, 12)),
            strip(Laid::Post, ($post, 12), ($post + 2, 14)),
        ]
    };
}
const ROOM: &[Strip] = &{
    let [a, b, c] = [line!(-10, -10, -10), line!(0, 0, 0), line!(9, 8, 8)];
    [a[0], a[1], a[2], a[3], a[4], a[5], b[0], b[1], b[2], b[3], b[4], b[5], c[0], c[1], c[2], c[3], c[4], c[5]]
};
/// Where a message starts and ends, from the middle of the room, in cells; how fast it runs, and how
/// fast it burns back, in cells per tick.
const STARTS: f32 = -54.0;
const ENDS: f32 = 72.0;
const RUNS: f32 = 0.15;
const BURNS: f32 = 1.2;

/// It taps, the line lights up; the message leaves as it stops.
const TAPS: Step = Step { lasts: 216, moves: Move::Rule(0), does: &[], open: DRUMS, warns: true, yields: false };
const WAITS: Step = Step { lasts: 560, moves: Move::Still, warns: false, ..TAPS };
/// A drum turns: its tape flies across the room, over the lines, where one is.
const TAPE: Step = Step { lasts: 330, moves: Move::Rule(1), warns: false, ..TAPS };
const RESTS: Step = Step { lasts: 360, ..WAITS };
/// Its battery spills: all the gaps are wet again.
const SPILLS: Step = Step {
    lasts: 420,
    moves: Move::Rule(2),
    does: &[Timed { at: 180, every: 0, does: Do::Fan { count: 7, spread: 0.3, shot: DROP, ahead: 0 } }],
    ..TAPS
};
const DROP: Shot = Shot { color: 0, speed: 0.8, radius: 4.0, waits: 30, bounces: 0 };
const SPARK: Shot = Shot { color: 1, speed: 0.9, radius: 4.0, waits: 30, bounces: 0 };

/// How long a drum is open after its message; what one burnt back takes off it.
const BARE: u64 = 900;
const BURNT: f32 = 0.35;
/// How wide the post strikes, and how long before it shows.
const POST: f32 = 40.0;
const POST_WARNS: u64 = 171;
/// How much later the second message leaves.
const SECOND: u64 = 270;

/// How far a message is, in cells from the desk, and whether it goes back.
fn message(play: &Play, m: usize, tick: u64) -> Option<(f32, f32, bool)> {
    let of = play.each[m];
    if of.what == 0 || tick < of.from {
        return None;
    }
    let line = LINES[of.what as usize - 1];
    if of.until == 0 {
        return Some((line, (tick - of.from) as f32 * RUNS, false));
    }
    Some((line, (of.until - of.from) as f32 * RUNS - (tick - of.until) as f32 * BURNS, true))
}

fn sends(play: &Play, tick: u64) -> Besides {
    let messages = [0, 1].map(|m| message(play, m, tick).map(|(x, along, back)| ((x, STARTS + along), back)));
    let taps = play.step != usize::MAX && TELEGRAPH.step(*play).is_some_and(|s| s.moves == Move::Rule(0));
    let since = tick.saturating_sub(play.from);
    // Dots and dashes.
    let key_down =
        taps && [(20, 34), (52, 66), (84, 120), (138, 152), (170, 206)].iter().any(|t| (t.0..t.1).contains(&since));
    let lit = LINES.get((play.notes[0] - 1).max(0) as usize).copied().filter(|_| taps && play.notes[0] > 0);
    Besides::Line { messages, lit, key_down }
}

/// `notes`: the line about to carry a message, from 1. `each`: the messages under way, `what` being
/// the line, `until` the tick it was cut at.
fn writes(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let bare: Vec<usize> = (0..3).filter(|&k| (play.acts[k]..play.bare[k]).contains(&tick)).collect();
    arena.take_the_pose(
        0,
        match bare[..] {
            [] => 1,
            [k] => 2 + k,
            _ => 0,
        },
    );
    let Some(step) = TELEGRAPH.step(*play).filter(|_| play.from <= tick) else { return };
    let since = tick - play.from;
    let standing: Vec<usize> = (0..3).filter(|&k| arena.stands(DRUMS[k])).collect();
    let Some(&first) = standing.first() else { return };
    let last = standing.len() == 1;
    let me = arena.as_in_its_frame(arena.player_soon_at(0));
    match step.moves {
        Move::Rule(0) if since == 0 => {
            let near = |k: &&usize| (LINES[**k] - me.0).abs();
            let line = match play.stage {
                // Each in turn.
                0 => (play.notes[0].max(0) as usize) % 3,
                _ if last => (0..3).min_by(|a, b| near(&a).total_cmp(&near(&b))).expect("three"),
                _ => *standing.iter().min_by(|a, b| near(a).total_cmp(&near(b))).expect("some"),
            };
            play.notes[0] = line as i32 + 1;
        }
        Move::Rule(0) if tick + 1 >= play.until => {
            let line = play.notes[0] as u8;
            play.each[0] = super::Does { what: line, from: tick + 1, until: 0 };
            if last {
                // The line beside, on the side one is not.
                let beside = if line == 2 { if me.0 > 0.0 { 1 } else { 3 } } else { 2 };
                play.each[1] = super::Does { what: beside, from: tick + SECOND, until: 0 };
            }
        }
        Move::Rule(1) if since == 0 => {
            let y = arena.player_soon_at(110).1;
            let (cx, cy) = arena.middle_of_the_lair();
            let y = cy + (y - cy).clamp(-92.0, 92.0);
            let wide = arena.size_of_the_lair().0 / 2.0;
            arena.call_strike(Zone::Lane { from: (cx - wide, y), to: (cx + wide, y), half: 18.0 }, 171);
        }
        Move::Rule(2) if since == 180 => {
            arena.wet_the_ground(true, |_| true);
        }
        _ => {}
    }
    for m in 0..2 {
        let Some((x, along, is_back)) = message(play, m, tick) else { continue };
        let line = play.each[m].what as usize - 1;
        let drum = if arena.stands(DRUMS[line]) { line } else { first };
        if is_back {
            if along <= 0.0 {
                arena.wear_down(DRUMS[drum], BURNT, events);
                (play.acts[drum], play.bare[drum]) = (tick, tick + BARE);
                play.each[m].what = 0;
            }
            continue;
        }
        let long = ENDS - STARTS;
        let at = arena.in_its_frame((x, STARTS + along + 3.0));
        let on_it = |p: (f32, f32)| (p.0 - at.0).abs() < 11.0 && (p.1 - at.1).abs() <= 3.0;
        let ahead: Vec<bool> = arena.hollow_ground().filter(|g| on_it(g.0)).map(|g| g.1).collect();
        if !ahead.is_empty() && !ahead.contains(&true) {
            play.each[m].until = tick;
            continue;
        }
        let post = arena.in_its_frame((x, ENDS + 6.0));
        if tick == play.each[m].from + (long / RUNS) as u64 - POST_WARNS {
            arena.strike_there(post, POST, POST_WARNS);
        }
        if along >= long {
            arena.ring_from(post, 8, SPARK);
            (play.acts[drum], play.bare[drum]) = (tick, tick + BARE);
            play.each[m].what = 0;
        }
    }
}
