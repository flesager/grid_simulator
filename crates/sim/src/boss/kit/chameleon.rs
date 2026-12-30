// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chameleon, level 81: up in a tree nothing reaches it, and it wears the color of the leaves. Sing
//! another color at that tree: it tries to follow, does not know what to be, and falls out on its back.

use super::{ASIDE, Besides, Laid, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, strip};
use crate::arena::{Arena, Events, Eyes, GardenSight, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, turn, with_specks};
use crate::footprint::Side;
use crate::tuning::SHOT_LEVELS;
use std::f32::consts::FRAC_PI_2;

const CREST: &str = "crest";
const FLANK: &str = "flank";
const THROAT: &str = "throat";
const OPEN: &[&str] = &[CREST, FLANK, THROAT];

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 34.0,
        'g' => 28.0,
        _ => 14.0,
    }
}

fn drawn(shape: &'static str) -> Blueprint {
    Blueprint {
        in_order: true,
        reads: |rows| with_specks(rows, "bgr"),
        pivots: vec![(37.0, 48.0)],
        ..Blueprint::new(
            shape,
            vec![
                Piece::new(CREST, 'b', ALL, Role::Limb),
                Piece::new(FLANK, 'g', ALL, Role::Limb),
                Piece::new(THROAT, 'r', ALL, Role::Core),
                Piece::new("skin", '#', ALL, Role::Armor),
            ],
            strength,
        )
    }
}

macro_rules! poses {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || drawn(include_str!(concat!("../../../../../art/monsters/boss-chameleon/", $file, ".txt"))),
            ..PLAIN
        };)*
    };
}
poses! {
    BACK_GREEN "shape-back-green";
    BACK_RED "shape-back-red";
    WALK "shape";
    WALK_GREEN "shape-green";
    WALK_RED "shape-red";
    ROCK "shape-walks-2";
    ROCK_GREEN "shape-walks-2-green";
    ROCK_RED "shape-walks-2-red";
    BESIDE "shape-beside";
    BESIDE_GREEN "shape-beside-green";
    BESIDE_RED "shape-beside-red";
}
/// By number, the first of three, one for each stage.
const ON_ITS_BACK: usize = 0;
const WALKING: [usize; 2] = [3, 6];
const BESIDE_IT: usize = 9;

pub(crate) static CHAMELEON: Recipe = Recipe {
    name: "THE CHAMELEON",
    epithet: "it has never seen its own color",
    blueprint: || drawn(include_str!("../../../../../art/monsters/boss-chameleon/shape-back.txt")),
    medal: Some(include_str!("../../../../../art/monsters/boss-chameleon/shape.txt")),
    poses: &[
        (0, &BACK_GREEN),
        (0, &BACK_RED),
        (0, &WALK),
        (0, &WALK_GREEN),
        (0, &WALK_RED),
        (0, &ROCK),
        (0, &ROCK_GREEN),
        (0, &ROCK_RED),
        (0, &BESIDE),
        (0, &BESIDE_GREEN),
        (0, &BESIDE_RED),
    ],
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[SITS, TONGUE, SITS, LOOKS, MOVES] },
        Stage { standing: 2, pace: 1.0, steps: &[SITS, TONGUE, SITS, TONGUE, MOVES, SITS, LOOKS, MOVES] },
        Stage { standing: 0, pace: 1.0, steps: &[SITS, TONGUE, SITS, LOOKS, MOVES] },
    ],
    aside: &[FELL, SLIPS, WALKS],
    keeps_aside: true,
    helpless: 1.2,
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
    rule: Some(wears_its_tree),
    besides: Some(|play, tick| Besides::Garden(up_there(play, tick))),
    ..PLAIN
};

const SITS: Step = Step { lasts: 420, moves: Move::Rule(0), does: &[], open: OPEN, warns: false, yields: false };
const TONGUE: Step = Step { lasts: SHOWS + 50, moves: Move::Rule(1), warns: true, ..SITS };
const LOOKS: Step = Step { lasts: 330, moves: Move::Rule(2), warns: true, ..SITS };
/// To the next tree, once its tail made room.
const MOVES: Step = Step { lasts: SHOWS + 4, moves: Move::Rule(3), warns: true, ..SITS };
/// On its back.
const FELL: Step = Step { lasts: 810, moves: Move::Rule(4), ..SITS };
/// Down beside its tree, after its tongue.
const SLIPS: Step = Step { lasts: 370, moves: Move::Rule(5), ..SITS };
const WALKS: Step = Step { lasts: 900, moves: Move::Rule(6), ..SITS };

