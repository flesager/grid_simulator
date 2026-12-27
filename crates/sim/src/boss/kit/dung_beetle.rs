// SPDX-License-Identifier: GPL-3.0-or-later
//! The Dung Beetle, level 46: it rolls its ball backward, head down, and looks at the sky to know
//! where to. The ball is of sand: red turns it to glass, and its feet slip on that; blue breaks it
//! while it is hot, and it falls on its nose.

use super::{ASIDE, Besides, Do, Ground, Move, NO_SHELTER, PLAIN, Play, Recipe, Shot, Stage, Step, Timed};
use crate::arena::{Arena, Events, Run};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of, turn};
use crate::footprint::Side;

const CASES: [&str; 2] = ["left case", "right case"];
const BELLY: &str = "belly";
const SHUT: &[&str] = &[CASES[0], CASES[1]];
const ON_ITS_BACK: &[&str] = &[CASES[0], CASES[1], BELLY];

fn strength(letter: char) -> f32 {
    if letter == 'g' { 65.0 } else { 190.0 }
}

/// What it is made of, on any of its drawings: the cells of what is not on one are in its corners.
fn pieces(wide: usize) -> Vec<Piece> {
    vec![
        Piece::new(CASES[0], 'g', (0, 0, wide / 2, 80), Role::Limb),
        Piece::new(CASES[1], 'g', ALL, Role::Limb),
        Piece::new(BELLY, 'r', ALL, Role::Core),
        Piece::new("shell", '#', ALL, Role::Armor),
    ]
}

/// The drawing, and a cell of each color that is not on it: in a corner, or under its shell.
fn with_all_of_it(shape: &[&str]) -> Vec<String> {
    let (wide, high) = (shape[0].len(), shape.len());
    let mut all = Canvas::new((wide, high));
    all.lay(shape, (0, 0), (0, 0));
    let has = |letter: char| shape.iter().any(|row| row.contains(letter));
    if !has('g') {
        all.fill((0, high - 2), (2, 2), b'g');
        all.fill((wide - 2, high - 2), (2, 2), b'g');
    }
    if !has('r') {
        // White round it, or the dark of the shell would be of it.
        all.fill((wide / 2 - 2, 33), (4, 4), b'#');
        all.fill((wide / 2 - 1, 34), (2, 2), b'r');
    }
    all.rows()
}

macro_rules! drawn {
    ($name:ident, $file:literal, $wide:literal, $point:expr) => {
        static $name: Recipe = Recipe {
            blueprint: || Blueprint {
                in_order: true,
                reads: with_all_of_it,
                pivots: vec![$point],
                ..Blueprint::new(
                    include_str!(concat!("../../../../../art/monsters/boss-dung-beetle/", $file, ".txt")),
                    pieces($wide),
                    strength,
                )
            },
            ..PLAIN
        };
    };
}
drawn!(RUNNING, "shape-run", 64, (32.0, 22.0));
drawn!(SKYWARD, "shape-sky", 64, (32.0, 23.0));
drawn!(ON_BACK, "shape-back", 72, (36.0, 28.0));
drawn!(BARE, "shape-bare", 62, (31.0, 30.0));
drawn!(BARE_RUNNING, "shape-run-bare", 64, (32.0, 22.0));
drawn!(BARE_SKYWARD, "shape-sky-bare", 64, (32.0, 23.0));
drawn!(BARE_ON_BACK, "shape-back-bare", 56, (28.0, 28.0));
/// How it is drawn: the same again, four further, once its cases are gone.
const PUSHES: usize = 0;
const RUNS: usize = 1;
const LOOKS_UP: usize = 2;
const LIES: usize = 3;

macro_rules! ball {
    ($name:ident, $file:literal, $half:literal) => {
        static $name: Recipe = Recipe {
            blueprint: || Blueprint {
                pivots: vec![($half, $half)],
                ..Blueprint::new(
                    include_str!(concat!("../../../../../art/monsters/boss-dung-beetle/", $file, ".txt")),
                    vec![Piece::new(BALL, '#', ALL, Role::Armor)],
                    strength,
                )
            },
            ..PLAIN
        };
    };
}
const BALL: &str = "ball";
ball!(BALL_30, "shape-ball-30", 15.0);
ball!(BALL_45, "shape-ball-45", 22.0);
ball!(BALL_60, "shape-ball-60", 30.0);
ball!(GLASS_20, "shape-ball-20-glass", 10.0);
ball!(GLASS_30, "shape-ball-30-glass", 15.0);
ball!(GLASS_45, "shape-ball-45-glass", 22.0);
ball!(GLASS_60, "shape-ball-60-glass", 30.0);
/// How far it goes from its middle, by its size, from 0 to 3.
const RADIUS: [f32; 4] = [10.0, 15.0, 22.5, 30.0];

