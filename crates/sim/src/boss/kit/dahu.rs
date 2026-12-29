// SPDX-License-Identifier: GPL-3.0-or-later
//! The Dahu, level 76, relief: its legs are shorter on one side, from always going round the hill the same
//! way. Keep quiet, let it pass, and call from behind, as grandfathers say: it turns round to look, its short
//! legs are on the wrong side, and it rolls down on its back.

use super::{ASIDE, Besides, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step};
use crate::arena::{Arena, Events, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, turn, with_specks};
use crate::footprint::Side;
use std::f32::consts::{FRAC_PI_2, PI};

const HORNS: &str = "horns";
const FLANK: &str = "flank";
const BELLY: &str = "belly";
const OPEN: &[&str] = &[HORNS, FLANK, BELLY];

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 28.0,
        'g' => 20.0,
        _ => 11.0,
    }
}

fn drawn(shape: &'static str) -> Blueprint {
    Blueprint {
        in_order: true,
        reads: |rows| with_specks(rows, "bgr"),
        pivots: vec![(38.0, 40.0)],
        ..Blueprint::new(
            shape,
            vec![
                Piece::new(HORNS, 'b', ALL, Role::Limb),
                Piece::new(FLANK, 'g', ALL, Role::Limb),
                Piece::new(BELLY, 'r', ALL, Role::Core),
                Piece::new("coat", '#', ALL, Role::Armor),
            ],
            strength,
        )
    }
}

macro_rules! poses {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || drawn(include_str!(concat!("../../../../../art/monsters/boss-dahu/", $file, ".txt"))),
            ..PLAIN
        };)*
    };
}
poses! {
    BACK_GREEN "shape-back-green";
    BACK_RED "shape-back-red";
    RUNS "shape";
    RUNS_GREEN "shape-green";
    RUNS_RED "shape-red";
    DOWN "shape-down";
    DOWN_GREEN "shape-down-green";
    DOWN_RED "shape-down-red";
    KICKS "shape-kicks";
    KICKS_GREEN "shape-kicks-green";
    KICKS_RED "shape-kicks-red";
    BUTTS_BLUE "shape-butts";
    BUTTS_GREEN "shape-butts-green";
    BUTTS_RED "shape-butts-red";
    WHISTLE "shape-whistles";
    WHISTLE_GREEN "shape-whistles-green";
    WHISTLE_RED "shape-whistles-red";
    THINK "shape-thinks";
    THINK_GREEN "shape-thinks-green";
    THINK_RED "shape-thinks-red";
    CLIMB "shape-climbs";
    CLIMB_GREEN "shape-climbs-green";
    CLIMB_RED "shape-climbs-red";
}
/// By number, the first of three, one for each stage.
const ON_ITS_BACK: usize = 0;
const EARS_UP: usize = 3;
const EARS_DOWN: usize = 6;
const LEG_OUT: usize = 9;
const HEAD_DOWN: usize = 12;
const MOUTH_ROUND: usize = 15;
const TURNED_ROUND: usize = 18;
const SIDEWAYS: usize = 21;

pub(crate) static DAHU: Recipe = Recipe {
    name: "THE DAHU",
    epithet: "nobody has ever caught one",
    blueprint: || drawn(include_str!("../../../../../art/monsters/boss-dahu/shape-back.txt")),
    medal: Some(include_str!("../../../../../art/monsters/boss-dahu/shape.txt")),
    poses: &[
        (0, &BACK_GREEN),
        (0, &BACK_RED),
        (0, &RUNS),
        (0, &RUNS_GREEN),
        (0, &RUNS_RED),
        (0, &DOWN),
        (0, &DOWN_GREEN),
        (0, &DOWN_RED),
        (0, &KICKS),
        (0, &KICKS_GREEN),
        (0, &KICKS_RED),
        (0, &BUTTS_BLUE),
        (0, &BUTTS_GREEN),
        (0, &BUTTS_RED),
        (0, &WHISTLE),
        (0, &WHISTLE_GREEN),
        (0, &WHISTLE_RED),
        (0, &THINK),
        (0, &THINK_GREEN),
        (0, &THINK_RED),
        (0, &CLIMB),
        (0, &CLIMB_GREEN),
        (0, &CLIMB_RED),
    ],
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[TROTS, KICKS_STONES, TROTS, BUTTS, TROTS, WHISTLES] },
        Stage { standing: 2, pace: 1.0, steps: &[TROTS, BUTTS, TROTS, KICKS_STONES, TROTS, WHISTLES] },
        Stage { standing: 0, pace: 1.0, steps: &[TROTS, BUTTS, TROTS, WHISTLES, TROTS, KICKS_STONES] },
    ],
    aside: &[THINKS, LIES, CLIMBS],
    keeps_aside: true,
    goes_on: true,
    one_by_one: true,
    drawn: Some(Side::Bottom),
    in_turn: OPEN,
    back: ORBIT,
    room: RoomOf { hill: Some(HILL), ..NO_SHELTER },
    rule: Some(goes_round_its_hill),
    besides: Some(|play, tick| {
        let calls = DAHU.step(*play).is_some_and(|s| s.moves == WHISTLES.moves);
        Besides::Marmots((calls && play.from <= tick).then(|| ((tick - play.from) as f32 / SHOWS as f32).min(1.0)))
    }),
    ..PLAIN
};

