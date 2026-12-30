// SPDX-License-Identifier: GPL-3.0-or-later
//! The Teakettle, level 86: a tanuki that takes its next leaf from a tree, and is what that leaf makes it: a
//! kettle, an umbrella. Make that leaf red meanwhile: a kettle on the fire.

use super::{ASIDE, Besides, Laid, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, strip};
use crate::arena::{Arena, Events, GardenSight, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, turn, with_specks};
use crate::footprint::Side;
use crate::tuning::SHOT_LEVELS;

const BELLY: &str = "belly";
const BACK: &str = "back";
const TAIL: &str = "tail";
const OPEN: &[&str] = &[BELLY, BACK, TAIL];
/// The color each stage breaks to, by number.
const COLORS: [usize; 3] = [2, 1, 0];

fn strength(letter: char) -> f32 {
    match letter {
        'r' => 11.0,
        'g' => 36.0,
        _ => 46.0,
    }
}

fn drawn(shape: &'static str, pivot: (f32, f32)) -> Blueprint {
    Blueprint {
        in_order: true,
        reads: |rows| with_specks(rows, "rgb"),
        pivots: vec![pivot],
        ..Blueprint::new(
            shape,
            vec![
                Piece::new(BELLY, 'r', ALL, Role::Limb),
                Piece::new(BACK, 'g', ALL, Role::Limb),
                Piece::new(TAIL, 'b', ALL, Role::Core),
                Piece::new("iron", '#', ALL, Role::Armor),
            ],
            strength,
        )
    }
}
const POINT: (f32, f32) = (33.0, 42.0);
const AXLE: (f32, f32) = (28.0, 27.0);

macro_rules! poses {
    ($($name:ident $at:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || {
                drawn(include_str!(concat!("../../../../../art/monsters/boss-teakettle/", $file, ".txt")), $at)
            },
            ..PLAIN
        };)*
        const POSES: &[(usize, &Recipe)] = &[$((0, &$name)),*];
    };
}
poses! {
    BOILS_GREEN POINT "shape-boils-green";
    BOILS_BLUE POINT "shape-boils-blue";
    ITSELF POINT "shape";
    ITSELF_GREEN POINT "shape-green";
    ITSELF_BLUE POINT "shape-blue";
    KETTLE POINT "shape-kettle";
    KETTLE_GREEN POINT "shape-kettle-green";
    KETTLE_BLUE POINT "shape-kettle-blue";
    RATTLES POINT "shape-kettle-rattles";
    RATTLES_GREEN POINT "shape-kettle-rattles-green";
    RATTLES_BLUE POINT "shape-kettle-rattles-blue";
    POURS POINT "shape-kettle-pours";
    POURS_GREEN POINT "shape-kettle-pours-green";
    POURS_BLUE POINT "shape-kettle-pours-blue";
    SIDE POINT "shape-kettle-side";
    SIDE_GREEN POINT "shape-kettle-side-green";
    SIDE_BLUE POINT "shape-kettle-side-blue";
    UMBRELLA POINT "shape-umbrella";
    UMBRELLA_GREEN POINT "shape-umbrella-green";
    UMBRELLA_BLUE POINT "shape-umbrella-blue";
    SPUN POINT "shape-umbrella-2";
    SPUN_GREEN POINT "shape-umbrella-2-green";
    SPUN_BLUE POINT "shape-umbrella-2-blue";
    SHUT POINT "shape-umbrella-shut";
    SHUT_GREEN POINT "shape-umbrella-shut-green";
    SHUT_BLUE POINT "shape-umbrella-shut-blue";
    ROLLS_ON AXLE "shape-kettle-rolls";
    ROLLS_OVER AXLE "shape-kettle-rolls-2";
}
/// By number, the first of three, one for each stage; it rolls the same in all.
const BOILING: usize = 0;
const AS_ITSELF: usize = 3;
const COLD: usize = 6;
const RATTLING: usize = 9;
const POURING: usize = 12;
const ON_ITS_SIDE: usize = 15;
const OPENED: [usize; 2] = [18, 21];
const CLOSED: usize = 24;
const ROLLING: usize = 27;

