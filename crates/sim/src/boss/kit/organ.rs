// SPDX-License-Identifier: GPL-3.0-or-later
//! The Organ, level 25, along a wall of its room: seven pipes, and the width of each says its
//! color. It plays short tunes: a pipe glows, its lane is struck, and its reed is bare for a
//! while. A broken pipe has no note left, only wind, for who shelters under it.

use super::{BARE, GLOWS, Move, NO_SHELTER, PLAIN, Play, Recipe, Shot, Stage, Step};
use crate::arena::{Arena, Events};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece};
use crate::structure::Rect;

pub(crate) const REEDS: [&str; 7] =
    ["first reed", "second reed", "third reed", "fourth reed", "fifth reed", "sixth reed", "last reed"];
/// For each pipe: where its reed is drawn, its letter, how far beside the middle its lane is,
/// and half as wide as that is. The first and the last reach the walls: no corner is quiet.
const PIPES: [(Rect, char, f32, f32); 7] = [
    ((9, 13, 23, 40), 'b', 112.0, 28.0),
    ((32, 13, 52, 40), 'g', 75.0, 20.0),
    ((61, 13, 101, 40), 'r', 36.0, 29.0),
    ((110, 13, 124, 40), 'b', 0.0, 17.0),
    ((133, 13, 173, 40), 'r', -36.0, 29.0),
    ((182, 13, 202, 40), 'g', -75.0, 20.0),
    ((211, 13, 225, 40), 'b', -112.0, 28.0),
];
const MIDDLE: f32 = 117.0;

pub(crate) static ORGAN: Recipe = Recipe {
    name: "THE ORGAN",
    epithet: "the sea plays it",
    blueprint: || {
        let reeds = (0..7).map(|k| Piece::new(REEDS[k], PIPES[k].1, PIPES[k].0, Role::Core));
        let pieces = reeds.chain([Piece::new("case", '#', ALL, Role::Armor)]).collect();
        let shape = include_str!("../../../../../art/monsters/boss-organ/shape.txt");
        let strength = |letter| match letter {
            'b' => 3.2,
            // A mouth hardly wide enough for it: little goes in.
            'g' => 0.7,
            _ => 2.0,
        };
        Blueprint { pivots: vec![(MIDDLE, 29.0)], ..Blueprint::new(shape, pieces, strength) }
    },
    stages: &[
        Stage { standing: 6, pace: 1.0, steps: &[plays(3, 1, 170), RESTS] },
        Stage { standing: 3, pace: 1.0, steps: &[plays(4, 1, 140), RESTS, plays(2, 2, 230), RESTS] },
        Stage { standing: 0, pace: 1.0, steps: &[plays(5, 1, 125), RESTS, plays(3, 2, 200), RESTS] },
    ],
    along_a_wall: true,
    in_turn: &REEDS,
    rule: Some(plays_its_tune),
    room: NO_SHELTER,
    ..PLAIN
};

/// So many notes of so many pipes at once, one every so many ticks.
const fn plays(notes: u64, pipes: u64, apart: u64) -> Step {
    Step {
        lasts: notes * apart,
        moves: Move::Tune { apart, pipes },
        does: &[],
        open: &REEDS,
        warns: false,
        yields: false,
    }
}
/// The time for the last reeds to shut again, nearly.
const RESTS: Step = Step { lasts: 300, moves: Move::Still, does: &[], open: &REEDS, warns: false, yields: false };

/// What flies out of a pipe that blew, in the color of the pipe.
const NOTE: Shot = Shot { color: 0, speed: 0.5, radius: 4.0, waits: 24, bounces: 0 };

const ASIDE: f32 = 0.6;

/// The first note is for whoever stands before a pipe, the next ones are where they may go: on
/// one side, then on the other.
fn plays_its_tune(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    // What just blew also sends two notes of its color, that such a wave breaks.
    for k in 0..7 {
        if !play.acts_now(k, tick) || !arena.stands(REEDS[k]) {
            continue;
        }
        let color = ['b', 'g', 'r'].iter().position(|&l| l == PIPES[k].1).expect("three colors");
        // From its edges, and aside: before its mouth is where one has to go.
        for aside in [-ASIDE, ASIDE] {
            arena.sound_a_note(PIPES[k].2 + aside.signum() * (PIPES[k].3 - 4.0), aside, Shot { color, ..NOTE });
        }
    }
    // The last of them blow as it rests.
    let Some(Move::Tune { apart, pipes }) = ORGAN.step(*play).map(|s| s.moves) else { return };
    let since = tick - play.from;
    if !since.is_multiple_of(apart) {
        return;
    }
    let note = (since / apart) as usize;
    let mut left: Vec<usize> = (0..7).filter(|&k| arena.stands(REEDS[k]) && tick >= play.bare[k]).collect();
    // The nearest to where they will be as it blows, then others in turn.
    let ahead = if note.is_multiple_of(2) { GLOWS } else { 0 };
    let aside = |k: usize| arena.player_beside(PIPES[k].2, ahead).abs();
    left.sort_by(|&a, &b| aside(a).total_cmp(&aside(b)));
    let chosen: Vec<usize> = left.iter().copied().take(1).chain(left.iter().copied().skip(1 + note % 2)).collect();
    for &k in chosen.iter().take(pipes as usize) {
        arena.strike_ahead((PIPES[k].2, if k % 6 == 0 { -29.0 } else { 5.0 }), PIPES[k].3, GLOWS);
        (play.acts[k], play.bare[k]) = (tick + GLOWS, tick + GLOWS + BARE);
    }
    // Wind still goes through a pipe that is broken, for whoever shelters there.
    let there = |&k: &usize| arena.player_beside(PIPES[k].2, 0).abs() < PIPES[k].3;
    if let Some(k) = (0..7).filter(|&k| !arena.stands(REEDS[k])).find(there) {
        arena.strike_ahead((PIPES[k].2, if k % 6 == 0 { -29.0 } else { 5.0 }), PIPES[k].3, GLOWS);
    }
}
