// SPDX-License-Identifier: GPL-3.0-or-later
//! The Geyser, level 26: an old starfish under the hot springs, a vent at the tip of each arm.
//! It plays a tune, arm after arm, one longer each time; the last arm of it stays open a while.

use super::{BARE, GLOWS, Move, NO_SHELTER, PLAIN, Play, Recipe, Shot, Stage, Step};
use crate::arena::{Arena, Events};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece};
use crate::footprint::Side;
use crate::rng::Rng;

pub(crate) const ARMS: [&str; 5] = ["red arm", "high arm", "right arm", "left arm", "upper arm"];
/// The color of each, among those of the cannons.
const COLORS: [usize; 5] = [2, 1, 1, 0, 0];

pub(crate) static GEYSER: Recipe = Recipe {
    name: "THE GEYSER",
    epithet: "five vents, one tune",
    blueprint: || {
        let pieces = vec![
            Piece::new(ARMS[0], 'r', ALL, Role::Core),
            Piece::new(ARMS[1], 'g', (0, 0, 80, 40), Role::Core),
            Piece::new(ARMS[2], 'g', ALL, Role::Core),
            Piece::new(ARMS[3], 'b', (0, 40, 40, 80), Role::Core),
            Piece::new(ARMS[4], 'b', ALL, Role::Core),
            Piece::new("red rim", '#', (26, 89, 66, 110), Role::Armor).hanging_on(ARMS[0]),
            Piece::new("high rim", '#', (20, 0, 54, 23), Role::Armor).hanging_on(ARMS[1]),
            Piece::new("right rim", '#', (84, 60, 108, 92), Role::Armor).hanging_on(ARMS[2]),
            Piece::new("left rim", '#', (0, 40, 18, 70), Role::Armor).hanging_on(ARMS[3]),
            Piece::new("upper rim", '#', (77, 8, 108, 36), Role::Armor).hanging_on(ARMS[4]),
            Piece::new("body", '#', ALL, Role::Armor),
        ];
        let shape = include_str!("../../../../../art/monsters/boss-geyser/shape.txt");
        let strength = |letter| if letter == 'g' { 6.0 } else { 5.0 };
        Blueprint { pivots: vec![(56.0, 53.0)], ..Blueprint::new(shape, pieces, strength) }
    },
    stages: &[
        Stage { standing: 4, pace: 1.0, steps: &[PLAYS, SWAYS] },
        Stage { standing: 2, pace: 1.0, steps: &[PLAYS, SWAYS] },
        Stage { standing: 0, pace: 1.0, steps: &[PLAYS, SWAYS] },
    ],
    in_turn: &ARMS,
    drawn: Some(Side::Bottom),
    rule: Some(plays_its_tune),
    room: NO_SHELTER,
    ..PLAIN
};

/// For as long as its tune takes.
const PLAYS: Step = Step { lasts: 6000, moves: Move::Still, does: &[], open: &ARMS, warns: false, yields: false };
/// Then it leans to the other side: its vents point elsewhere.
const SWAYS: Step = Step { lasts: 150, moves: Move::Sway { every: 8, most: 12 }, ..PLAYS };

/// How far past the middle of a vent its water falls, on how wide a ground, in cells.
const FALLS: f32 = 34.0;
const WIDE: f32 = 26.0;
/// How wide the springs are that open under the player.
const SPRING: f32 = 17.0;
/// What splashes from where the water falls.
const DROP: Shot = Shot { color: 0, speed: 0.55, radius: 4.0, waits: 12, bounces: 0 };
const DROPS: usize = 6;

/// `Play::notes`: how many notes its tune has, the next one of them, the tick it is due at, and
/// what the order of its arms is drawn from.
fn plays_its_tune(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    for (k, arm) in ARMS.iter().enumerate() {
        if play.acts_now(k, tick) && arena.stands(arm) {
            arena.splash_beyond(arm, FALLS, DROPS, Shot { color: COLORS[k], ..DROP });
        }
    }
    if play.step != 0 {
        return;
    }
    let [long, next, due, seed] = play.notes;
    if long == 0 {
        // The first time: two notes, in an order of its own.
        play.notes = [2, 0, (tick + 60) as i32, arena.somewhere() as i32 & 0xffff];
        return;
    }
    let left: Vec<usize> = order(seed).into_iter().filter(|&k| arena.stands(ARMS[k])).collect();
    // An arm of the tune broke: the next note comes no later.
    if left.is_empty() || (tick as i32) < due {
        return;
    }
    let long = (long as usize).min(left.len());
    if next as usize >= long {
        // The whole of it was played: one more note next time.
        play.notes = [long as i32 + 1, 0, (tick + SWAYS.lasts + 30) as i32, seed];
        play.until = tick;
        return;
    }
    let (arm, last) = (left[next as usize], next as usize + 1 == long);
    arena.strike_beyond(ARMS[arm], FALLS, WIDE, GLOWS);
    play.acts[arm] = tick + GLOWS;
    play.bare[arm] = if last { tick + GLOWS + BARE } else { 0 };
    // And a spring under whoever stands still.
    arena.strike_the_player(SPRING, 60, GLOWS);
    let apart = if left.len() > 2 { 170 } else { 130 };
    play.notes[1] = next + 1;
    play.notes[2] = (tick + if last { GLOWS + BARE } else { apart }) as i32;
}

/// The arms in the order it plays them in.
fn order(seed: i32) -> [usize; 5] {
    let mut all = [0, 1, 2, 3, 4];
    let mut rng = Rng::new(seed as u64);
    for k in (1..5).rev() {
        all.swap(k, (rng.unit() * (k + 1) as f32) as usize % (k + 1));
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_tunes_play_each_arm_once_and_are_not_all_the_same() {
        let all: Vec<_> = (0..50).map(order).collect();
        for o in &all {
            assert!((0..5).all(|k| o.contains(&k)), "{o:?}");
        }
        assert!(all.iter().any(|o| o[0] != all[0][0]));
    }
}
