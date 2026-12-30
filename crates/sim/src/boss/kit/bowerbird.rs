// SPDX-License-Identifier: GPL-3.0-or-later
//! The Bowerbird, level 83: anything, as long as it is blue. Make a tree blue, any of them: he leaves all he
//! was about, goes and dances for it, his back to all the world.

use super::{ASIDE, Besides, Laid, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, strip};
use crate::arena::{Arena, Events, GardenSight, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, turn, with_specks};
use crate::footprint::Side;
use crate::tuning::SHOT_LEVELS;

const TAIL: &str = "tail";
const WING: &str = "wing";
const BREAST: &str = "breast";
const OPEN: &[&str] = &[TAIL, WING, BREAST];

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 31.0,
        'g' => 25.0,
        _ => 15.0,
    }
}

fn drawn(shape: &'static str) -> Blueprint {
    Blueprint {
        in_order: true,
        reads: |rows| with_specks(rows, "bgr"),
        pivots: vec![(25.0, 33.0)],
        ..Blueprint::new(
            shape,
            vec![
                Piece::new(TAIL, 'b', ALL, Role::Limb),
                Piece::new(WING, 'g', ALL, Role::Limb),
                Piece::new(BREAST, 'r', ALL, Role::Core),
                Piece::new("feathers", '#', ALL, Role::Armor),
            ],
            strength,
        )
    }
}

macro_rules! poses {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || drawn(include_str!(concat!("../../../../../art/monsters/boss-bowerbird/", $file, ".txt"))),
            ..PLAIN
        };)*
        const POSES: &[(usize, &Recipe)] = &[$((0, &$name)),*];
    };
}
poses! {
    DANCE_GREEN "shape-dances-green";
    DANCE_RED "shape-dances-red";
    STRUT "shape";
    STRUT_GREEN "shape-green";
    STRUT_RED "shape-red";
    STEP "shape-struts-2";
    STEP_GREEN "shape-struts-2-green";
    STEP_RED "shape-struts-2-red";
    NECK "shape-neck";
    NECK_GREEN "shape-neck-green";
    NECK_RED "shape-neck-red";
    THROW "shape-throws";
    THROW_GREEN "shape-throws-green";
    THROW_RED "shape-throws-red";
    RUN "shape-runs";
    RUN_GREEN "shape-runs-green";
    RUN_RED "shape-runs-red";
    WHIRR "shape-whirrs";
    WHIRR_GREEN "shape-whirrs-green";
    WHIRR_RED "shape-whirrs-red";
    BOW "shape-bows";
    BOW_GREEN "shape-bows-green";
    BOW_RED "shape-bows-red";
}
/// By number, the first of three, one for each stage.
const DANCING: usize = 0;
const STRUTTING: [usize; 2] = [3, 6];
const LOOKING: usize = 9;
const THROWING: usize = 12;
const RUNNING: usize = 15;
const WHIRRING: usize = 18;
const BOWING: usize = 21;

pub(crate) static BOWERBIRD: Recipe = Recipe {
    name: "THE BOWERBIRD",
    epithet: "anything, as long as it is blue",
    blueprint: || drawn(include_str!("../../../../../art/monsters/boss-bowerbird/shape-dances.txt")),
    medal: Some(include_str!("../../../../../art/monsters/boss-bowerbird/shape.txt")),
    poses: POSES,
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[STRUTS, THROWS, STRUTS, RUNS, STRUTS, WHIRRS] },
        Stage { standing: 2, pace: 1.0, steps: &[STRUTS, RUNS, STRUTS, WHIRRS, STRUTS, THROWS] },
        Stage { standing: 0, pace: 1.0, steps: &[STRUTS, WHIRRS, RUNS, STRUTS, THROWS, RUNS] },
    ],
    aside: &[DANCES, BOWS, HOPS, BRINGS],
    keeps_aside: true,
    helpless: 0.85,
    goes_on: true,
    one_by_one: true,
    drawn: Some(Side::Bottom),
    in_turn: OPEN,
    room: RoomOf {
        laid: &[
            strip(Laid::Loose(SHOT_LEVELS[2]), (-18, -14), (-10, -6)),
            strip(Laid::Loose(SHOT_LEVELS[1]), (10, -14), (18, -6)),
            strip(Laid::Loose(SHOT_LEVELS[2]), (10, 6), (18, 14)),
            strip(Laid::Loose(SHOT_LEVELS[1]), (-18, 6), (-10, 14)),
        ],
        ..NO_SHELTER
    },
    rule: Some(wants_it_blue),
    besides: Some(|play, _| {
        let leaves = play.notes[1] as usize;
        Besides::Garden((play.left != (0.0, 0.0)).then_some(GardenSight::Bower {
            at: play.left,
            front: play.prey.0,
            leaves,
        }))
    }),
    ..PLAIN
};

