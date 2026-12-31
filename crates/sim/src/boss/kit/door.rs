// SPDX-License-Identifier: GPL-3.0-or-later
//! The Door, level 97: a door in its frame, with no wall, that walks. It wants its lamps, as any door does; a
//! lamp set stays set. Then it opens: do what one does with a door. All its bolts are on its back.

use super::{ASIDE, Besides, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, on};
use crate::arena::{Arena, DoorLamp, Events, LampState, SilenceSight, Voice, Zone, cell_of};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, turn, with_specks};
use crate::footprint::Side;
use crate::tuning::{HUSH_STAYS, SHOT_LEVELS, VIOLET};

const BOLTS: &[&str] = &["blue bolt", "green bolt", "red bolt"];

/// Many times those of others: shut, as it is first drawn, its bolts are but specks, and their size counts.
fn strength(letter: char) -> f32 {
    match letter {
        'b' => 400.0,
        'g' => 340.0,
        _ => 160.0,
    }
}

fn drawn(shape: &'static str) -> Blueprint {
    Blueprint {
        in_order: true,
        reads: |rows| with_specks(rows, "bgr"),
        pivots: vec![(64.0, 33.0)],
        ..Blueprint::new(
            shape,
            vec![
                Piece::new(BOLTS[0], 'b', ALL, Role::Limb),
                Piece::new(BOLTS[1], 'g', ALL, Role::Limb),
                Piece::new(BOLTS[2], 'r', ALL, Role::Core),
                Piece::new("boards", '#', ALL, Role::Armor),
            ],
            strength,
        )
    }
}

macro_rules! shape {
    ($file:literal) => {
        include_str!(concat!("../../../../../art/monsters/boss-door/", $file, ".txt"))
    };
}
macro_rules! poses {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe { blueprint: || drawn(shape!($file)), ..PLAIN };)*
        const POSES: &[(usize, &Recipe)] = &[$((0, &$name)),*];
    };
}
poses! {
    SHUT_GREEN "shape-shut-green";
    SHUT_RED "shape-shut-red";
    BITE "shape-bites";
    BITE_GREEN "shape-bites-green";
    BITE_RED "shape-bites-red";
    HANGS "shape-askew";
    HANGS_GREEN "shape-askew-green";
    HANGS_RED "shape-askew-red";
    BACK "shape-draws-back";
    BACK_GREEN "shape-draws-back-green";
    BACK_RED "shape-draws-back-red";
    WIDE "shape-open";
    WIDE_GREEN "shape-open-green";
    WIDE_RED "shape-open-red";
}
/// Its drawings, the first of three: one for each bolt that is gone.
const SHUT: usize = 0;
const BITING: usize = 3;
const ASKEW: usize = 6;
const DRAWN_BACK: usize = 9;
const WIDE_OPEN: usize = 12;

pub(crate) static DOOR: Recipe = Recipe {
    name: "THE DOOR",
    epithet: "you have opened a hundred of them",
    blueprint: || drawn(shape!("shape-shut")),
    medal: Some(shape!("shape")),
    poses: POSES,
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[PROWLS, BITES, PROWLS, SLAMS] },
        Stage { standing: 2, pace: 1.0, steps: &[PROWLS, BITES, PROWLS, BAR, PROWLS, SLAMS] },
        Stage { standing: 0, pace: 1.0, steps: &[PROWLS, BITES, PROWLS, BAR] },
    ],
    aside: &[BEHIND_IT, HANGS_ASKEW, OPENS],
    keeps_aside: true,
    helpless: 0.8,
    goes_on: true,
    one_by_one: true,
    drawn: Some(Side::Bottom),
    in_turn: BOLTS,
    room: RoomOf { plates: true, ..NO_SHELTER },
    rule: Some(wants_its_lamps),
    besides: Some(|play, tick| Besides::Silence(sight(play, tick))),
    ..PLAIN
};

const PROWLS: Step = Step { lasts: 560, moves: Move::Rule(0), does: &[], open: BOLTS, warns: false, yields: false };
const BITES: Step = Step { lasts: 460, moves: Move::Rule(1), warns: true, ..PROWLS };
const SLAMS: Step = Step { lasts: 260, moves: Move::Rule(2), warns: true, ..PROWLS };
/// "Closed": a bar comes down from wall to wall.
const BAR: Step = Step { lasts: 330, moves: Move::Rule(3), warns: true, ..PROWLS };
/// One went through: it looks for one before it.
const BEHIND_IT: Step = Step { lasts: 810, moves: Move::Rule(4), ..PROWLS };
const HANGS_ASKEW: Step = Step { lasts: 324, moves: Move::Rule(5), ..PROWLS };
/// Very dignified.
const OPENS: Step = Step { lasts: 780, moves: Move::Rule(6), ..PROWLS };