pub(crate) static DUNG_BEETLE: Recipe = Recipe {
    name: "THE DUNG BEETLE",
    epithet: "it steers by the stars",
    blueprint: || {
        let mut pieces = pieces(62);
        pieces.pop();
        pieces.push(Piece::new(BALL, '#', (0, BALL_AT.1 - 10, 62, BALL_AT.1 + 10), Role::Armor).of_body(1));
        pieces.push(Piece::new("shell", '#', ALL, Role::Armor));
        let shape = include_str!("../../../../../art/monsters/boss-dung-beetle/shape.txt");
        let pivots = vec![(31.0, 30.0), (BALL_AT.0 as f32, BALL_AT.1 as f32)];
        Blueprint { in_order: true, reads: with_its_ball, pivots, ..Blueprint::new(shape, pieces, strength) }
    },
    medal: Some(include_str!("../../../../../art/monsters/boss-dung-beetle/shape.txt")),
    poses: &[
        (0, &RUNNING),
        (0, &SKYWARD),
        (0, &ON_BACK),
        (0, &BARE),
        (0, &BARE_RUNNING),
        (0, &BARE_SKYWARD),
        (0, &BARE_ON_BACK),
        (1, &BALL_30),
        (1, &BALL_45),
        (1, &BALL_60),
        (1, &GLASS_20),
        (1, &GLASS_30),
        (1, &GLASS_45),
        (1, &GLASS_60),
    ],
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[LOOKS, PUSH, RESTS, LOOKS, PUSH, RESTS, DRAWS_BACK, KICK, RESTS] },
        Stage { standing: 2, pace: 1.0, steps: &[LOOKS, PUSH, RESTS, DRAWS_BACK, KICK, RESTS] },
        Stage { standing: 0, pace: 1.0, steps: &[LOOKS, PUSH, RESTS, DRAWS_BACK, KICK] },
    ],
    aside: &[FALLS, DIGS],
    keeps_aside: true,
    drawn: Some(Side::Bottom),
    room: NO_SHELTER,
    besides: Some(its_ball),
    rule: Some(rolls),
    ..PLAIN
};

/// Its first ball is under it on the drawing of both.
const BALL_AT: (usize, usize) = (31, 74);

fn with_its_ball(shape: &[&str]) -> Vec<String> {
    let mut all = Canvas::new((62, 86));
    let beetle = with_all_of_it(shape);
    let beetle: Vec<&str> = beetle.iter().map(String::as_str).collect();
    all.lay(&beetle, (0, 0), (0, 0));
    let ball = rows_of(include_str!("../../../../../art/monsters/boss-dung-beetle/shape-ball-20.txt"));
    all.lay(&ball, (10, 10), BALL_AT);
    all.rows()
}

/// It turns to where it will go, then looks at the sky: a full second, and its way shows.
const TURNS: u64 = 70;
const LOOKS: Step =
    Step { lasts: TURNS + 180, moves: Move::Own { half: 26.0 }, does: &[], open: SHUT, warns: true, yields: false };
/// Its way still shows, a little narrower: what tells one step from the other.
const PUSH: Step = Step { lasts: 520, moves: Move::Own { half: 25.0 }, warns: false, ..LOOKS };
/// The ball comes back off the wall; it catches its breath, and something falls on them.
const RESTS: Step = Step {
    lasts: 330,
    moves: Move::Rule(2),
    does: &[
        Timed { at: 90, every: 0, does: Do::Aim { ahead: 0, apart: 0.0 } },
        Timed { at: 91, every: 0, does: Do::Strike { ground: Ground::Prey { radius: 22.0 }, after: 160 } },
    ],
    warns: false,
    ..LOOKS
};
/// Both hind legs drawn back; then the ball alone, and it after it.
const DRAWS_BACK: Step = Step { lasts: TURNS + 190, moves: Move::Own { half: 24.0 }, ..LOOKS };
const KICK: Step = Step { lasts: 560, moves: Move::Own { half: 23.0 }, warns: false, ..LOOKS };
const FALLS: Step = Step { lasts: 720, moves: Move::Rule(4), open: ON_ITS_BACK, warns: false, ..LOOKS };
const DIGS: Step = Step { lasts: 360, moves: Move::Rule(5), warns: false, ..LOOKS };

