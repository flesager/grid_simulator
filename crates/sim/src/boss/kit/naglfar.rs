// SPDX-License-Identifier: GPL-3.0-or-later
//! Naglfar, level 33: the ship made of the nails of the dead, that comes loose at the end of the
//! world. Her guns are on her sides, she cannot turn on the spot, nor go through a pack: ice before
//! her bow holds her, and her shields fall.

use super::{ASIDE, Do, Ground, Move, NO_SHELTER, PLAIN, POOL, Play, Pool, Recipe, RoomOf, Shot, Stage, Step, Timed};
use crate::arena::{Arena, Events};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece};
use crate::structure::Rect;

const PLANKS: [&str; 4] = ["left back planks", "left front planks", "right back planks", "right front planks"];
const OAR: &str = "oar";
const HOLD: &str = "hold";
const SHUT: &[&str] = &[OAR];
const OPEN: &[&str] = &[PLANKS[0], PLANKS[1], PLANKS[2], PLANKS[3], OAR, HOLD];

/// The same parts, on either of her drawings.
fn blueprint(shape: &'static str, middle: usize, planks: [Rect; 4]) -> Blueprint {
    let mut pieces: Vec<Piece> = (0..4).map(|k| Piece::new(PLANKS[k], 'g', planks[k], Role::Limb)).collect();
    pieces.push(Piece::new(OAR, 'b', ALL, Role::Limb));
    pieces.push(Piece::new(HOLD, 'r', ALL, Role::Core));
    pieces.push(Piece::new("hull", '#', ALL, Role::Armor));
    let strength = |letter| match letter {
        'g' => 11.0,
        'b' => 10.0,
        _ => 14.0,
    };
    let pivots = vec![(middle as f32, 78.0)];
    Blueprint { in_order: true, pivots, ..Blueprint::new(shape, pieces, strength) }
}

pub(crate) static NAGLFAR: Recipe = Recipe {
    name: "NAGLFAR",
    epithet: "the ship of nails",
    blueprint: || {
        let planks = [(0, 0, 22, 82), (0, 82, 22, 145), (22, 0, 54, 82), ALL];
        blueprint(include_str!("../../../../../art/monsters/boss-naglfar/shape-caught.txt"), 22, planks)
    },
    second: Some(&HOLLOW),
    stages: &[
        Stage { standing: 6, pace: 1.0, steps: &[SAILS, LIFTS, SAILS, LIFTS] },
        // Under, and up again beside them, guns first.
        Stage { standing: 0, pace: 1.1, steps: &[SAILS, LIFTS, DIVES, RISES, LIFTS] },
    ],
    aside: &[CAUGHT, ROCKS],
    room: RoomOf { waters: &[Pool { half: (27.0, 19.0), is_round: false, ..POOL }], ..NO_SHELTER },
    rule: Some(sails),
    ..PLAIN
};

/// All her planks gone, her hold is bare: a crumb of each is in a corner of the drawing.
static HOLLOW: Recipe = Recipe {
    name: "",
    epithet: "",
    blueprint: || {
        let planks = [(0, 0, 3, 3), (0, 142, 3, 145), (4, 0, 7, 3), (4, 142, 7, 145)];
        let shape = include_str!("../../../../../art/monsters/boss-naglfar/shape-hold.txt");
        Blueprint { reads: with_the_planks, ..blueprint(shape, 20, planks) }
    },
    ..PLAIN
};

fn with_the_planks(hollow: &[&str]) -> Vec<String> {
    let mut all = Canvas::new((hollow[0].len(), hollow.len()));
    all.lay(hollow, (0, 0), (0, 0));
    for at in [(0, 0), (4, 0), (0, 142), (4, 142)] {
        all.fill(at, (3, 3), b'g');
    }
    all.rows()
}

/// Round and round, as a ship turns.
const SAILS: Step = Step { lasts: 460, moves: Move::Still, does: &[], open: SHUT, warns: false, yields: true };
/// The shields lift one after the other, on the side they are on; ahead of her, it is her bow that
/// rises: she will ram.
const LIFTS: Step = Step { lasts: 300, warns: true, ..SAILS };
const FIRES: u64 = 165;
const NAIL: Shot = Shot { color: 1, speed: 1.0, radius: 4.0, waits: 24, bounces: 0 };