const SHOWS: u64 = 171;
/// Its lamps, from its point as it is drawn: where, half their size; red, blue, green, violet. The two in the
/// middle are on its leaves.
const LAMPS: [((f32, f32), (f32, f32)); 4] = [
    ((-44.0, 20.0), (14.0, 9.0)),
    ((-11.0, 19.0), (9.0, 8.0)),
    ((12.0, 20.0), (10.0, 9.0)),
    ((43.0, 19.0), (16.0, 8.0)),
];
const COLORS: [f32; 4] = [SHOT_LEVELS[2], SHOT_LEVELS[0], SHOT_LEVELS[1], VIOLET];
/// How high the waves of its color have to be there, squared, and for how many ticks in all.
const SUNG: f32 = 0.0012;
const SETS: i32 = 130;
/// From its second stage on, a scrap of the Silence hangs over the red and the blue one: the other voice first,
/// for so many ticks, then two seconds.
const WORD: i32 = 24;
const WALKS: f32 = 0.5;
const RUNS: f32 = 1.4;
const FAR: f32 = 84.0;
const WALLS: f32 = 62.0;
const BITE_HALF: f32 = 28.0;
const BAR_HALF: f32 = 15.0;
/// Half the way between its leaves, as deep as it is.
const WAY: (f32, f32) = (21.0, 14.0);
const SPLINTER: Shot = Shot { color: 0, speed: 0.8, radius: 4.0, waits: 0, bounces: 0 };

/// Whether it wants that lamp in this stage.
fn wants(stage: usize, lamp: usize) -> bool {
    match stage {
        0 => lamp < 2,
        1 => lamp < 3,
        _ => true,
    }
}

fn is_covered(stage: usize, lamp: usize) -> bool {
    stage == 1 && lamp < 2
}

fn sight(play: &Play, tick: u64) -> Option<SilenceSight> {
    let step = DOOR.step(*play)?.moves;
    let is_shut = matches!(step, Move::Rule(0 | 3));
    let lamp = |n: usize| {
        if !is_shut && (n == 1 || n == 2) {
            return None;
        }
        let state = match () {
            _ if !wants(play.stage, n) => LampState::Boarded,
            _ if play.each[n].what == 1 => LampState::Set,
            _ => LampState::Lit(play.runs[n + 1].to.0 / SETS as f32),
        };
        let scrap = (is_covered(play.stage, n) && play.each[n].what == 0).then(|| {
            let left = play.each[n].until.saturating_sub(tick) as f32 / HUSH_STAYS as f32;
            (left > 0.0).then_some((if n == 0 { Voice::Big } else { Voice::Small }, left.min(1.0)))
        });
        Some(DoorLamp { at: on(play.runs[0].at, play.swings, LAMPS[n].0), color: COLORS[n], state, scrap })
    };
    let bar =
        (step == Move::Rule(3) && play.from <= tick).then(|| (play.left, play.prey, (tick - play.from) as f32 / 180.0));
    Some(SilenceSight::Door { front: play.swings, lamps: [0, 1, 2, 3].map(lamp), bar })
}