const STRUTS: Step = Step { lasts: 400, moves: Move::Rule(0), does: &[], open: OPEN, warns: false, yields: false };
const THROWS: Step = Step { lasts: 240, moves: Move::Rule(1), warns: true, ..STRUTS };
const RUNS: Step = Step { lasts: 420, moves: Move::Rule(2), warns: true, ..STRUTS };
const WHIRRS: Step = Step { lasts: 260, moves: Move::Rule(3), warns: true, ..STRUTS };
/// Before his blue tree.
const DANCES: Step = Step { lasts: 810, moves: Move::Rule(4), ..STRUTS };
/// To the wall, after a run.
const BOWS: Step = Step { lasts: 450, moves: Move::Rule(5), ..STRUTS };
const HOPS: Step = Step { lasts: 600, moves: Move::Rule(6), ..STRUTS };
/// In the last stage a leaf for you first.
const BRINGS: Step = Step { lasts: SHOWS + 30, moves: Move::Rule(7), warns: true, ..STRUTS };

const SHOWS: u64 = 171;
const RUN_HALF: f32 = 17.0;
const RUN_SPEED: f32 = 1.35;
const HOP: f32 = 1.1;
/// How far from the middle of a tree he dances; how far from a wall he stops.
const DANCES_OFF: f32 = 58.0;
const STOPS: f32 = 34.0;
const SHELL: Shot = Shot { color: 0, speed: 0.85, radius: 4.0, waits: 0, bounces: 0 };
const FEATHER: Shot = Shot { color: 0, speed: 0.62, radius: 3.5, waits: 0, bounces: 0 };
/// How far aside of straight behind him nothing flies, in radians.
const GAP: f32 = 0.42;