pub(crate) static TEAKETTLE: Recipe = Recipe {
    name: "THE TEAKETTLE",
    epithet: "put it on the fire",
    blueprint: || drawn(include_str!("../../../../../art/monsters/boss-teakettle/shape-boils.txt"), POINT),
    medal: Some(include_str!("../../../../../art/monsters/boss-teakettle/shape-kettle.txt")),
    poses: POSES,
    stages: &[Stage { standing: 0, pace: 1.0, steps: &[TROTS, ACTS, RESTS, AGAIN] }],
    aside: &[ON_THE_FIRE, LIES, RUSTLES],
    keeps_aside: true,
    helpless: 3.2,
    goes_on: true,
    one_by_one: true,
    drawn: Some(Side::Bottom),
    in_turn: OPEN,
    room: RoomOf {
        laid: &[
            strip(Laid::Loose(SHOT_LEVELS[0]), (-18, -14), (-10, -6)),
            strip(Laid::Loose(SHOT_LEVELS[1]), (10, -14), (18, -6)),
            strip(Laid::Loose(SHOT_LEVELS[0]), (10, 6), (18, 14)),
            strip(Laid::Loose(SHOT_LEVELS[1]), (-18, 6), (-10, 14)),
        ],
        ..NO_SHELTER
    },
    rule: Some(is_what_it_wears),
    besides: Some(|play, _| Besides::Garden(rustle(play))),
    ..PLAIN
};

/// To its next tree, as itself.
const TROTS: Step = Step { lasts: 600, moves: Move::Rule(0), does: &[], open: OPEN, warns: false, yields: false };
/// A kettle rolls; an umbrella spins.
const ACTS: Step = Step { lasts: 460, moves: Move::Rule(1), warns: true, ..TROTS };
const RESTS: Step = Step { lasts: 150, moves: Move::Rule(2), ..TROTS };
/// A kettle pours; an umbrella comes down on you.
const AGAIN: Step = Step { lasts: 260, moves: Move::Rule(3), warns: true, ..TROTS };
const ON_THE_FIRE: Step = Step { lasts: 810, moves: Move::Rule(4), ..TROTS };
/// On its side, or shut.
const LIES: Step = Step { lasts: 230, moves: Move::Rule(5), ..TROTS };
/// Among the leaves.
const RUSTLES: Step = Step { lasts: 720, moves: Move::Rule(6), ..TROTS };

const SHOWS: u64 = 171;
/// How long it rustles, by stage; when, in the last one, it is in another tree.
const LOOKS_FOR_IT: [u64; 3] = [500, 480, 660];
const ELSEWHERE: u64 = 130;
/// How far from its tree it comes out: not among the leaves.
const OUT: f32 = 58.0;
/// How fast it gets clear of the trees then.
const HOPS_ABOUT: f32 = 1.3;
const TROT: f32 = 0.75;
const ROLL_HALF: f32 = 27.0;
const ROLL: f32 = 1.2;
const STOPS: f32 = 42.0;
const PUFF: Shot = Shot { color: 0, speed: 0.7, radius: 5.0, waits: 0, bounces: 0 };
const DROP: Shot = Shot { color: 0, speed: 0.75, radius: 3.5, waits: 0, bounces: 0 };
/// Half of the gap of its ring, where its paw is, in radians.
const GAP: f32 = 0.5;

/// What one sees of it besides. `runs[0]`: where it is, and goes; `runs[1]`: the other tree that rustles.
fn rustle(play: &Play) -> Option<GardenSight> {
    let (sin, cos) = play.swings.sin_cos();
    let c = play.runs[0].at;
    if play.aside() == Some(2) {
        let two = play.notes[2] == 1;
        let trees = std::iter::once(c).chain(two.then_some(play.runs[1].at)).collect();
        return Some(GardenSight::Rustle { trees, tail: two.then_some(c), leaf: None });
    }
    // On the knob; or on its head.
    let off = match play.aside() {
        Some(0 | 1) => -13.0,
        _ if play.step == 0 => return None,
        _ => 0.0,
    };
    let color = SHOT_LEVELS[[0, 1, 2][play.notes[1].clamp(0, 2) as usize]];
    let at = (c.0 + off * cos, c.1 + off * sin);
    Some(GardenSight::Rustle { trees: Vec::new(), tail: None, leaf: Some((at, color)) })
}