/// `runs[0].at`: where it is; `runs[1..5].to.0`: for how long each lamp was sung to; `each[..]`: whether it is set,
/// for how long the other voice was heard at its scrap, until when that is open; `swings`: the way its front is;
/// `notes[0]`: whether one stands between its leaves; `notes[1]`: how many times it bit; `left`, `prey`: the ends
/// of the bar.
fn wants_its_lamps(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let k = arena.first_left(&BOLTS[..2]);
    let step = DOOR.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    if play.runs[0].at == (0.0, 0.0) {
        arena.takes_its_mark(play, 0);
        play.swings = arena.front_of(0);
    }
    play.lays_bare(BOLTS.len(), is(4) || is(5), tick);
    if step.is_none() {
        return;
    }
    let me = arena.player_soon_at(0);
    let c = play.runs[0].at;
    let to_me = (me.1 - c.1).atan2(me.0 - c.0);
    let unset = |play: &mut Play| {
        (0..4).for_each(|n| {
            play.each[n] = Default::default();
            play.runs[n + 1].to.0 = 0.0;
        });
    };

    if is(4) || is(5) {
        if tick.is_multiple_of(3) {
            arena.take_the_pose(0, if is(4) { WIDE_OPEN } else { ASKEW } + k);
        }
        if tick + 1 >= play.until {
            if is(4) {
                unset(play);
            }
            if arena.stage_of(&DOOR) != play.stage {
                unset(play);
            }
            play.stage = arena.stage_of(&DOOR);
            arena.take_the_pose(0, SHUT + k);
        }
        return;
    }
    if is(6) {
        if since == 0 {
            play.notes[0] = 0;
            arena.take_the_pose(0, WIDE_OPEN + k);
            arena.puts_a_body(0, c, play.swings, false);
        }
        // How far before it one is, and how far aside.
        let (sin, cos) = play.swings.sin_cos();
        let (dx, dy) = (me.0 - c.0, me.1 - c.1);
        let (ahead, aside) = (dx * cos + dy * sin, dy * cos - dx * sin);
        if aside.abs() < WAY.0 && ahead.abs() < WAY.1 {
            play.notes[0] = 1;
        }
        if play.notes[0] == 1 && ahead < -WAY.1 {
            arena.call_off_the_strikes();
            play.goes_on_to(ASIDE, tick, BEHIND_IT.lasts);
            return;
        }
        if tick + SHOWS + 1 == play.until {
            arena.strike_there(c, WAY.0 + 1.0, SHOWS);
        }
        if tick + 1 >= play.until {
            unset(play);
            arena.take_the_pose(0, SHUT + k);
        }
        return;
    }

    if is(0) || is(3) {
        listens(arena, play, tick);
        if (0..4).all(|n| !wants(play.stage, n) || play.each[n].what == 1) {
            play.goes_on_to(ASIDE + 2, tick, OPENS.lasts);
            return;
        }
    }
    if is(1) {
        if since == 0 {
            play.aimed = arena.on_to_the_wall(c, arena.player_soon_at(40));
            play.swings = (play.aimed.1 - c.1).atan2(play.aimed.0 - c.0);
            arena.take_the_pose(0, BITING + k);
            arena.puts_a_body(0, c, play.swings, false);
            arena.call_strike(Zone::Lane { from: c, to: play.aimed, half: BITE_HALF }, SHOWS);
        }
        let end = arena.within_the_walls(play.aimed, WALLS);
        let (dx, dy) = (end.0 - c.0, end.1 - c.1);
        let left = dx.hypot(dy);
        if since >= SHOWS && left > RUNS {
            play.runs[0].at = (c.0 + RUNS * dx / left, c.1 + RUNS * dy / left);
        }
        if since >= SHOWS && left <= RUNS || tick + 1 >= play.until {
            // Twice, in the end.
            play.notes[1] = if play.stage == 2 { (play.notes[1] + 1) % 2 } else { 0 };
            if play.notes[1] == 1 {
                (play.from, play.until) = (tick + 1, tick + 1 + BITES.lasts);
                return;
            }
            play.swings = to_me;
            arena.take_the_pose(0, ASKEW + k);
            arena.puts_a_body(0, play.runs[0].at, to_me, false);
            play.goes_on_to(ASIDE + 1, tick, HANGS_ASKEW.lasts);
            return;
        }
        if tick.is_multiple_of(3) {
            arena.puts_a_body(0, play.runs[0].at, play.swings, false);
        }
        return;
    }
    if is(2) {
        if since == 0 {
            arena.take_the_pose(0, DRAWN_BACK + k);
            arena.blow_later(Zone::Disc { at: on(c, play.swings, (0.0, 52.0)), radius: 56.0 }, 0.8, (162, 60));
        }
        if since == 162 {
            arena.take_the_pose(0, SHUT + k);
            arena.fan_from_a_body(0, (7, 0.2), SPLINTER, 0);
        }
    }
    if is(3) && since == 0 {
        let beside = (-play.swings.sin(), play.swings.cos());
        play.left = arena.on_to_the_wall(me, (me.0 + 60.0 * beside.0, me.1 + 60.0 * beside.1));
        play.prey = arena.on_to_the_wall(me, (me.0 - 60.0 * beside.0, me.1 - 60.0 * beside.1));
        arena.call_strike(Zone::Lane { from: play.left, to: play.prey, half: BAR_HALF }, 180);
    }
    if tick.is_multiple_of(3) {
        // Nobody goes round it.
        let most = if is(0) { 0.1 } else { 0.0 };
        play.swings += turn(play.swings, to_me).clamp(-most, most);
        let far = (me.0 - c.0).hypot(me.1 - c.1);
        if is(0) && !(FAR - 20.0..=FAR + 4.0).contains(&far) {
            let way = if far > FAR { 3.0 * WALKS } else { -3.0 * WALKS };
            let to = (c.0 + way * play.swings.cos(), c.1 + way * play.swings.sin());
            play.runs[0].at = arena.within_the_walls(to, WALLS);
        }
        if !is(2) {
            arena.take_the_pose(0, SHUT + k);
        }
        arena.puts_a_body(0, play.runs[0].at, play.swings, false);
    }
}

/// What it hears at its lamps: each counts its own color, those under a scrap only as an answer.
fn listens(arena: &Arena, play: &mut Play, tick: u64) {
    for n in (0..4).filter(|&n| wants(play.stage, n)) {
        if play.each[n].what == 1 {
            continue;
        }
        let at = on(play.runs[0].at, play.swings, LAMPS[n].0);
        let hears = |color: f32| arena.sung_there(at, LAMPS[n].1, color) > SUNG;
        if is_covered(play.stage, n) {
            let word = &mut play.each[n];
            // The other voice, alone; `from` counts it.
            word.from = if hears(COLORS[1 - n]) && !arena.sang_both(cell_of(at), tick) { word.from + 1 } else { 0 };
            if word.from >= WORD as u64 {
                word.until = tick + HUSH_STAYS;
            }
            if tick >= word.until {
                continue;
            }
        }
        if hears(COLORS[n]) {
            play.runs[n + 1].to.0 += 1.0;
            if is_covered(play.stage, n) {
                play.each[n].until = tick + HUSH_STAYS;
            }
        }
        if play.runs[n + 1].to.0 >= SETS as f32 {
            play.each[n].what = 1;
        }
    }
}
