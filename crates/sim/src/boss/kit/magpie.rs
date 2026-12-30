// SPDX-License-Identifier: GPL-3.0-or-later
//! The Magpie, level 89: what she takes is one of your two voices, the one you used last. She struts about
//! with it, and only its own color stops her: sing it with the other one, through the leaves.

use super::{ASIDE, Besides, Laid, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, strip};
use crate::arena::{Arena, Events, GardenSight, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, turn, with_specks};
use crate::footprint::Side;
use crate::tuning::SHOT_LEVELS;

const WING: &str = "wing";
const TAIL: &str = "tail";
const BREAST: &str = "breast";
const OPEN: &[&str] = &[WING, TAIL, BREAST];

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 29.0,
        'g' => 23.0,
        _ => 12.0,
    }
}

fn plain(rows: &[&str]) -> Vec<String> {
    with_specks(rows, "bgr")
}

/// The bead in her beak is no part of her: nothing breaks it.
fn beaded(rows: &[&str]) -> Vec<String> {
    let rows: Vec<String> = rows.iter().map(|r| r.replace(['b', 'r'], "o")).collect();
    with_specks(&rows.iter().map(String::as_str).collect::<Vec<_>>(), "bgr")
}

fn drawn(shape: &'static str, reads: fn(&[&str]) -> Vec<String>) -> Blueprint {
    Blueprint {
        in_order: true,
        reads,
        pivots: vec![(34.0, 46.0)],
        ..Blueprint::new(
            shape,
            vec![
                Piece::new(WING, 'b', ALL, Role::Limb),
                Piece::new(TAIL, 'g', ALL, Role::Limb),
                Piece::new(BREAST, 'r', ALL, Role::Core),
                Piece::new("feathers", '#', ALL, Role::Armor),
            ],
            strength,
        )
    }
}

macro_rules! poses {
    ($($name:ident $reads:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || {
                drawn(include_str!(concat!("../../../../../art/monsters/boss-magpie/", $file, ".txt")), $reads)
            },
            ..PLAIN
        };)*
        const POSES: &[(usize, &Recipe)] = &[$((0, &$name)),*];
    };
}
poses! {
    SITS_GREEN plain "shape-sits-green";
    SITS_RED plain "shape-sits-red";
    WINGS plain "shape";
    WINGS_GREEN plain "shape-green";
    WINGS_RED plain "shape-red";
    FLAPS plain "shape-flies-2";
    FLAPS_GREEN plain "shape-flies-2-green";
    FLAPS_RED plain "shape-flies-2-red";
    CLAWS plain "shape-swoops";
    CLAWS_GREEN plain "shape-swoops-green";
    CLAWS_RED plain "shape-swoops-red";
    DROP plain "shape-drops";
    DROP_GREEN plain "shape-drops-green";
    DROP_RED plain "shape-drops-red";
    SCOLD plain "shape-scolds";
    SCOLD_GREEN plain "shape-scolds-green";
    SCOLD_RED plain "shape-scolds-red";
    WALK plain "shape-walks";
    WALK_GREEN plain "shape-walks-green";
    WALK_RED plain "shape-walks-red";
    STEP plain "shape-walks-2";
    STEP_GREEN plain "shape-walks-2-green";
    STEP_RED plain "shape-walks-2-red";
    BLUE beaded "shape-struts-blue-bead";
    BLUE_GREEN beaded "shape-struts-blue-bead-green";
    BLUE_RED beaded "shape-struts-blue-bead-red";
    BLUE_STEP beaded "shape-struts-blue-bead-2";
    BLUE_STEP_GREEN beaded "shape-struts-blue-bead-2-green";
    BLUE_STEP_RED beaded "shape-struts-blue-bead-2-red";
    RED beaded "shape-struts-red-bead";
    RED_GREEN beaded "shape-struts-red-bead-green";
    RED_RED beaded "shape-struts-red-bead-red";
    RED_STEP beaded "shape-struts-red-bead-2";
    RED_STEP_GREEN beaded "shape-struts-red-bead-2-green";
    RED_STEP_RED beaded "shape-struts-red-bead-2-red";
    LOOK plain "shape-looks";
    LOOK_GREEN plain "shape-looks-green";
    LOOK_RED plain "shape-looks-red";
}
/// By number, the first of three, one for each stage.
const SITTING: usize = 0;
const FLYING: [usize; 2] = [3, 6];
const SWOOPING: usize = 9;
const DROPPING: usize = 12;
const SCOLDING: usize = 15;
const WALKING: [usize; 2] = [18, 21];
/// With the blue bead, then with the red one.
const STRUTTING: [[usize; 2]; 2] = [[24, 27], [30, 33]];
const LOOKING: usize = 36;

