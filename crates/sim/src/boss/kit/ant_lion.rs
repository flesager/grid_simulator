// SPDX-License-Identifier: GPL-3.0-or-later
//! The Ant Lion, level 41: a larva that waits at the bottom of a hole in the sand. The ring of
//! sand round its hole smothers what one fires: red opens a window in it. It digs from hole to
//! hole; its windows stay.

use super::{
    ASIDE, Bed, Do, Ground, Move, NO_SHELTER, PLAIN, POOL, Play, Pool, Recipe, RoomOf, Shot, Stage, Step, Timed,
};
use crate::arena::{Arena, Dust, Events, SandState, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece};
use crate::footprint::Side;

const HUMPS: &[&str] = &["left hump", "right hump"];
const BELLY: &str = "belly";
const ALL_OF_IT: &[&str] = &[HUMPS[0], HUMPS[1], BELLY];

/// The same parts, on either of its drawings, so wide.
fn pieces(wide: usize) -> Vec<Piece> {
    vec![
        Piece::new(HUMPS[0], 'g', (0, 0, wide / 2, 60), Role::Limb),
        Piece::new(HUMPS[1], 'g', ALL, Role::Limb),
        Piece::new(BELLY, 'r', ALL, Role::Core),
        Piece::new("shell", '#', ALL, Role::Armor),
    ]
}

fn strength(letter: char) -> f32 {
    if letter == 'g' { 25.0 } else { 36.0 }
}

pub(crate) static ANT_LION: Recipe = Recipe {
    name: "THE ANT LION",
    epithet: "it waits at the bottom of its hole",
    blueprint: || {
        let shape = include_str!("../../../../../art/monsters/boss-ant-lion/shape.txt");
        Blueprint {
            in_order: true,
            reads: with_a_hint_of_its_belly,
            pivots: vec![(27.0, 24.0)],
            ..Blueprint::new(shape, pieces(54), strength)
        }
    },
    second: Some(&BARE),
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[BURIES, DIGS, FLINGS, RESTS, FLINGS, RESTS] },
        Stage { standing: 2, pace: 1.0, steps: &[BURIES, DIGS, FLINGS, RESTS, RESTS] },
        Stage { standing: 0, pace: 1.0, steps: &[BURIES, DIGS, FLINGS, RESTS, RESTS] },
    ],
    aside: &[SNAPS, STUCK],
    keeps_aside: true,
    drawn: Some(Side::Bottom),
    digs: true,
    room: RoomOf { sands: &[ring(0), ring(1), ring(2), ring(3)], ..NO_SHELTER },
    rule: Some(lies_in_wait),
    ..PLAIN
};

/// Its humps gone: a few cells of each are left in the corners of the drawing.
static BARE: Recipe = Recipe {
    name: "",
    epithet: "",
    blueprint: || {
        let shape = include_str!("../../../../../art/monsters/boss-ant-lion/shape-belly.txt");
        Blueprint {
            in_order: true,
            reads: with_its_humps,
            pivots: vec![(26.0, 23.0)],
            ..Blueprint::new(shape, pieces(52), strength)
        }
    },
    ..PLAIN
};

fn with_a_hint_of_its_belly(shape: &[&str]) -> Vec<String> {
    let mut all = Canvas::new((shape[0].len(), shape.len()));
    all.lay(shape, (0, 0), (0, 0));
    all.fill((26, 21), (2, 2), b'r');
    all.rows()
}

fn with_its_humps(shape: &[&str]) -> Vec<String> {
    let mut all = Canvas::new((shape[0].len(), shape.len()));
    all.lay(shape, (0, 0), (0, 0));
    for x in [0, 50] {
        all.fill((x, 0), (2, 2), b'g');
    }
    all.rows()
}

/// The middle of each hole, in blocks from that of the room; how far its ring of sand goes, and
/// the share of that which is clear.
const HOLES: [(f32, f32); 4] = [(-17.0, -12.0), (17.0, -12.0), (17.0, 12.0), (-17.0, 12.0)];
const RING: f32 = 8.0;
const CLEAR: f32 = 6.0 / RING;

const fn ring(k: usize) -> Bed {
    let area = Pool { at: HOLES[k], half: (RING, RING), isle: CLEAR, ..POOL };
    Bed { area, dust: Dust::Plain, state: SandState::Heap }
}

