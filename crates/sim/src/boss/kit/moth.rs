// SPDX-License-Identifier: GPL-3.0-or-later
//! The Moth, level 7: it flies to the last waves it felt, wherever a shot landed,
//! and to a lamp above all. Its lamps light up at a shot of their color; settled
//! by one, its wings flat, it can be hurt.

use super::{ASIDE, Do, Ground, Move, Play, Recipe, Shot, Stage, Step, Timed};
use crate::arena::{Arena, Events};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece};

const WINGS: [&str; 2] = ["left wing", "right wing"];
const ABDOMEN: &str = "abdomen";
const ALL_OF_IT: &[&str] = &[WINGS[0], WINGS[1], ABDOMEN];

pub(crate) static MOTH: Recipe = Recipe {
    name: "THE MOTH",
    epithet: "it comes to your shots",
    blueprint: || {
        let pieces = vec![
            Piece::new(WINGS[0], 'g', (0, 0, 57, usize::MAX), Role::Limb),
            Piece::new(WINGS[1], 'g', (57, 0, usize::MAX, usize::MAX), Role::Limb),
            Piece::new(ABDOMEN, 'b', ALL, Role::Core),
            // The eyes on its wings.
            Piece::new("left eye", '#', (0, 0, 42, 60), Role::Armor).hanging_on(WINGS[0]),
            Piece::new("right eye", '#', (72, 0, 114, 60), Role::Armor).hanging_on(WINGS[1]),
            Piece::new("body", '#', ALL, Role::Armor),
        ];
        let shape = include_str!("../../../../../art/monsters/boss-moth/shape.txt");
        Blueprint::new(shape, pieces, |letter| if letter == 'g' { 17.0 } else { 21.0 })
    },
    stages: &[
        Stage { standing: 2, pace: 1.0, steps: &[FLIES] },
        // No wings left: it hurries.
        Stage { standing: 0, pace: 1.25, steps: &[FLIES] },
    ],
    aside: &[COMES_DOWN, SETTLED],
    flees: false,
    lamps: true,
    chain: false,
    bursts: false,
    necks: false,
    wants_room: false,
    rule: Some(is_drawn),
};

/// Its dust falls where it passes, and burns a moment after.
const DUST: Timed =
    Timed { at: 120, every: 600, does: Do::Strike { ground: Ground::Under { radius: 30.0 }, after: 162 } };
/// Some, too, where it is going: over the player, or ahead of them, if nothing else
/// draws it.
const GUST: Timed =
    Timed { at: 320, every: 600, does: Do::Strike { ground: Ground::Prey { radius: 28.0 }, after: 162 } };
/// A mote of it goes to the player.
const MOTE: Timed = Timed {
    at: 200,
    every: 470,
    does: Do::Shoot {
        from: "body",
        shot: Shot { color: 0, speed: 0.55, radius: 4.5, waits: 90, bounces: 0 },
        ahead: 60,
    },
};
const FLIES: Step = Step {
    lasts: 36_000,
    moves: Move::Flutter { speed: 1.0 },
    does: &[Timed::first(Do::TakeOff), DUST, GUST, MOTE],
    open: &[],
    warns: false,
    yields: false,
};
const FALLS: u64 = 162;
const COMES_DOWN: Step = Step {
    lasts: FALLS + 2,
    moves: Move::Leap { by: FALLS - 10 },
    does: &[
        Timed::first(Do::Strike { ground: Ground::Aimed { radius: 44.0 }, after: FALLS }),
        Timed { at: FALLS, every: 0, does: Do::Land },
    ],
    open: &[],
    warns: false,
    yields: false,
};
const SETTLED: Step = Step { lasts: 720, moves: Move::Still, does: &[], open: ALL_OF_IT, warns: false, yields: false };

/// How near a lit lamp it is before it comes down, in cells; the ticks without a
/// wave after which it comes to the player (3 s); how high a wave it feels.
const NEAR: f32 = 70.0;
const SILENCE: i32 = 540;
const FELT: f32 = 0.05;
const AHEAD: u64 = 162;

/// What `notes` holds: the tick it last felt a wave at; whether it is coming down by a
/// lamp, or settled there; which lamp.
const LAST_WAVE: usize = 0;
const DOING: usize = 1;
const BY_LAMP: usize = 2;
const COMING_DOWN: i32 = 1;
const IS_SETTLED: i32 = 2;

fn is_drawn(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let lead = |play: &mut Play, step: usize, lasts: u64| {
        (play.step, play.from, play.until) = (ASIDE + step, tick, tick + lasts);
    };
    if play.step < ASIDE && play.notes[DOING] == COMING_DOWN {
        play.notes[DOING] = IS_SETTLED;
        lead(play, 1, SETTLED.lasts);
        return;
    }
    if play.step < ASIDE && play.notes[DOING] == IS_SETTLED {
        // Its lamp goes out as it leaves.
        play.notes[DOING] = 0;
        arena.put_out(play.notes[BY_LAMP] as usize);
        return;
    }
    if play.step != 0 {
        return;
    }
    if play.notes[LAST_WAVE] == 0 {
        play.notes[LAST_WAVE] = tick as i32;
        play.prey = arena.boss_at();
    }
    if let Some((lamp, at)) = arena.lit_lamp() {
        play.prey = at;
        let (x, y) = arena.boss_at();
        if (x - at.0).hypot(y - at.1) < NEAR && tick > play.from + 60 {
            (play.left, play.aimed) = ((x, y), arena.boss_down_near(at));
            play.notes[DOING] = COMING_DOWN;
            play.notes[BY_LAMP] = lamp as i32;
            lead(play, 0, COMES_DOWN.lasts);
        }
    } else if tick.is_multiple_of(6) {
        if let Some(at) = arena.strongest_wave(FELT) {
            play.prey = at;
            play.notes[LAST_WAVE] = tick as i32;
        } else if tick as i32 - play.notes[LAST_WAVE] > SILENCE {
            // Where they are going: nobody leaves it behind by going round.
            play.prey = arena.player_soon_at(AHEAD);
        }
    }
}