const SHOWS: u64 = 171;
const TONGUE_HALF: f32 = 13.0;
/// Its mouth, from its point, up in a tree.
const MOUTH: f32 = 19.0;
const PACE: f32 = 0.55;
const TAIL: f32 = 44.0;
/// How far from the middle of its tree it slips down.
const DOWN: f32 = 58.0;
/// How far from it it falls.
const FALLS_OFF: f32 = 58.0;
/// In the last stage, how far a tree may turn before it runs.
const NOTICES: f32 = 0.35;
const EYEFUL: Shot = Shot { color: 0, speed: 0.8, radius: 4.0, waits: 0, bounces: 0 };

/// What one sees while it is up there. `runs[0]`: where it is, and goes; `aimed`: the end of its tongue.
fn up_there(play: &Play, tick: u64) -> Option<GardenSight> {
    let step = CHAMELEON.step(*play).filter(|_| play.notes[1] == 1)?;
    let since = tick.saturating_sub(play.from);
    let eyes = match step.moves {
        Move::Rule(1) => Eyes::AtYou,
        Move::Rule(3) => Eyes::AtTheNextTree,
        Move::Rule(0) if play.stage == 2 && since > 60 => Eyes::AtTheNextTree,
        _ => Eyes::TwoWays,
    };
    let (sin, cos) = play.swings.sin_cos();
    let mouth = (play.runs[0].at.0 + MOUTH * cos, play.runs[0].at.1 + MOUTH * sin);
    // Out in a moment, back in a moment.
    let out = since.saturating_sub(SHOWS - 6) as f32;
    let tongue = (step.moves == Move::Rule(1) && out > 0.0).then_some((mouth, play.aimed, (out / 6.0).min(1.0)));
    Some(GardenSight::InATree {
        at: play.runs[0].at,
        front: play.swings,
        eyes,
        gone: play.stage,
        coat: SHOT_LEVELS[play.stage],
        tongue,
    })
}