/// She sinks, and comes up beside them.
const DIVES: Step =
    Step { lasts: 200, does: &[Timed { at: 60, every: 0, does: Do::TakeOff }], open: &[], yields: false, ..SAILS };
const UP: u64 = 260;
const RISES: Step = Step {
    lasts: UP + 60,
    moves: Move::Leap { by: UP - 100 },
    does: &[
        Timed::first(Do::Aim { ahead: 60, apart: 0.0 }),
        Timed { at: UP - 170, every: 0, does: Do::Strike { ground: Ground::Prey { radius: 30.0 }, after: 170 } },
        Timed { at: UP, every: 0, does: Do::Land },
    ],
    open: &[],
    warns: true,
    yields: false,
};

/// Held by the pack: her shields are down.
const CAUGHT: Step = Step { lasts: 760, open: OPEN, yields: false, ..SAILS };
/// She rocks, and breaks all the ice round her.
const ROCKS: Step = Step { lasts: 190, warns: true, yields: false, ..SAILS };

const SAILING: f32 = 0.55;
const RAMS: f32 = 1.3;
/// How far ahead of the point she turns round her bow is, how much ice there holds her, how far
/// round her it breaks then.
const BOW: f32 = 74.0;
const PACK: usize = 8;
const BREAKS: f32 = 44.0;

/// How long her bow breaks all it meets once she got away (6 s).
const WARY: i32 = 1080;

/// `notes`: whether her hold is bare; what she is about to do: 1 fires, 2 rams; until when no pack
/// holds her.
fn sails(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    play.body = 0;
    if play.notes[0] == 0 && PLANKS.iter().all(|p| !arena.stands(p)) {
        play.notes[0] = 1;
        arena.change_shape();
    }
    if play.step == usize::MAX {
        return;
    }
    let ((x, y), since) = (arena.point_of(0), tick - play.from);
    match play.aside() {
        Some(0) => {
            if tick + 1 >= play.until {
                play.begins(ASIDE + 1, tick, ROCKS.lasts);
            }
            return;
        }
        Some(_) => {
            if tick + 1 >= play.until {
                arena.break_the_ice_round(0, BREAKS);
                play.notes[2] = tick as i32 + WARY;
            }
            return;
        }
        None => {}
    }
    let Some(step) = NAGLFAR.step(*play) else { return };
    if !step.yields {
        return;
    }
    if since == 0 {
        arena.takes_its_mark(play, 0);
        play.notes[1] = 0;
    }
    let me = arena.player_soon_at(0);
    let off = arena.off_the_bow(0, me);
    let mut speed = SAILING;
    if step.warns {
        if since == 0 {
            let near = (me.0 - x).hypot(me.1 - y) < 190.0;
            play.notes[1] = if off < 0.6 && near { 2 } else { 1 };
        }
        if play.notes[1] == 2 {
            speed = if since < FIRES { 0.1 } else { RAMS };
        } else {
            speed *= 0.6;
            // Where they are, then where they are going.
            if (since == FIRES || since == FIRES + 70) && (0.5..2.7).contains(&off) {
                arena.fan_from_a_body(0, (5, 0.2), NAIL, if since == FIRES { 0 } else { 110 });
            }
        }
    }
    arena.sail(play, 0, speed, if play.notes[1] == 2 { 0 } else { 3 });
    arena.run_over(0, events);
    // The pack before her bow holds her; what is under her breaks.
    let wary = (tick as i32) < play.notes[2];
    if !wary && arena.ice_ahead_of(0, BOW + 8.0, 17.0) >= PACK {
        play.stage = arena.stage_of(&NAGLFAR);
        play.begins(ASIDE, tick, CAUGHT.lasts);
        arena.call_off_the_strikes();
    } else if tick.is_multiple_of(12) {
        arena.break_the_ice_round(0, if wary { 24.0 } else { 4.0 });
    }
}