pub(crate) static MAGPIE: Recipe = Recipe {
    name: "THE MAGPIE",
    epithet: "it was only lying there",
    blueprint: || drawn(include_str!("../../../../../art/monsters/boss-magpie/shape-sits.txt"), plain),
    medal: Some(include_str!("../../../../../art/monsters/boss-magpie/shape.txt")),
    poses: POSES,
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[FLIES, SWOOPS, FLIES, SCOLDS, FLIES, SWOOPS, FLIES, DROPS] },
        Stage { standing: 2, pace: 1.0, steps: &[FLIES, SWOOPS, FLIES, DROPS] },
        Stage { standing: 0, pace: 1.0, steps: &[FLIES, SWOOPS, FLIES, SCOLDS, FLIES, SWOOPS, DROPS] },
    ],
    aside: &[SITS, LOOKS, STRUTS],
    keeps_aside: true,
    helpless: 2.0,
    goes_on: true,
    one_by_one: true,
    drawn: Some(Side::Bottom),
    in_turn: OPEN,
    room: RoomOf {
        laid: &[
            strip(Laid::Clipped(SHOT_LEVELS[0]), (-18, -4), (-10, 4)),
            strip(Laid::Clipped(SHOT_LEVELS[2]), (10, -4), (18, 4)),
            strip(Laid::Loose(SHOT_LEVELS[1]), (-4, -17), (4, -9)),
            strip(Laid::Tub(SHOT_LEVELS[1]), (-2, 12), (2, 16)),
        ],
        ..NO_SHELTER
    },
    rule: Some(takes_a_voice),
    besides: Some(|play, _| Besides::Garden(in_her_beak(play))),
    ..PLAIN
};

/// By number, as they are laid: two clipped, the loose one, the tub.
const CLIPPED: [usize; 2] = [0, 1];
const TUB: usize = 3;

const FLIES: Step = Step { lasts: 300, moves: Move::Rule(0), does: &[], open: OPEN, warns: false, yields: false };
const SWOOPS: Step = Step { lasts: 420, moves: Move::Rule(1), warns: true, ..FLIES };
const DROPS: Step = Step { lasts: 4 * APART + SHOWS + 40, moves: Move::Rule(2), warns: true, ..FLIES };
const SCOLDS: Step = Step { lasts: 330, moves: Move::Rule(3), warns: true, ..FLIES };
const SITS: Step = Step { lasts: 810, moves: Move::Rule(4), ..FLIES };
/// For what she missed, on the ground; or preening, once she dropped a voice.
const LOOKS: Step = Step { lasts: 260, moves: Move::Rule(5), ..FLIES };
/// With one of your voices.
const STRUTS: Step = Step { lasts: KEEPS, moves: Move::Rule(6), ..FLIES };

const SHOWS: u64 = 171;
/// She drops it by herself after that long.
const KEEPS: u64 = 1260;
const SWOOP_HALF: f32 = 18.0;
const SWOOP: f32 = 1.5;
const STOPS: f32 = 48.0;
const APART: u64 = 63;
/// How far before her the bead is, and how much of its color has to be sung there.
const BEAD: f32 = 36.0;
const ENOUGH: f32 = 0.06;
const STRUT: f32 = 0.55;
const SCREECH: Shot = Shot { color: 0, speed: 0.85, radius: 4.0, waits: 0, bounces: 0 };

