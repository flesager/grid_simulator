// SPDX-License-Identifier: GPL-3.0-or-later
//! The Pied Piper, level 88: the rats go where the tune goes. Teach a tree another color, and have it between
//! him and you as he pipes: what they hear then is another tune, and they turn on him.

use super::{ASIDE, Besides, Laid, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, strip};
use crate::arena::{Arena, Events, GardenSight, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, turn, with_specks};
use crate::footprint::Side;
use crate::tuning::SHOT_LEVELS;
use std::f32::consts::TAU;

const FEATHER: &str = "feather";
const COAT: &str = "coat";
const PURSE: &str = "purse";
const OPEN: &[&str] = &[FEATHER, COAT, PURSE];
/// His tune, by stage: the color of its first ring, then of the next ones. All his trees wear the first.
const TUNES: [[usize; 2]; 3] = [[0, 0], [2, 2], [0, 2]];

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 32.0,
        'g' => 32.0,
        _ => 11.0,
    }
}

fn drawn(shape: &'static str) -> Blueprint {
    Blueprint {
        in_order: true,
        reads: |rows| with_specks(rows, "bgr"),
        pivots: vec![(30.0, 38.0)],
        ..Blueprint::new(
            shape,
            vec![
                Piece::new(FEATHER, 'b', ALL, Role::Limb),
                Piece::new(COAT, 'g', ALL, Role::Limb),
                Piece::new(PURSE, 'r', ALL, Role::Core),
                Piece::new("cloth", '#', ALL, Role::Armor),
            ],
            strength,
        )
    }
}

macro_rules! poses {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || drawn(include_str!(concat!("../../../../../art/monsters/boss-pied-piper/", $file, ".txt"))),
            ..PLAIN
        };)*
        const POSES: &[(usize, &Recipe)] = &[$((0, &$name)),*];
    };
}
poses! {
    DOWN_GREEN "shape-down-green";
    DOWN_RED "shape-down-red";
    WALK "shape";
    WALK_GREEN "shape-green";
    WALK_RED "shape-red";
    STEP "shape-walks-2";
    STEP_GREEN "shape-walks-2-green";
    STEP_RED "shape-walks-2-red";
    PIPES_ON "shape-pipes";
    PIPES_GREEN "shape-pipes-green";
    PIPES_BLUE_TUNE "shape-pipes-red-blue-tune";
    PIPES_RED_TUNE "shape-pipes-red-red-tune";
    TURN "shape-turns";
    TURN_GREEN "shape-turns-green";
    TURN_RED "shape-turns-red";
    JIG "shape-jigs";
    JIG_GREEN "shape-jigs-green";
    JIG_RED "shape-jigs-red";
    HOP "shape-jigs-2";
    HOP_GREEN "shape-jigs-2-green";
    HOP_RED "shape-jigs-2-red";
    BOW "shape-bows";
    BOW_GREEN "shape-bows-green";
    BOW_RED "shape-bows-red";
}
/// By number, the first of three, one for each stage; his pipe has a fourth, for his second tune.
const UNDER_THEM: usize = 0;
const WALKING: [usize; 2] = [3, 6];
const PIPING: usize = 9;
const TURNING: usize = 13;
const JIGGING: [usize; 2] = [16, 19];
const BOWING: usize = 22;

pub(crate) static PIED_PIPER: Recipe = Recipe {
    name: "THE PIED PIPER",
    epithet: "they go where the tune goes",
    blueprint: || drawn(include_str!("../../../../../art/monsters/boss-pied-piper/shape-down.txt")),
    medal: Some(include_str!("../../../../../art/monsters/boss-pied-piper/shape-pipes.txt")),
    poses: POSES,
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[WALKS, PIPES, WALKS, ROUND, WALKS, PIPES, WALKS, JIGS] },
        Stage { standing: 2, pace: 1.0, steps: &[WALKS, PIPES, WALKS, JIGS, WALKS, PIPES, WALKS, ROUND] },
        Stage { standing: 0, pace: 1.0, steps: &[WALKS, PIPES, WALKS, ROUND, WALKS, PIPES, WALKS, JIGS] },
    ],
    aside: &[DOWN, BOWS],
    keeps_aside: true,
    helpless: 3.0,
    goes_on: true,
    one_by_one: true,
    drawn: Some(Side::Bottom),
    in_turn: OPEN,
    room: RoomOf {
        laid: &[
            strip(Laid::Loose(SHOT_LEVELS[0]), (-18, -14), (-10, -6)),
            strip(Laid::Loose(SHOT_LEVELS[0]), (10, -14), (18, -6)),
            strip(Laid::Loose(SHOT_LEVELS[0]), (10, 6), (18, 14)),
            strip(Laid::Loose(SHOT_LEVELS[0]), (-18, 6), (-10, 14)),
        ],
        ..NO_SHELTER
    },
    rule: Some(pipes_them_on),
    besides: Some(|play, tick| Besides::Garden(rats(play, tick))),
    ..PLAIN
};