/// How fast it pushes, by the size of its ball, how fast a kicked one goes, and it after it.
const PUSHING: [f32; 4] = [1.05, 0.95, 0.8, 0.65];
const KICKED: f32 = 1.4;
const CHASES: f32 = 0.95;
const SPLINTER: Shot = Shot { color: 0, speed: 0.85, radius: 3.5, waits: 30, bounces: 0 };
/// The heat that turns its ball to glass, and the cold that breaks it while it glows, so long.
const MELTS: f32 = 1.6;
const BREAKS: f32 = 0.7;
const GLOWS: i32 = 720;

const GROWS: i32 = -1;

fn its_ball(play: &Play, _: u64) -> Besides {
    Besides::Ball { glass: (play.notes[1] > 0).then(|| (play.notes[1] - 1) as f32 / GLOWS as f32) }
}

/// `notes`: how large its ball is, from 1, 0 for none; the ticks it still glows, 1 for cold glass and
/// 0 for sand; the heat or the cold it took, in thousandths; the bounces a kicked one has left, or
/// `GROWS` while more is about to stick to it. `runs`: where the ball is, and it, between two cells.
fn rolls(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    if play.step == usize::MAX {
        play.notes[0] = 1;
        // Broken when one left it: it has another by now.
        if !arena.has_a_body(1) {
            digs_one_up(arena, play);
        }
        return;
    }
    let Some(step) = DUNG_BEETLE.step(*play) else { return };
    let since = tick - play.from;
    let size = (play.notes[0].max(1) - 1) as usize;
    let radius = RADIUS[size];
    let bare = if SHUT.iter().any(|c| arena.stands(c)) { 0 } else { 4 };
    let has_a_ball = play.notes[0] > 0;
    let glass = if play.notes[1] > 0 { 4 } else { 0 };
    if has_a_ball {
        arena.take_the_pose(1, size + glass);
        let (cold, hot) = arena.cold_and_heat_round(1);
        let took = play.notes[2] as f32 / 1000.0 * 0.995;
        if play.notes[1] == 0 {
            play.notes[2] = (1000.0 * (took + hot)) as i32;
            if took + hot >= MELTS {
                (play.notes[1], play.notes[2]) = (GLOWS, 0);
                events.melted_sand += 1;
            }
        } else if play.notes[1] > 1 {
            play.notes[1] -= 1;
            play.notes[2] = (1000.0 * (took + cold)) as i32;
            if took + cold >= BREAKS {
                // It leaned on it.
                breaks(arena, play, events);
                play.goes_on_to(ASIDE, tick, FALLS.lasts);
                return;
            }
        }
    } else if play.aside().is_none() && step.moves != Move::Rule(4) {
        play.goes_on_to(ASIDE + 1, tick, DIGS.lasts);
        return;
    }
    // Where the ball is, and the way it is pushed.
    let ball = if has_a_ball { arena.point_of(1) } else { arena.point_of(0) };
    let me = arena.player_soon_at(if step.warns { 30 } else { 0 });
    play.warns = 1;
    match step.moves {
        moves if moves == LOOKS.moves || moves == DRAWS_BACK.moves => {
            if since == 0 {
                arena.takes_its_mark(play, 1);
            }
            let wanted = (me.1 - ball.1).atan2(me.0 - ball.0);
            if since < TURNS {
                let from = arena.point_of(0);
                let now = (ball.1 - from.1).atan2(ball.0 - from.0);
                let off = turn(now, wanted).clamp(-0.06, 0.06);
                arena.push_a_ball(ball, radius, now + off);
                play.swings = now + off;
            }
            if since == TURNS {
                // From here its way is settled.
                if moves == LOOKS.moves {
                    arena.take_the_pose(0, LOOKS_UP + bare);
                }
                play.runs[1].at = ball;
                play.runs[1].to = arena.end_of_a_roll(ball, me, radius);
            }
            play.body = if since < TURNS { 0 } else { 1 };
            if since < TURNS {
                play.runs[0].to = arena.point_of(0);
            }
        }
        moves if moves == PUSH.moves => {
            play.body = 1;
            if since == 0 {
                arena.take_the_pose(0, PUSHES + bare);
                if play.notes[1] > 0 {
                    // Its feet slip, the ball turns on it.
                    breaks(arena, play, events);
                    play.goes_on_to(ASIDE, tick, FALLS.lasts);
                    return;
                }
                let Run { at, to } = play.runs[1];
                play.swings = (to.1 - at.1).atan2(to.0 - at.0);
            }
            let (next, far) = play.runs[1].on_by(PUSHING[size]);
            if arena.push_a_ball(next, radius, play.swings) {
                play.runs[1].at = next;
            }
            arena.run_over(1, events);
            if far < 1.0 && since > 0 {
                play.until = tick + 1;
            }
        }
        Move::Rule(2) => {
            if since == 0 {
                arena.take_the_pose(0, PUSHES + bare);
                arena.takes_its_mark(play, 1);
                // Room behind it for who pushes it, however large it gets.
                play.runs[1].to = arena.within_the_walls(ball, RADIUS[(size + 1).min(3)] + 66.0);
                play.notes[3] = if size < 3 { GROWS } else { 0 };
            }
            let (next, far) = play.runs[1].on_by(0.7);
            // Behind it as it was, or, where a wall is in the way, from the middle of the room.
            let c = arena.middle_of_the_lair();
            let out = (ball.1 - c.1).atan2(ball.0 - c.0);
            let ways = [play.swings, play.swings + turn(play.swings, out).clamp(-0.06, 0.06), out];
            if let Some(way) = ways.into_iter().find(|&way| arena.push_a_ball(next, radius, way)) {
                (play.swings, play.runs[1].at) = (way, next);
            }
            // All it rolled over sticks to it, once it is off the wall.
            if far < 1.0 && play.notes[3] == GROWS {
                play.notes[3] = 0;
                if play.notes[1] == 0 {
                    play.notes[0] += 1;
                }
            }
        }
        moves if moves == KICK.moves => {
            play.body = 1;
            if since == 0 {
                if play.notes[1] > 0 {
                    breaks(arena, play, events);
                    play.goes_on_to(ASIDE, tick, FALLS.lasts);
                    return;
                }
                arena.takes_its_mark(play, 0);
                let (next, _) = play.runs[1].on_by(KICKED);
                play.left = (next.0 - play.runs[1].at.0, next.1 - play.runs[1].at.1);
                play.notes[3] = 3;
                arena.take_the_pose(0, RUNS + bare);
            }
            if play.notes[3] > 0 {
                play.notes[3] = arena.roll_a_ball(play, radius, play.notes[3]);
                let now = play.runs[1].at;
                let on = (now.0 + 100.0 * play.left.0, now.1 + 100.0 * play.left.1);
                play.runs[1].to = if play.notes[3] > 0 { arena.end_of_a_roll(now, on, radius) } else { now };
                arena.run_over(1, events);
            }
            let near = arena.hurry_to(play, 0, ball, CHASES) < radius + 34.0;
            if near && play.notes[3] <= 0 {
                let from = arena.point_of(0);
                play.swings = (ball.1 - from.1).atan2(ball.0 - from.0);
                if bare > 0 {
                    // Too fast: over it, on its back, and the ball bursts under it.
                    breaks(arena, play, events);
                    play.goes_on_to(ASIDE, tick, FALLS.lasts);
                    return;
                }
                play.until = tick + 1;
            }
        }
        Move::Rule(4) => {
            if since == 0 {
                arena.take_the_pose(0, LIES + bare);
            }
            if tick + 1 >= play.until {
                arena.take_the_pose(0, PUSHES + bare);
            }
        }
        Move::Rule(5) => {
            if since == 0 {
                arena.take_the_pose(0, PUSHES + bare);
            }
            if tick + 1 >= play.until {
                digs_one_up(arena, play);
            }
        }
        _ => {}
    }
}

/// Another ball, out of the ground behind it.
fn digs_one_up(arena: &mut Arena, play: &mut Play) {
    let c = arena.within_the_walls(arena.point_of(0), 80.0);
    play.notes = [1, 0, 0, 0];
    arena.show_a_body(1, 0, 0);
    arena.take_the_pose(1, 0);
    let ways = (0..16).map(|k| k as f32 * std::f32::consts::TAU / 16.0);
    play.swings = ways.into_iter().find(|&way| arena.push_a_ball(c, RADIUS[0], way)).unwrap_or(0.0);
}

fn breaks(arena: &mut Arena, play: &mut Play, events: &mut Events) {
    let at = arena.point_of(1);
    arena.send_away(1);
    arena.splinters_from(at, 8, SPLINTER, events);
    play.notes = [0; 4];
}