const TROTS: Step = Step { lasts: 520, moves: Move::Rule(0), does: &[], open: OPEN, warns: false, yields: false };
const KICKS_STONES: Step = Step { lasts: 220, moves: Move::Rule(1), warns: true, ..TROTS };
const BUTTS: Step = Step { lasts: 260, moves: Move::Rule(2), warns: true, ..TROTS };
const WHISTLES: Step = Step { lasts: 260, moves: Move::Rule(3), warns: true, ..TROTS };
/// Called from behind: half a second to think it over, then down it goes.
const THINKS: Step = Step { lasts: 130, moves: Move::Rule(4), ..TROTS };
const LIES: Step = Step { lasts: 810, moves: Move::Rule(5), ..TROTS };
/// Up again after a butt, its low side bare.
const CLIMBS: Step = Step { lasts: 600, moves: Move::Rule(6), ..TROTS };

const HILL: f32 = 33.0;
const ORBIT: f32 = 78.0;
/// How fast it goes round, by stage.
const PACES: [f32; 3] = [0.55, 0.65, 0.6];
const BUTT_SPEED: f32 = 1.3;
const BUTT_HALF: f32 = 16.0;
const SHOWS: u64 = 171;
/// How long nobody has to call for its ears to go down; how far off its front one is behind it.
const HUSH: u64 = 330;
const BEHIND: f32 = 1.75;
const ROLLS_AT: u64 = 90;
/// How far from the wall the middle of its back is, once it lies there.
const LIES_OFF: f32 = 30.0;
/// How far from the middle of that wall it lies, at most.
const ALONG: f32 = 34.0;
const STONE: Shot = Shot { color: 2, speed: 0.72, radius: 4.0, waits: 40, bounces: 1 };
const PEBBLE: Shot = Shot { color: 0, speed: 0.65, radius: 3.5, waits: 40, bounces: 0 };

/// The holes of the marmots, from the middle of its room, as shares of its half.
pub(crate) const HOLES: [(f32, f32); 4] = [(-0.9, -0.55), (0.9, -0.55), (0.9, 0.55), (-0.9, 0.55)];

