// SPDX-License-Identifier: GPL-3.0-or-later
//! Charybdis, level 27: a whirlpool. She turns, and the water with her: she swallows, and pulls
//! all in, her throat open; then she gives back what she took. An eddy broken, its crest falls.

use super::{Move, NO_SHELTER, PLAIN, Play, Recipe, Shot, Stage, Step};
use crate::arena::{Arena, Events, Whirl};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece};
use crate::footprint::Side;
use crate::structure::Rect;

const EDDIES: [&str; 3] = ["low eddy", "left eddy", "right eddy"];
const THROAT: &str = "throat";
const OPEN: &[&str] = &[EDDIES[0], EDDIES[1], EDDIES[2], THROAT];
const SHUT: &[&str] = &EDDIES;

/// The crests wind round one another: no rectangle holds one alone.
const CRESTS: [(&str, &str, &[Rect]); 3] = [
    ("low crest", EDDIES[0], &[(77, 24, 103, 109), (62, 70, 103, 109), (72, 24, 103, 49), (67, 23, 79, 35)]),
    (
        "left crest",
        EDDIES[1],
        &[(0, 48, 30, 109), (0, 76, 65, 109), (0, 0, 24, 109), (0, 63, 39, 109), (0, 73, 41, 109)],
    ),
    ("right crest", EDDIES[2], &[(0, 0, 103, 29), (6, 0, 38, 42), (16, 0, 30, 53), (0, 0, 52, 32)]),
];

pub(crate) static CHARYBDIS: Recipe = Recipe {
    name: "CHARYBDIS",
    epithet: "she swallows the sea, then gives it back",
    blueprint: || {
        let mut pieces = vec![
            Piece::new(EDDIES[0], 'g', (40, 80, 70, 109), Role::Core),
            Piece::new(EDDIES[1], 'g', (0, 15, 30, 50), Role::Core),
            Piece::new(EDDIES[2], 'g', ALL, Role::Core),
            Piece::new(THROAT, 'r', ALL, Role::Core),
        ];
        for (name, eddy, boxes) in CRESTS {
            pieces.extend(boxes.iter().map(|&b| Piece::new(name, '#', b, Role::Armor).hanging_on(eddy)));
        }
        pieces.push(Piece::new("reefs", '#', ALL, Role::Armor));
        let shape = include_str!("../../../../../art/monsters/boss-charybdis/shape.txt");
        let strength = |letter| if letter == 'g' { 18.0 } else { 5.0 };
        Blueprint { pivots: vec![(52.0, 53.0)], ..Blueprint::new(shape, pieces, strength) }
    },
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[SWALLOWS, BREATHES, GIVES_BACK, BREATHES] },
        Stage { standing: 2, pace: 1.0, steps: &[SWALLOWS, BREATHES, GIVES_BACK, BREATHES] },
        // Nothing round her throat any more.
        Stage { standing: 0, pace: 1.15, steps: &[SWALLOWS, BREATHES, GIVES_BACK, BREATHES] },
    ],
    drawn: Some(Side::Bottom),
    room: NO_SHELTER,
    rule: Some(whirls),
    ..PLAIN
};

/// She turns all the time, a step of her drawing every so many ticks.
const SWALLOWS: Step = Step { lasts: 720, moves: turns(720, 6), does: &[], open: OPEN, warns: false, yields: false };
const GIVES_BACK: Step = Step { lasts: 600, moves: turns(600, 8), open: SHUT, ..SWALLOWS };
/// The water slows: what comes next shows.
const BREATHES: Step = Step { lasts: 150, moves: turns(150, 10), open: SHUT, warns: true, ..SWALLOWS };
const fn turns(lasts: u64, every: u64) -> Move {
    Move::Spin { every, steps: lasts / every }
}

/// How fast the water goes in and round by her, in cells per tick: less far off, down to nothing
/// at the walls. One gets away from her, but not against the turn.
const IN: f32 = 0.55;
const ROUND: f32 = 0.5;
/// Once her throat is bare.
const HARDER: f32 = 1.3;

/// What she took: planks and boats, on paths that curve.
const WRECK: Shot = Shot { color: 1, speed: 0.6, radius: 5.0, waits: 24, bounces: 0 };
const CURLS: f32 = 0.004;
/// One lot every so many ticks, so many all round.
const LOTS: u64 = 84;
const ROUND_HER: usize = 6;

fn whirls(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let Some(step) = CHARYBDIS.step(*play) else { return };
    let since = tick - play.from;
    let lasts = play.until.saturating_sub(play.from).max(1) as f32;
    let share = (since as f32 / lasts).min(1.0);
    // It comes and goes slowly.
    let swells = (share * 6.0).min((1.0 - share) * 6.0).clamp(0.0, 1.0);
    let harder = if play.stage + 1 == CHARYBDIS.stages.len() { HARDER } else { 1.0 };
    let swallows = step.open.contains(&THROAT);
    let (inward, round) = match step.warns {
        _ if swallows => (IN * harder * swells, ROUND * (0.5 + 0.5 * swells)),
        true => (0.0, ROUND * 0.5),
        // Out, a little: one is thrown off her as she gives back.
        false => (-0.25 * swells, ROUND * 0.5),
    };
    arena.whirl_round_the_boss(Whirl { inward, round, ..Whirl::default() });
    if arena.is_touched(2.0) {
        arena.trample_the_player(events);
    }
    if !swallows && !step.warns && since.is_multiple_of(LOTS) && since > 0 {
        let lot = (since / LOTS) as usize;
        let color = if lot.is_multiple_of(2) { 1 } else { 2 };
        // And one straight at them: no corner is out of the way.
        if lot.is_multiple_of(2) {
            arena.throw_at_the_player(WRECK);
        }
        arena.throw_curling(ROUND_HER, lot as f32 * 0.5, CURLS, Shot { color, ..WRECK });
    }
}