const WALKS: Step = Step { lasts: 390, moves: Move::Rule(0), does: &[], open: OPEN, warns: false, yields: false };
/// Three rings; the rats to whoever hears them.
const PIPES: Step = Step { lasts: SECOND + SHOWS + 70, moves: Move::Rule(1), warns: true, ..WALKS };
const ROUND: Step = Step { lasts: 260, moves: Move::Rule(2), warns: true, ..WALKS };
const JIGS: Step = Step { lasts: 240, moves: Move::Rule(3), warns: true, ..WALKS };
/// Under all of them.
const DOWN: Step = Step { lasts: 810, moves: Move::Rule(4), ..WALKS };
const BOWS: Step = Step { lasts: 190, moves: Move::Rule(5), ..WALKS };

const SHOWS: u64 = 171;
/// The ticks of his rings, that count: the second is heard, and the rats run.
const FIRST: u64 = 70;
const SECOND: u64 = 160;
const RINGS: (f32, f32) = (5.0, 3.0);
const FILE: f32 = 17.0;
/// The rats go round between these two circles.
const CIRCLE: (f32, f32) = (36.0, 84.0);
/// How near the middle of a tree one has to be for its color to be what one hears.
const BEHIND: f32 = 46.0;
/// How near one may stay, and for how long, before he hits with his pipe.
const NEAR: (f32, i32) = (52.0, 540);
const HITS: f32 = 44.0;
/// How far from any tree he ends up, bare; how fast he staggers there.
const CLEAR: f32 = 62.0;
const STAGGERS: f32 = 1.3;
const NOTE: Shot = Shot { color: 0, speed: 0.75, radius: 4.5, waits: 0, bounces: 0 };

/// Where the eight of them are. `left`, `aimed`: the lane they run along; `prey`: what they run round.
fn rats(play: &Play, tick: u64) -> Option<GardenSight> {
    let c = play.runs[0].at;
    if c == (0.0, 0.0) {
        return None;
    }
    let since = tick.saturating_sub(play.from) as f32;
    let step = PIED_PIPER.step(*play).map(|s| s.moves);
    let color = SHOT_LEVELS[TUNES[play.stage][1]];
    // At his heels, in a file.
    let behind = |n: usize| {
        let far = 44.0 + 13.0 * n as f32;
        let sways = 5.0 * (n as f32 * 1.3 + tick as f32 * 0.05).sin();
        let (sin, cos) = play.swings.sin_cos();
        ((c.0 - far * cos - sways * sin, c.1 - far * sin + sways * cos), play.swings)
    };
    let lands = (SECOND + SHOWS) as f32;
    let all = 0..8usize;
    let (rats, sit): (Vec<_>, bool) = match step {
        Some(Move::Rule(1)) if since >= lands - 20.0 => {
            let (dx, dy) = (play.aimed.0 - play.left.0, play.aimed.1 - play.left.1);
            let (long, way) = (dx.hypot(dy).max(1.0), dy.atan2(dx));
            let on = |n: usize| (6.0 * (since - lands + 20.0) - 16.0 * n as f32).clamp(0.0, long) / long;
            (all.map(|n| ((play.left.0 + on(n) * dx, play.left.1 + on(n) * dy), way)).collect(), false)
        }
        Some(Move::Rule(1)) => (all.map(behind).collect(), since > SECOND as f32),
        Some(Move::Rule(2)) => {
            let on = |n: usize| {
                let angle = since * 0.045 - 0.62 * n as f32;
                ((play.prey.0 + 60.0 * angle.cos(), play.prey.1 + 60.0 * angle.sin()), angle + TAU / 4.0)
            };
            (all.map(on).collect(), false)
        }
        // Six are drawn on him, two sit beside.
        Some(Move::Rule(4)) => {
            let (sin, cos) = play.swings.sin_cos();
            let beside = |y: f32| ((c.0 + 30.0 * cos - y * sin, c.1 + 30.0 * sin + y * cos), play.swings);
            (vec![beside(-46.0), beside(46.0)], true)
        }
        _ => (all.map(behind).collect(), false),
    };
    Some(GardenSight::Rats { rats, sit, color })
}