/// The ground swells: it is about to go.
const BURIES: Step = Step { lasts: 110, moves: Move::Rule(0), does: &[], open: ALL_OF_IT, warns: true, yields: false };
/// Under the sand; it comes up in another hole, that shakes before.
const COMES: u64 = 230;
const DIGS: Step = Step {
    lasts: COMES + 2,
    moves: Move::Leap { by: COMES - 20 },
    does: &[
        Timed::first(Do::TakeOff),
        Timed { at: COMES - 162, every: 0, does: Do::Strike { ground: Ground::Aimed { radius: 30.0 }, after: 162 } },
        Timed { at: COMES, every: 0, does: Do::Land },
    ],
    open: &[],
    warns: false,
    ..BURIES
};
const CLOD: Shot = Shot { color: 1, speed: 0.9, radius: 4.0, waits: 40, bounces: 0 };
/// Its jaws dip, then sand flies over its ring; and some comes down where they are going.
const FLINGS: Step = Step {
    lasts: 330,
    moves: Move::Turn { every: 6, ahead: 0, beside: 0.0 },
    does: &[
        Timed { at: 162, every: 0, does: Do::Fan { count: 3, spread: 0.3, shot: CLOD, ahead: 0 } },
        Timed { at: 120, every: 0, does: Do::Aim { ahead: 160, apart: 0.0 } },
        Timed { at: 121, every: 0, does: Do::Strike { ground: Ground::Prey { radius: 20.0 }, after: 165 } },
    ],
    ..BURIES
};
const RESTS: Step = Step { lasts: 330, moves: Move::Rule(1), does: &[], warns: false, ..BURIES };
/// Its jaws wide open at who came too near; then they are stuck in the ground, and all of it out.
const SNAPS: Step = Step { lasts: 164, moves: Move::Rule(2), ..BURIES };
const STUCK: Step = Step { lasts: 560, moves: Move::Rule(3), does: &[], warns: false, ..BURIES };

/// How near its middle one has to be for it to snap, in cells: in its ring, or in a breach of it; how far it throws itself, how far
/// its jaws go beyond, and how wide on each side.
const NEAR: f32 = 56.0;
const LUNGE: f32 = 54.0;
const JAWS: (f32, f32) = (28.0, 15.0);

/// `notes`: the hole it is in, or goes to, from 1; whether the last one was heaped up again.
fn lies_in_wait(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    if play.step == usize::MAX {
        return;
    }
    let bare = HUMPS.iter().all(|h| !arena.stands(h));
    if bare && !arena.has_its_other_shape() && arena.digs_at().is_none() {
        arena.change_shape();
    }
    let Some(step) = ANT_LION.step(*play) else { return };
    let since = tick - play.from;
    let at = arena.point_of(0);
    let c = arena.middle_of_the_lair();
    let hole = |k: usize| (c.0 + 6.0 * HOLES[k].0, c.1 + 6.0 * HOLES[k].1);
    match step.moves {
        Move::Rule(0) if since == 0 => {
            let me = arena.player_soon_at(240);
            let far = |k: &usize| (hole(*k).0 - me.0).hypot(hole(*k).1 - me.1);
            let others = (0..HOLES.len()).filter(|&k| k as i32 + 1 != play.notes[0]);
            let next = others.min_by(|a, b| far(a).total_cmp(&far(b))).expect("a hole");
            play.notes[0] = next as i32 + 1;
            // Its belly bare, it heaps a ring up again: not twice in a row.
            if play.stage + 1 == ANT_LION.stages.len() {
                play.notes[1] = 1 - play.notes[1];
                if play.notes[1] == 1 {
                    let (x, y) = hole(next);
                    arena.turn_the_sand(SandState::Heap, |p| (p.0 - x).hypot(p.1 - y) < 6.0 * RING + 3.0);
                }
            }
        }
        Move::Leap { .. } if since == 0 => {
            (play.left, play.aimed) = (at, hole(play.notes[0].max(1) as usize - 1));
        }
        Move::Rule(1) if since == 0 && arena.is_near_a_body(0, NEAR) => {
            play.goes_on_to(ASIDE, tick, SNAPS.lasts);
            let me = arena.player_soon_at(30);
            arena.look_at(0, me);
            let far = (me.0 - at.0).hypot(me.1 - at.1).max(1.0);
            let on = |by: f32| (at.0 + by * (me.0 - at.0) / far, at.1 + by * (me.1 - at.1) / far);
            arena.call_strike(Zone::Lane { from: at, to: on(LUNGE + JAWS.0), half: JAWS.1 }, 162);
            play.aimed = on(LUNGE);
        }
        // All of it comes after its jaws.
        Move::Rule(2) if tick + 1 >= play.until => play.goes_on_to(ASIDE + 1, tick, STUCK.lasts),
        Move::Rule(3) => {
            if since == 0 {
                arena.takes_its_mark(play, 0);
                play.runs[0].to = arena.spot_for(0, play.aimed);
            }
            if since < 60 {
                arena.run_on(play, 0, 1.6, 4);
            }
        }
        _ => {}
    }
}
