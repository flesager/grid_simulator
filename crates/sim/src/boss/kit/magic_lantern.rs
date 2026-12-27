// SPDX-License-Identifier: GPL-3.0-or-later
//! The Magic Lantern, level 44: painted glass and a lamp. A slide runs before its three hearts: one
//! is only hit through a pane that lets its color by.

use super::{Do, Ground, Move, NO_SHELTER, PLAIN, Play, Recipe, Shot, Stage, Step, Timed};
use crate::arena::{Arena, Dust, Events, pane_before};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of};

/// From the left to the right, one behind each mouth.
const HEARTS: &[&str] = &["blue heart", "green heart", "red heart"];

pub(crate) static MAGIC_LANTERN: Recipe = Recipe {
    name: "THE MAGIC LANTERN",
    epithet: "it shows the city as it was",
    blueprint: || {
        let pieces = vec![
            Piece::new(HEARTS[0], 'b', ALL, Role::Core),
            Piece::new(HEARTS[1], 'g', ALL, Role::Core),
            Piece::new(HEARTS[2], 'r', ALL, Role::Core),
            Piece::new("lantern", '#', (0, 0, 130, 65), Role::Armor),
            Piece::new("horse", '#', ALL, Role::Armor).of_body(1),
        ];
        let shape = include_str!("../../../../../art/monsters/boss-magic-lantern/shape.txt");
        let strength = |letter| match letter {
            'b' => 26.0,
            'g' => 20.0,
            _ => 24.0,
        };
        let pivots = vec![(65.0, 44.0), (65.0, 84.0)];
        Blueprint { reads: with_its_horse, pivots, away: &["horse"], ..Blueprint::new(shape, pieces, strength) }
    },
    medal: Some(include_str!("../../../../../art/monsters/boss-magic-lantern/shape.txt")),
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[LIGHT, STEAM] },
        Stage { standing: 2, pace: 1.0, steps: &[LIGHT, PICTURE, STEAM, PICTURE] },
        Stage { standing: 0, pace: 1.0, steps: &[JAMS, PICTURE, JAMS, STEAM] },
    ],
    // Its back to the wall.
    back: 600.0,
    room: NO_SHELTER,
    rule: Some(shows),
    ..PLAIN
};

fn with_its_horse(lantern: &[&str]) -> Vec<String> {
    let mut all = Canvas::new((130, 100));
    all.lay(lantern, (0, 0), (0, 0));
    let horse = rows_of(include_str!("../../../../../art/monsters/boss-magic-lantern/shape-horse.txt"));
    all.lay(&horse, (21, 16), (65, 84));
    all.rows()
}

/// Its light gathers where they are, then where they go.
const BURNS: &[Timed] = &[
    Timed { at: 300, every: 0, does: Do::Aim { ahead: 0, apart: 0.0 } },
    Timed { at: 301, every: 0, does: Do::Strike { ground: Ground::Prey { radius: 22.0 }, after: 165 } },
    Timed { at: 470, every: 0, does: Do::Aim { ahead: 140, apart: 0.0 } },
    Timed { at: 471, every: 0, does: Do::Strike { ground: Ground::Prey { radius: 22.0 }, after: 165 } },
];
/// A click, the slide has gone one pane on; then its light, before each pane.
const LIGHT: Step = Step { lasts: 720, moves: Move::Rule(0), does: BURNS, open: HEARTS, warns: false, yields: false };
const PUFF: Shot = Shot { color: 1, speed: 0.75, radius: 4.0, waits: 50, bounces: 0 };
const STEAM: Step = Step {
    moves: Move::Rule(1),
    does: &[
        Timed { at: 150, every: 0, does: Do::Ring { count: 11, shot: PUFF, ahead: 40 } },
        Timed { at: 400, every: 0, does: Do::Ring { count: 11, shot: PUFF, ahead: 0 } },
    ],
    ..LIGHT
};
/// A picture comes out, and runs across: its way shows.
const PICTURE: Step = Step { lasts: 600, moves: Move::Own { half: 19.0 }, does: &[], ..LIGHT };
/// It jams: the same pane longer, and its light twice.
const JAMS: Step = Step { lasts: 900, moves: Move::Rule(2), ..LIGHT };

const LIT: (f32, u64) = (13.0, 171);
const SEEN: u64 = 180;
const RUNS: f32 = 1.1;

/// `notes`: how many panes on its slide has gone; whether its picture comes from the left, 1.
fn shows(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let Some(step) = MAGIC_LANTERN.step(*play) else {
        arena.out_of_its_mouths();
        arena.hold_the_slide(0);
        return;
    };
    let since = tick - play.from;
    if since == 0 {
        play.notes[0] += 1;
        if arena.has_a_body(1) {
            arena.send_away(1);
        }
    }
    play.warns = 1;
    match step.moves {
        Move::Rule(0) if since == 0 => arena.throw_its_light(LIT.0, LIT.1),
        Move::Rule(2) => {
            if since == 0 {
                // On a pane that lets one through to the last heart: it may be there a while.
                let last = (0..3).find(|&k| arena.stands(HEARTS[k])).unwrap_or(0);
                let lets_by = |gone: usize| {
                    matches!((last, pane_before(last, gone)), (_, Dust::Plain) | (0, Dust::Blue) | (2, Dust::Red))
                };
                let wanted = play.stage == 2 && play.notes[3] % 2 == 0;
                play.notes[3] += 1;
                while lets_by(play.notes[0] as usize) != wanted {
                    play.notes[0] += 1;
                }
            }
            if since == 0 || since == 450 {
                arena.throw_its_light(LIT.0, LIT.1);
            }
        }
        Move::Own { .. } => {
            let from_the_left = play.notes[1] == 1;
            if since == 0 {
                play.notes[1] = 1 - play.notes[1];
                let (from, to) = arena.way_of_the_picture(play.notes[1] == 1);
                (play.left, play.runs[1].to) = (from, to);
            }
            play.body = 1;
            let (from, to) = (play.left, play.runs[1].to);
            let long = (to.0 - from.0).hypot(to.1 - from.1).max(1.0);
            let gone = RUNS * since.saturating_sub(SEEN) as f32;
            if since >= SEEN && (since - SEEN).is_multiple_of(2) {
                let share = (gone / long).min(1.0);
                let at = (from.0 + share * (to.0 - from.0), from.1 + share * (to.1 - from.1));
                arena.show_the_picture(at, from_the_left, events);
            }
            if gone >= long {
                if arena.has_a_body(1) {
                    arena.send_away(1);
                }
                play.body = 0;
                play.until = tick + 1;
            }
        }
        _ => {}
    }
    if !matches!(step.moves, Move::Own { .. }) {
        play.body = 0;
    }
    arena.hold_the_slide(play.notes[0] as usize);
}