/// `swings`: where it is round its hill, in radians; `runs[0]`: where that is, and where it runs or rolls
/// to; `way`: the way it goes round, -1 against the clock. `notes[0]`: whether its ears are down.
fn goes_round_its_hill(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let k = arena.first_standing(&[HORNS, FLANK]);
    let step = DAHU.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let (me, hill) = (arena.player_soon_at(0), arena.middle_of_the_lair());
    let round = |angle: f32| (hill.0 + ORBIT * angle.cos(), hill.1 + ORBIT * angle.sin());
    if play.runs[0].at == (0.0, 0.0) {
        let at = arena.point_of(0);
        play.swings = (at.1 - hill.1).atan2(at.0 - hill.0);
        play.runs[0].at = round(play.swings);
        play.way = -1;
        arena.take_the_pose(0, EARS_UP);
        arena.puts_a_body_as(0, play.runs[0].at, play.swings - FRAC_PI_2, false);
    }
    let bare = is(5) || is(6);
    play.lays_bare(3, bare, tick);
    if step.is_none() {
        return;
    }
    // It turned over for good once its flank was shorn, and its legs too.
    if k == 2 && play.way < 0 && is(0) {
        play.way = 1;
    }
    let way = play.way as f32;
    let mirrored = play.way > 0;
    let front = play.swings + way * FRAC_PI_2;
    let c = play.runs[0].at;
    let to_me = (me.1 - c.1).atan2(me.0 - c.0);

    if is(0) || is(1) || is(3) {
        // Its ears go down after a silence; a call then, from behind, and it turns round.
        let hush = arena.quiet_for() >= HUSH;
        if play.notes[0] == 1 && !events.fired.is_empty() {
            play.notes[0] = 0;
            if turn(front, to_me).abs() > BEHIND {
                play.begins(ASIDE, tick, THINKS.lasts);
                arena.take_the_pose(0, TURNED_ROUND + k);
                arena.puts_a_body_as(0, c, front + PI, mirrored);
                return;
            }
        }
        if hush {
            play.notes[0] = 1;
        }
    }
    if is(4) {
        if since < ROLLS_AT {
            return;
        }
        // Straight down to the nearest wall, never into a corner: nobody is shut in there with it.
        let (wide, high) = arena.size_of_the_lair();
        let (x, y) = (play.swings.cos() / wide, play.swings.sin() / high);
        let out = if x.abs() > y.abs() { FRAC_PI_2 - x.signum() * FRAC_PI_2 } else { y.signum() * FRAC_PI_2 };
        let at = (c.0 - hill.0, c.1 - hill.1);
        let to = if x.abs() > y.abs() {
            (hill.0 + x.signum() * (0.5 * wide - LIES_OFF), hill.1 + at.1.clamp(-ALONG, ALONG))
        } else {
            (hill.0 + at.0.clamp(-ALONG, ALONG), hill.1 + y.signum() * (0.5 * high - LIES_OFF))
        };
        let left = (THINKS.lasts.saturating_sub(since)).max(1) as f32;
        play.runs[0].at = (c.0 + (to.0 - c.0) / left, c.1 + (to.1 - c.1) / left);
        if tick.is_multiple_of(3) || left <= 1.0 {
            // The left of the drawing to the wall.
            let lies = out + way * FRAC_PI_2;
            arena.take_the_pose(0, ON_ITS_BACK + k);
            arena.puts_a_body_as(0, play.runs[0].at, lies, mirrored);
        }
        if tick + 1 >= play.until {
            play.goes_on_to(ASIDE + 1, tick, LIES.lasts);
        }
        return;
    }
    if is(5) {
        arena.take_the_pose(0, ON_ITS_BACK + k);
        if tick + 1 >= play.until {
            play.goes_on_to(ASIDE + 2, tick, CLIMBS.lasts);
            play.notes[0] = 0;
        }
        return;
    }
    if is(6) {
        let to = round(play.swings);
        let left = CLIMBS.lasts.saturating_sub(since).max(1) as f32;
        play.runs[0].at = (c.0 + (to.0 - c.0) / left, c.1 + (to.1 - c.1) / left);
        if tick.is_multiple_of(3) {
            // Its low side to the ship: the left of the drawing.
            let was = arena.front_of(0);
            let turned = was + turn(was, to_me + way * FRAC_PI_2).clamp(-0.12, 0.12);
            arena.take_the_pose(0, SIDEWAYS + k);
            arena.puts_a_body_as(0, play.runs[0].at, turned, mirrored);
        }
        return;
    }
    if is(2) {
        if since == 0 {
            // Down to her; but not over its own hill: then straight down.
            let ahead = arena.player_soon_at(50);
            let along = (ahead.0 - c.0, ahead.1 - c.1);
            let toward = ((hill.0 - c.0) * along.0 + (hill.1 - c.1) * along.1) / along.0.hypot(along.1).max(1.0);
            let beside = (ORBIT.powi(2) - toward.powi(2)).max(0.0).sqrt();
            let is_over = toward > 0.0 && beside < HILL + BUTT_HALF + 6.0;
            let ahead = if is_over { (2.0 * c.0 - hill.0, 2.0 * c.1 - hill.1) } else { ahead };
            let far = (ahead.0 - c.0).hypot(ahead.1 - c.1).max(1.0);
            let to = arena.on_to_the_wall(c, ahead);
            play.runs[0].to = arena.within_the_walls(to, LIES_OFF);
            let from = (c.0 + 12.0 * (ahead.0 - c.0) / far, c.1 + 12.0 * (ahead.1 - c.1) / far);
            arena.call_strike(Zone::Lane { from, to, half: BUTT_HALF }, SHOWS);
        }
        let run = play.runs[0];
        if since >= SHOWS {
            play.runs[0].at = run.on_by(BUTT_SPEED).0;
        }
        if tick.is_multiple_of(3) {
            arena.take_the_pose(0, HEAD_DOWN + k);
            let toward = (run.to.1 - run.at.1).atan2(run.to.0 - run.at.0);
            let front = if (run.to.0 - run.at.0).hypot(run.to.1 - run.at.1) > 3.0 { toward } else { arena.front_of(0) };
            arena.puts_a_body_as(0, play.runs[0].at, front, mirrored);
        }
        if tick + 1 >= play.until {
            let at = play.runs[0].at;
            play.swings = (at.1 - hill.1).atan2(at.0 - hill.0);
            play.goes_on_to(ASIDE + 2, tick, CLIMBS.lasts);
        }
        return;
    }
    if is(1) && (since == 162 || k > 0 && since == 200) {
        arena.fan_from_a_body(0, (5, 0.34), STONE, 0);
    }
    if is(1) && tick + 1 >= play.until {
        // It gets its breath back, where it is.
        play.goes_on_to(ASIDE + 2, tick, CLIMBS.lasts);
        return;
    }
    if is(3) && since == SHOWS {
        let (wide, high) = arena.size_of_the_lair();
        for (x, y) in HOLES {
            let hole = (hill.0 + 0.5 * wide * x, hill.1 + 0.5 * high * y);
            arena.throw_there(hole, me, PEBBLE);
        }
    }
    play.swings += way * PACES[k] / ORBIT;
    play.runs[0].at = round(play.swings);
    if tick.is_multiple_of(3) {
        let pose = match () {
            _ if is(1) => LEG_OUT,
            _ if is(3) => MOUTH_ROUND,
            _ if play.notes[0] == 1 => EARS_DOWN,
            _ => EARS_UP,
        };
        arena.take_the_pose(0, pose + k);
        arena.puts_a_body_as(0, play.runs[0].at, play.swings + way * FRAC_PI_2, mirrored);
    }
}