/// `notes[0]`: the voice she has, 1 or 2, none at 0; `notes[1]`: which one rolls back.
fn in_her_beak(play: &Play) -> Option<GardenSight> {
    if play.left == (0.0, 0.0) {
        return None;
    }
    let (sin, cos) = play.swings.sin_cos();
    let c = play.runs[0].at;
    let color = |n: i32| SHOT_LEVELS[if n == 1 { 0 } else { 2 }];
    let bead = match play.aside() {
        Some(2) => Some(((c.0 + BEAD * cos, c.1 + BEAD * sin), color(play.notes[0]))),
        Some(0) if play.notes[1] > 0 => Some((play.runs[1].at, color(play.notes[1]))),
        _ => None,
    };
    Some(GardenSight::Bead { bead, nest: play.left })
}

/// `runs[0]`: where she is, and goes; `runs[1]`: the bead as it rolls back; `swings`: the way her front is;
/// `prey.0`: how much of its color was sung at the bead.
fn takes_a_voice(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let k = arena.first_left(&[WING, TAIL]);
    let step = MAGPIE.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let me = arena.player_soon_at(0);
    if play.runs[0].at == (0.0, 0.0) {
        arena.takes_its_mark(play, 0);
        play.swings = arena.front_of(0);
        let (m, (wide, high)) = (arena.middle_of_the_lair(), arena.size_of_the_lair());
        play.left = (m.0 + 0.5 * wide - 24.0, m.1 - 0.5 * high + 22.0);
        arena.take_the_pose(0, WALKING[0]);
        arena.give_the_voices_back();
    }
    // In her second stage she has pecked the two clipped ones bare; in the last one a tub is there.
    CLIPPED.into_iter().for_each(|n| arena.peck_bare(n, k > 0));
    arena.peck_bare(TUB, k < 2);
    let bare = is(4) || is(5);
    play.lays_bare(3, bare, tick);
    if step.is_none() {
        return;
    }
    let c = play.runs[0].at;
    let to_me = (me.1 - c.1).atan2(me.0 - c.0);
    let turns = |play: &mut Play, wants: f32, most: f32| {
        play.swings += turn(play.swings, wants).clamp(-most, most);
    };

    if is(4) || is(5) {
        if since == 0 {
            play.runs[0].to = arena.clear_of_the_trees(c, 62.0, STOPS);
            play.stage = arena.stage_of(&MAGPIE);
        }
        play.runs[0].at = play.runs[0].on_by(1.2).0;
        // It rolls back to you.
        if play.notes[1] > 0 {
            play.runs[1].to = me;
            let (at, left) = play.runs[1].on_by(1.6);
            play.runs[1].at = at;
            if left < 8.0 {
                play.notes[1] = 0;
            }
        }
        if tick.is_multiple_of(3) {
            if is(5) {
                turns(play, to_me, 0.015);
            }
            arena.take_the_pose(0, if is(4) { SITTING } else { LOOKING } + k);
            arena.puts_a_body(0, play.runs[0].at, play.swings, false);
        }
        if tick + 1 >= play.until {
            play.stage = arena.stage_of(&MAGPIE);
            play.notes[1] = 0;
        }
        return;
    }
    if is(6) {
        let voice = (play.notes[0] - 1).clamp(0, 1) as usize;
        let color = SHOT_LEVELS[if voice == 0 { 0 } else { 2 }];
        let (sin, cos) = play.swings.sin_cos();
        let bead = (c.0 + BEAD * cos, c.1 + BEAD * sin);
        play.prey.0 = 0.98 * play.prey.0 + arena.sung_there(bead, (13.0, 13.0), color);
        let is_struck = play.prey.0 > ENOUGH;
        if is_struck || tick + 1 >= play.until {
            arena.give_the_voices_back();
            play.notes = [0, if is_struck { play.notes[0] } else { 0 }, 0, 0];
            play.runs[1].at = bead;
            let (next, lasts) = if is_struck { (ASIDE, SITS.lasts) } else { (ASIDE + 1, LOOKS.lasts) };
            arena.take_the_pose(0, if is_struck { SITTING } else { LOOKING } + k);
            arena.puts_a_body(0, c, play.swings, false);
            play.goes_on_to(next, tick, lasts);
            return;
        }
        if tick.is_multiple_of(3) {
            turns(play, to_me, 0.03);
            // Up and down before the wall, once there is only her breast left.
            if k == 2 {
                let aside = (-play.swings.sin(), play.swings.cos());
                let way = if (since / 240).is_multiple_of(2) { 1.0 } else { -1.0 };
                let to = (c.0 + way * 3.0 * STRUT * aside.0, c.1 + way * 3.0 * STRUT * aside.1);
                play.runs[0].at = arena.within_the_walls(to, STOPS);
            }
            arena.take_the_pose(0, STRUTTING[voice][(since / 30 % 2) as usize] + k);
            arena.puts_a_body(0, play.runs[0].at, play.swings, false);
        }
        return;
    }

    if is(1) {
        if since == 0 {
            let ahead = arena.player_soon_at(45);
            let to = arena.on_to_the_wall(c, ahead);
            play.aimed = to;
            play.prey = c;
            play.runs[0].to = arena.within_the_walls(to, STOPS);
            play.swings = (ahead.1 - c.1).atan2(ahead.0 - c.0);
            // It wounds nobody: she takes something else.
            arena.call_a_shove(Zone::Lane { from: c, to, half: SWOOP_HALF }, SHOWS);
        }
        if since == SHOWS - 1 {
            let lane = Zone::Lane { from: play.prey, to: play.aimed, half: SWOOP_HALF };
            if lane.depth(me) > -3.0 {
                let voice = arena.last_voice();
                arena.take_a_voice(voice, KEEPS + 400);
                play.notes[0] = voice as i32 + 1;
            }
        }
        let (at, left) = play.runs[0].on_by(if since >= SHOWS { SWOOP } else { 0.0 });
        play.runs[0].at = at;
        if since >= SHOWS && left <= SWOOP || tick + 1 >= play.until {
            let at = arena.clear_of_the_trees(at, 62.0, STOPS);
            play.runs[0].at = at;
            play.swings = (me.1 - at.1).atan2(me.0 - at.0);
            play.prey.0 = 0.0;
            arena.puts_a_body(0, at, play.swings, false);
            if play.notes[0] > 0 {
                play.goes_on_to(ASIDE + 2, tick, STRUTS.lasts);
            } else {
                arena.take_the_pose(0, LOOKING + k);
                play.goes_on_to(ASIDE + 1, tick, LOOKS.lasts);
            }
            return;
        }
    }
    if is(2) && since.is_multiple_of(APART) && since <= 4 * APART {
        arena.strike_the_player(26.0, 24, SHOWS);
    }
    if is(3) && since >= 162 && (since - 162).is_multiple_of(54) && since < 162 + 3 * 54 {
        arena.fan_from_a_body(0, (3, 0.3), Shot { color: k.min(2), ..SCREECH }, 20);
    }
    if !is(1) {
        turns(play, to_me, 0.02);
    }
    if tick.is_multiple_of(3) {
        let way = play.way as f32;
        if is(0) {
            play.runs[0].at = arena.round_the_ship(0, c, 96.0, way, 3.0 * 0.75);
        } else if is(2) {
            play.runs[0].at = arena.round_the_ship(0, c, 40.0, way, 3.0 * 0.9);
        }
        let flaps = FLYING[(tick / 30 % 2) as usize];
        let pose = match () {
            _ if is(1) => SWOOPING,
            _ if is(2) => DROPPING,
            _ if is(3) => SCOLDING,
            _ => flaps,
        };
        arena.take_the_pose(0, pose + k);
        arena.puts_a_body(0, play.runs[0].at, play.swings, !is(3));
    }
    if is(0) && tick + 1 >= play.until {
        play.way = -play.way;
    }
}