/// `notes[0]`: the number of its tree, or of the one it walks to; `notes[1]`: whether it is up in it;
/// `notes[2]`: for how long somebody has been in it with it.
fn wears_its_tree(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let k = arena.first_left(&[CREST, FLANK]);
    let step = CHAMELEON.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let bare = is(4) || is(5);
    play.lays_bare(3, bare, tick);
    let trees = arena.lair_trees();
    if step.is_none() || trees.is_empty() {
        return;
    }
    let me = arena.player_soon_at(0);
    let nearest_to = |at: (f32, f32), but: Option<usize>| {
        let far = |n: &usize| (trees[*n].at.0 - at.0).hypot(trees[*n].at.1 - at.1);
        (0..trees.len()).filter(|n| Some(*n) != but).min_by(|a, b| far(a).total_cmp(&far(b))).expect("four trees")
    };
    if play.runs[0].at == (0.0, 0.0) {
        // As it wakes: up the nearest one.
        arena.takes_its_mark(play, 0);
        play.swings = arena.front_of(0);
        play.notes = [nearest_to(play.runs[0].at, None) as i32, 0, 0, 0];
        arena.take_the_pose(0, WALKING[0] + k);
        play.begins(ASIDE + 2, tick, WALKS.lasts);
        return;
    }
    let c = play.runs[0].at;
    let to_me = (me.1 - c.1).atan2(me.0 - c.0);
    let n = play.notes[0] as usize;
    // They all wear what one has to break, but those one taught.
    if !is(4) {
        for (m, _) in trees.iter().enumerate().filter(|(_, t)| !t.is_taught && t.color != SHOT_LEVELS[k]) {
            arena.paint_a_tree(m, SHOT_LEVELS[k]);
        }
    }

    if is(4) || is(5) {
        if tick.is_multiple_of(3) {
            // On its back it turns no more; beside its tree, slowly: one goes round faster.
            let most = if is(4) { 0.0 } else { 0.015 };
            play.swings += turn(play.swings, to_me).clamp(-most, most);
            arena.take_the_pose(0, if is(4) { ON_ITS_BACK + k } else { BESIDE_IT + k });
            arena.puts_a_body(0, c, play.swings, false);
        }
        if tick + 1 >= play.until {
            if is(4) {
                (0..trees.len()).for_each(|m| arena.paint_a_tree(m, SHOT_LEVELS[k.min(2)]));
            }
            play.stage = arena.stage_of(&CHAMELEON);
            play.goes_on_to(ASIDE + 2, tick, WALKS.lasts);
        }
        return;
    }
    if is(6) {
        play.runs[0].to = trees[n].at;
        let (at, left) = play.runs[0].on_by(PACE);
        play.runs[0].at = at;
        if tick.is_multiple_of(3) {
            let way = (trees[n].at.1 - at.1).atan2(trees[n].at.0 - at.0);
            if left > 6.0 {
                play.swings += turn(play.swings, way).clamp(-0.14, 0.14);
            }
            // Rocking: a step, half of it back, a step.
            let rocks = (since / 27 % 2) as usize;
            arena.take_the_pose(0, WALKING[rocks] + k);
            arena.puts_a_body(0, at, play.swings, false);
        }
        if left <= PACE {
            climbs(arena, play, k, tick);
        }
        return;
    }

    // Up there. Its tree turned: it falls out of it.
    if trees[n].is_taught {
        falls(arena, play, k, tick);
        return;
    }
    if tick.is_multiple_of(3) {
        play.swings += turn(play.swings, to_me).clamp(-0.1, 0.1);
    }
    // Whoever stays in its tree has it on their head.
    play.notes[2] = if arena.is_ship_in_a_tree(n) { play.notes[2] + 1 } else { 0 };
    if play.notes[2] == 90 {
        arena.strike_there(c, TAIL, SHOWS);
        play.notes[2] = -(SHOWS as i32);
    }
    if k == 2 && (is(0) || is(2)) && trees[n].learns > NOTICES {
        // It runs before the leaves are all of another color: to the next one.
        play.begins(MOVES_IN_THE_LAST, tick, MOVES.lasts);
        arena.strike_there(c, TAIL, SHOWS);
        return;
    }
    if is(1) && since == 0 {
        let to = arena.on_to_the_wall(c, arena.player_soon_at(40));
        play.aimed = to;
        arena.call_strike(Zone::Lane { from: c, to, half: TONGUE_HALF }, SHOWS);
    }
    if is(1) && tick + 1 >= play.until {
        // It leaned too far.
        let at = arena.out_of_a_tree(c, DOWN);
        play.runs[0].at = at;
        play.notes[1] = 0;
        play.swings = (me.1 - at.1).atan2(me.0 - at.0);
        arena.take_the_pose(0, BESIDE_IT + k);
        arena.puts_a_body(0, at, play.swings, false);
        play.goes_on_to(ASIDE + 1, tick, SLIPS.lasts);
        return;
    }
    if is(2) && (since == 162 || since == 216) {
        // One eye on where one is, the other where one goes.
        let at = if since == 162 { me } else { arena.player_soon_at(60) };
        let way = (at.1 - c.1).atan2(at.0 - c.0);
        for by in [-0.26, 0.0, 0.26] {
            arena.throw_out(c, way + by, 20.0, Shot { color: k, ..EYEFUL });
        }
    }
    if is(3) {
        if since == 0 {
            arena.strike_there(c, TAIL, SHOWS);
        }
        if tick + 1 >= play.until {
            // To the nearest other one, or on round the room if it just came from there.
            let next = if k == 2 { nearest_to(c, Some(n)) } else { (n + 1) % trees.len() };
            play.notes = [next as i32, 0, 0, 0];
            arena.take_the_pose(0, WALKING[0] + k);
            arena.puts_a_body(0, c, play.swings, false);
            play.goes_on_to(ASIDE + 2, tick, WALKS.lasts);
        }
    }
}

/// The step of its last stage where it leaves its tree.
const MOVES_IN_THE_LAST: usize = 4;

/// Up in the tree it is at; or out of it at once, if that one turned meanwhile.
fn climbs(arena: &mut Arena, play: &mut Play, k: usize, tick: u64) {
    let tree = arena.lair_trees()[play.notes[0] as usize];
    play.runs[0].at = tree.at;
    if tree.is_taught {
        falls(arena, play, k, tick);
        return;
    }
    arena.send_away(0);
    play.notes[1] = 1;
    // What comes next in its round.
    play.until = tick;
}

fn falls(arena: &mut Arena, play: &mut Play, k: usize, tick: u64) {
    arena.call_off_the_strikes();
    let me = arena.player_soon_at(0);
    let at = arena.within_the_walls(arena.out_of_a_tree(play.runs[0].at, FALLS_OFF), 50.0);
    play.runs[0].at = at;
    play.notes[1] = 0;
    // A flank to the ship, or its crest first of all.
    let to_me = (me.1 - at.1).atan2(me.0 - at.0);
    play.swings = if k == 0 { to_me } else { to_me + FRAC_PI_2 };
    arena.take_the_pose(0, ON_ITS_BACK + k);
    arena.puts_a_body(0, at, play.swings, false);
    play.begins(ASIDE, tick, FELL.lasts);
}