/// `runs[0]`: where he is, and goes; `swings`: the way his front is; `notes[0]`: his blue tree; `notes[1]`: the
/// leaves he tore off; `left`, `prey.0`: his bower, and the way it looks.
fn wants_it_blue(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let k = arena.first_left(&[TAIL, WING]);
    let step = BOWERBIRD.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let me = arena.player_soon_at(0);
    if play.runs[0].at == (0.0, 0.0) {
        arena.takes_its_mark(play, 0);
        play.swings = arena.front_of(0);
        arena.take_the_pose(0, STRUTTING[0]);
        // Behind where he is at first, at the end of his room.
        play.prey.0 = play.swings;
        let (wide, high) = arena.size_of_the_lair();
        let (m, (sin, cos)) = (arena.middle_of_the_lair(), play.swings.sin_cos());
        let out = 0.5 * (wide * cos.abs() + high * sin.abs()) - 22.0;
        play.left = (m.0 - out * cos, m.1 - out * sin);
    }
    let bare = is(4) || is(5);
    play.lays_bare(3, bare, tick);
    if step.is_none() {
        return;
    }
    let c = play.runs[0].at;
    let to_me = (me.1 - c.1).atan2(me.0 - c.0);
    let trees = arena.lair_trees();
    let turns_to = |play: &mut Play, wants: f32, most: f32| {
        play.swings += turn(play.swings, wants).clamp(-most, most);
    };
    let is_blue = |n: usize| trees[n].is_taught && trees[n].color == SHOT_LEVELS[0];

    if is(4) {
        let n = play.notes[0] as usize;
        let over = tick + 1 >= play.until;
        // It turned another color, for the red that went through him: he comes to his senses.
        if over || !is_blue(n) {
            if over {
                play.notes[1] += 1;
            }
            arena.paint_a_tree(n, trees[n].first);
            play.stage = arena.stage_of(&BOWERBIRD);
            play.until = play.until.min(tick + 1);
        }
        arena.take_the_pose(0, DANCING + k);
        return;
    }
    if is(5) {
        arena.take_the_pose(0, BOWING + k);
        if tick + 1 >= play.until {
            play.stage = arena.stage_of(&BOWERBIRD);
        }
        return;
    }
    if is(6) {
        let n = play.notes[0] as usize;
        if !is_blue(n) {
            play.until = tick + 1;
            return;
        }
        let (at, left) = play.runs[0].on_by(HOP);
        play.runs[0].at = at;
        let to_it = (trees[n].at.1 - at.1).atan2(trees[n].at.0 - at.0);
        turns_to(
            play,
            if left > 24.0 { (play.runs[0].to.1 - at.1).atan2(play.runs[0].to.0 - at.0) } else { to_it },
            0.08,
        );
        if tick.is_multiple_of(3) {
            arena.take_the_pose(0, STRUTTING[(since / 15 % 2) as usize] + k);
            arena.puts_a_body(0, at, play.swings, false);
        }
        if left <= HOP {
            play.swings = to_it;
            arena.take_the_pose(0, DANCING + k);
            arena.puts_a_body(0, at, to_it, false);
            play.goes_on_to(ASIDE, tick, DANCES.lasts);
        }
        return;
    }
    if is(7) {
        // He hops at you, to have it looked at.
        if since == 0 {
            arena.strike_the_player(40.0, 50, SHOWS);
        }
        turns_to(play, to_me, 0.05);
        if tick.is_multiple_of(3) {
            let at = arena.round_the_ship(0, c, 60.0, 0.0, 1.5);
            play.runs[0].at = at;
            arena.take_the_pose(0, LOOKING + k);
            arena.puts_a_body(0, at, play.swings, false);
        }
        if tick + 1 >= play.until {
            goes_to_it(arena, play, play.notes[0] as usize, tick);
        }
        return;
    }

    // Something is blue out there: nothing else counts.
    if let Some(n) = (0..trees.len()).find(|&n| is_blue(n)) {
        arena.call_off_the_strikes();
        play.notes[0] = n as i32;
        if k == 2 {
            play.begins(ASIDE + 3, tick + 1, BRINGS.lasts);
        } else {
            goes_to_it(arena, play, n, tick);
        }
        return;
    }
    let learns = (0..trees.len()).find(|&n| trees[n].learns > 0.25 && trees[n].color != SHOT_LEVELS[0]);
    if is(2) {
        if since == 0 {
            let ahead = arena.player_soon_at(45);
            let to = arena.on_to_the_wall(c, ahead);
            // Not among leaves: what is bare there would be hard to hit.
            play.runs[0].to = arena.clear_of_the_trees(to, 60.0, STOPS);
            play.swings = (ahead.1 - c.1).atan2(ahead.0 - c.0);
            arena.call_strike(Zone::Lane { from: c, to, half: RUN_HALF }, SHOWS);
        }
        let (at, left) = play.runs[0].on_by(if since >= SHOWS { RUN_SPEED } else { 0.0 });
        play.runs[0].at = at;
        if tick.is_multiple_of(3) {
            arena.take_the_pose(0, RUNNING + k);
            arena.puts_a_body(0, at, play.swings, false);
        }
        if since >= SHOWS && left <= RUN_SPEED || tick + 1 >= play.until {
            // To the wall he came to, his back to the room.
            let (m, (wide, high)) = (arena.middle_of_the_lair(), arena.size_of_the_lair());
            let (x, y) = ((at.0 - m.0) / wide, (at.1 - m.1) / high);
            let out = if x.abs() > y.abs() { (x.signum(), 0.0) } else { (0.0, y.signum()) };
            play.swings = f32::atan2(out.1, out.0);
            arena.take_the_pose(0, BOWING + k);
            arena.puts_a_body(0, at, play.swings, false);
            play.goes_on_to(ASIDE + 1, tick, BOWS.lasts);
        }
        return;
    }
    if is(1) && since == 162 {
        arena.fan_from_a_body(0, (5, 0.28), Shot { color: k, ..SHELL }, 20);
    }
    if is(3) && since == SHOWS {
        for n in 0..14 {
            let off = (n as f32 + 0.5) * std::f32::consts::TAU / 14.0 - std::f32::consts::PI;
            // Behind him none.
            if off.abs() < std::f32::consts::PI - GAP {
                let way = play.swings + off;
                arena.throw_out(c, way, 36.0, Shot { color: k, ..FEATHER });
            }
        }
    }
    let looks = learns.map(|n| (trees[n].at.1 - c.1).atan2(trees[n].at.0 - c.0));
    turns_to(play, looks.unwrap_or(to_me), if is(3) { 0.01 } else { 0.04 });
    if tick.is_multiple_of(3) {
        if is(0) && looks.is_none() {
            play.runs[0].at = arena.round_the_ship(0, c, 84.0, play.way as f32, 3.0 * 0.5);
        }
        let pose = match () {
            _ if looks.is_some() && is(0) => LOOKING,
            _ if is(1) => THROWING,
            _ if is(3) => WHIRRING,
            _ => STRUTTING[(since / 24 % 2) as usize],
        };
        arena.take_the_pose(0, pose + k);
        arena.puts_a_body(0, play.runs[0].at, play.swings, false);
    }
    if is(0) && tick + 1 >= play.until {
        play.way = -play.way;
    }
}

/// To that tree, on its side of the room.
fn goes_to_it(arena: &mut Arena, play: &mut Play, n: usize, tick: u64) {
    play.runs[0].to = arena.out_of_a_tree(arena.lair_trees()[n].at, DANCES_OFF);
    play.goes_on_to(ASIDE + 2, tick, HOPS.lasts);
}