/// `runs[0]`: where he is; `swings`: the way his front is; `notes[0]`: how many of his rings were heard in
/// another color; `notes[1]`: for how long somebody has been near him.
fn pipes_them_on(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let k = arena.first_left(&[FEATHER, COAT]);
    let step = PIED_PIPER.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let me = arena.player_soon_at(0);
    if play.runs[0].at == (0.0, 0.0) {
        arena.takes_its_mark(play, 0);
        play.swings = arena.front_of(0);
        arena.take_the_pose(0, WALKING[0]);
    }
    let bare = is(4) || is(5);
    play.lays_bare(3, bare, tick);
    if step.is_none() {
        return;
    }
    let c = play.runs[0].at;
    let to_me = (me.1 - c.1).atan2(me.0 - c.0);
    let trees = arena.lair_trees();
    let tune = TUNES[k.min(2)];
    if is(4) || is(5) {
        if since == 0 {
            play.runs[0].to = arena.clear_of_the_trees(c, CLEAR, 38.0);
        }
        play.runs[0].at = play.runs[0].on_by(STAGGERS).0;
        let c = play.runs[0].at;
        if tick.is_multiple_of(3) {
            // Under them he does not turn; as he bows, slowly.
            let most = if is(4) { 0.0 } else { 0.015 };
            play.swings += turn(play.swings, to_me).clamp(-most, most);
            arena.take_the_pose(0, if is(4) { UNDER_THEM } else { BOWING } + k);
            arena.puts_a_body(0, c, play.swings, false);
        }
        if tick + 1 >= play.until {
            play.stage = arena.stage_of(&PIED_PIPER);
            if is(4) {
                // They gnawed at them: all wear his color again.
                (0..trees.len()).for_each(|n| arena.paint_a_tree(n, SHOT_LEVELS[tune[0]]));
            }
        }
        return;
    }
    for (n, _) in trees.iter().enumerate().filter(|(_, t)| !t.is_taught && t.color != SHOT_LEVELS[tune[0]]) {
        arena.paint_a_tree(n, SHOT_LEVELS[tune[0]]);
    }

    if is(1) {
        if since == 0 {
            play.notes[0] = 0;
        }
        for (at, color) in [(FIRST, tune[0]), (SECOND, tune[1]), (SECOND + 60, tune[1])] {
            if since == at {
                arena.sing_a_ring((0, play.swings), SHOT_LEVELS[color], SHOT_LEVELS[color], RINGS);
            }
            if since == at && at <= SECOND {
                // What gets to the ship: another tune?
                let heard = arena.coat_on_the_way(c, me);
                // From right behind the tree, or he would be turned on by whoever fires at him through one.
                let is_near = trees.iter().any(|t| (t.at.0 - me.0).hypot(t.at.1 - me.1) < BEHIND);
                play.notes[0] += i32::from(is_near && heard.is_some_and(|h| h != SHOT_LEVELS[color]));
            }
        }
        if since == SECOND {
            play.left = c;
            play.aimed = arena.on_to_the_wall(c, me);
            if play.notes[0] < 2 {
                arena.call_strike(Zone::Lane { from: c, to: play.aimed, half: FILE }, SHOWS);
            }
        }
        // They stop, sit up, and turn round.
        if since == SECOND + 90 && play.notes[0] == 2 {
            play.swings = to_me;
            arena.take_the_pose(0, UNDER_THEM + k);
            arena.puts_a_body(0, c, to_me, false);
            play.begins(ASIDE, tick + 1, DOWN.lasts);
            return;
        }
        if tick + 1 >= play.until {
            play.swings = to_me;
            arena.take_the_pose(0, BOWING + k);
            arena.puts_a_body(0, c, to_me, false);
            play.goes_on_to(ASIDE + 1, tick, BOWS.lasts);
            return;
        }
    }
    if is(2) && since == 0 {
        play.prey = me;
        arena.call_strike(Zone::Ring { at: me, inner: CIRCLE.0, outer: CIRCLE.1 }, SHOWS);
    }
    if is(3) && since == 162 {
        for n in 0..8 {
            let way = to_me + (n as f32 + 0.5) * TAU / 8.0;
            arena.throw_out(c, way, 36.0, Shot { color: k.min(2), ..NOTE });
        }
    }
    // Nobody stays at his elbow.
    let near = (me.0 - c.0).hypot(me.1 - c.1) < NEAR.0 && !is(1);
    play.notes[1] = if near { play.notes[1] + 1 } else { (play.notes[1] - 1).max(0) };
    if play.notes[1] == NEAR.1 {
        play.notes[1] = 0;
        arena.strike_there(c, HITS, SHOWS);
    }
    let most = if is(1) { 0.02 } else { 0.05 };
    play.swings += turn(play.swings, to_me).clamp(-most, most) / 3.0;
    if tick.is_multiple_of(3) {
        if is(0) {
            play.runs[0].at = arena.round_the_ship(0, c, 104.0, play.way as f32, 3.0 * 0.5);
        }
        let beat = (since / 24 % 2) as usize;
        let pose = match () {
            _ if is(1) && k == 2 && since >= SECOND - 30 => PIPING + 3,
            _ if is(1) => PIPING + k,
            _ if is(2) => TURNING + k,
            _ if is(3) => JIGGING[beat] + k,
            _ => WALKING[beat] + k,
        };
        arena.take_the_pose(0, pose);
        arena.puts_a_body(0, play.runs[0].at, play.swings, false);
    }
    if is(0) && tick + 1 >= play.until {
        play.way = -play.way;
    }
}