/// `notes[0]`: its tree; `notes[1]`: the leaf it wears, 0 a kettle, 1 an umbrella, 2 on the fire; `notes[2]`:
/// whether two trees rustle.
fn is_what_it_wears(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let k = arena.first_left(&[BELLY, BACK]);
    let step = TEAKETTLE.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let me = arena.player_soon_at(0);
    if play.runs[0].at == (0.0, 0.0) {
        arena.takes_its_mark(play, 0);
        play.swings = arena.front_of(0);
        play.notes = [3, 0, 0, 0];
        arena.take_the_pose(0, COLD);
    }
    let bare = is(4) || is(5);
    play.lays_bare(3, bare, tick);
    if step.is_none() {
        return;
    }
    let trees = arena.lair_trees();
    let c = play.runs[0].at;
    let to_me = (me.1 - c.1).atan2(me.0 - c.0);
    let is_a_kettle = play.notes[1] == 0;
    let shot = COLORS[k.min(2)];

    if is(4) || is(5) {
        if since == 0 {
            play.runs[0].to = arena.clear_of_the_trees(c, OUT, 42.0);
        }
        play.runs[0].at = play.runs[0].on_by(HOPS_ABOUT).0;
        let c = play.runs[0].at;
        if tick.is_multiple_of(3) {
            // On the fire it has other things to think of; else it turns slowly: one goes round faster.
            let most = if is(4) { 0.0 } else { 0.015 };
            play.swings += turn(play.swings, to_me).clamp(-most, most);
            let pose = if is(4) {
                BOILING
            } else if is_a_kettle {
                ON_ITS_SIDE
            } else {
                CLOSED
            };
            arena.take_the_pose(0, pose + k);
            arena.puts_a_body(0, c, play.swings, false);
        }
        if tick + 1 >= play.until && is(4) {
            let n = play.notes[0] as usize;
            arena.paint_a_tree(n, trees[n].first);
            play.notes[1] = 0;
        }
        return;
    }
    if is(0) {
        if since == 0 {
            play.notes[0] = (play.notes[0] + 1) % trees.len() as i32;
            play.notes[2] = 0;
        }
        let n = play.notes[0] as usize;
        play.runs[0].to = trees[n].at;
        let (at, left) = play.runs[0].on_by(TROT);
        play.runs[0].at = at;
        play.swings += turn(play.swings, (trees[n].at.1 - at.1).atan2(trees[n].at.0 - at.0)).clamp(-0.06, 0.06);
        if tick.is_multiple_of(3) {
            arena.take_the_pose(0, AS_ITSELF + k);
            arena.puts_a_body(0, at, play.swings, false);
        }
        if left <= TROT || tick + 1 >= play.until {
            play.runs[0].at = trees[n].at;
            arena.send_away(0);
            play.goes_on_to(ASIDE + 2, tick, LOOKS_FOR_IT[k]);
        }
        return;
    }
    if is(6) {
        if k == 2 && since == ELSEWHERE {
            // Out at the back, and into another one.
            play.runs[1].at = c;
            let other = (play.notes[0] as usize + 1 + (arena.somewhere() % 2) as usize * 2) % trees.len();
            play.notes = [other as i32, play.notes[1], 1, 0];
            play.runs[0].at = trees[other].at;
            return;
        }
        let n = play.notes[0] as usize;
        if tick + SHOWS + 1 == play.until {
            arena.strike_there(arena.out_of_a_tree(c, OUT), 40.0, SHOWS);
        }
        if tick + 1 >= play.until {
            let color = trees[n].color;
            play.notes[1] = SHOT_LEVELS.iter().position(|&l| l == color).unwrap_or(0) as i32;
            play.notes[2] = 0;
            play.swings = to_me;
            play.runs[0].at = arena.within_the_walls(arena.out_of_a_tree(c, OUT), 40.0);
            let at = play.runs[0].at;
            if play.notes[1] == 2 {
                arena.take_the_pose(0, BOILING + k);
                arena.puts_a_body(0, at, play.swings, false);
                play.goes_on_to(ASIDE, tick, ON_THE_FIRE.lasts);
            } else {
                arena.take_the_pose(0, if play.notes[1] == 0 { COLD } else { OPENED[0] } + k);
                arena.puts_a_body(0, at, play.swings, false);
            }
        }
        return;
    }

    if is(1) && is_a_kettle {
        if since == 0 {
            let ahead = arena.player_soon_at(45);
            let to = arena.on_to_the_wall(c, ahead);
            play.runs[0].to = arena.within_the_walls(to, STOPS);
            play.swings = (ahead.1 - c.1).atan2(ahead.0 - c.0);
            arena.call_strike(Zone::Lane { from: c, to, half: ROLL_HALF }, SHOWS);
        }
        let (at, left) = play.runs[0].on_by(if since >= SHOWS { ROLL } else { 0.0 });
        play.runs[0].at = at;
        if tick.is_multiple_of(3) {
            let rolls = ROLLING + (since / 18 % 2) as usize;
            arena.take_the_pose(0, if since >= SHOWS { rolls } else { RATTLING + k });
            arena.puts_a_body(0, at, play.swings, false);
        }
        if since >= SHOWS && left <= ROLL || tick + 1 >= play.until {
            lies(arena, play, to_me, ON_ITS_SIDE + k, tick);
        }
        return;
    }
    if is(1) {
        // The umbrella: its paw is where nothing flies.
        if since == 0 {
            play.swings = to_me + if arena.somewhere().is_multiple_of(2) { 0.9 } else { -0.9 };
            arena.blow_later(Zone::Disc { at: c, radius: 84.0 }, 0.4, (162, 120));
        }
        if since == SHOWS {
            for n in 0..12 {
                let off = (n as f32 + 0.5) * std::f32::consts::TAU / 12.0 - std::f32::consts::PI;
                if off.abs() > GAP {
                    let way = play.swings + off;
                    arena.throw_out(c, way, 38.0, Shot { color: shot, ..DROP });
                }
            }
        }
        if tick.is_multiple_of(9) {
            arena.take_the_pose(0, OPENED[(since / 9 % 2) as usize] + k);
        }
        if since == 0 {
            arena.puts_a_body(0, c, play.swings, false);
        }
        if since == SHOWS + 60 {
            lies(arena, play, to_me, CLOSED + k, tick);
        }
        return;
    }
    if is(3) && is_a_kettle && since == 162 {
        for n in 0..6 {
            let way = play.swings + 0.24 * (n as f32 - 2.5);
            arena.throw_out(c, way, 38.0, Shot { color: shot, ..PUFF });
        }
    }
    if is(3) && !is_a_kettle {
        if since == 0 {
            arena.strike_the_player(36.0, 50, SHOWS);
        }
        if since == 80 {
            arena.strike_the_player(30.0, 30, SHOWS);
        }
    }
    play.swings += turn(play.swings, to_me).clamp(-0.03, 0.03);
    if tick.is_multiple_of(3) {
        let pose = match is_a_kettle {
            true if is(3) => POURING,
            true => COLD,
            false => OPENED[0],
        };
        arena.take_the_pose(0, pose + k);
        arena.puts_a_body(0, c, play.swings, false);
    }
}

/// On its side, or shut, where it is: the next part sticks out.
fn lies(arena: &mut Arena, play: &mut Play, way: f32, pose: usize, tick: u64) {
    play.swings = way;
    arena.take_the_pose(0, pose);
    arena.puts_a_body(0, play.runs[0].at, way, false);
    play.goes_on_to(ASIDE + 1, tick, LIES.lasts);
}
