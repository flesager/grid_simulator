// SPDX-License-Identifier: GPL-3.0-or-later
//! The Silence, level 100: no body, but the dark that fills the room. A voice alone is swallowed there; its
//! answer goes through, to one of four hearts. Then all four within ten seconds of one another. Then it puts
//! itself between the two voices of who answers, and parts them: that was its mistake.

use super::{ASIDE, Besides, Laid, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, strip};
use crate::arena::{Arena, Events, HeartLook, SilenceSight, Zone};
use crate::boss::Role;
use crate::boss::drawing::{Blueprint, Piece, turn, with_specks_in};
use crate::footprint::Side;
use crate::structure::Rect;
use crate::tuning::{SHOT_LEVELS, VIOLET};
use std::f32::consts::TAU;

/// What it can lose: its three acts, a quarter of one with each heart that is lit; then the last note.
const ACTS: [&str; 4] = ["the four of them", "within ten seconds", "parted", LAST];
const LAST: &str = "the last note";
/// In the order the bar of a boss has them.
const LETTERS: [char; 4] = ['b', 'g', 'r', 'v'];
/// Its hearts: blue, red, green, violet.
const COLORS: [f32; 4] = [SHOT_LEVELS[0], SHOT_LEVELS[2], SHOT_LEVELS[1], VIOLET];
const BOXES: [Rect; 4] = [(6, 8, 28, 24), (30, 8, 52, 24), (6, 26, 28, 42), (30, 26, 52, 42)];
const AWAY: &[&str] = &[ACTS[0], ACTS[1], ACTS[2], ACTS[3], "its rim"];

pub(crate) static SILENCE: Recipe = Recipe {
    name: "THE SILENCE",
    epithet: "nobody had ever answered it",
    blueprint: || {
        let role = |k: usize| if k == 3 { Role::Core } else { Role::Limb };
        let parts = (0..4).map(|k| Piece::new(ACTS[k], LETTERS[k], BOXES[k], role(k)));
        let rim = Piece::new("its rim", '#', (0, 0, usize::MAX, usize::MAX), Role::Armor);
        Blueprint {
            in_order: true,
            reads: |rows| {
                let full: Vec<String> = rows.iter().map(|r| r.to_string()).collect();
                let parts: Vec<(char, Rect)> = (0..4).map(|k| (LETTERS[k], BOXES[k])).collect();
                with_specks_in(&full.iter().map(String::as_str).collect::<Vec<_>>(), &parts)
            },
            pivots: vec![(29.0, 27.0)],
            away: AWAY,
            ..Blueprint::new(
                include_str!("../../../../../art/monsters/boss-silence/shape.txt"),
                parts.chain([rim]).collect(),
                |_| 100.0,
            )
        }
    },
    stages: &[
        Stage { standing: 4, pace: 1.0, steps: &[QUIET, CLOSES, QUIET, A_REST, QUIET, HOLDS_ITS_BREATH] },
        Stage { standing: 3, pace: 1.0, steps: &[QUIET, CLOSES, QUIET, TAKES_ONE, QUIET, A_REST] },
        Stage { standing: 0, pace: 1.0, steps: &[QUIET, CLOSES, QUIET, A_REST] },
    ],
    aside: &[GAPES, DRAWS_BACK, PARTS, LISTENS],
    keeps_aside: true,
    goes_on: true,
    drawn: Some(Side::Bottom),
    room: RoomOf { larger: true, plates: true, laid: &[strip(Laid::Dark, (-1, -1), (1, 1))], ..NO_SHELTER },
    rule: Some(is_answered),
    besides: Some(|play, tick| Besides::Silence(sight(play, tick))),
    ..PLAIN
};

const QUIET: Step = Step { lasts: 380, moves: Move::Rule(0), does: &[], open: &[], warns: false, yields: false };
const CLOSES: Step = Step { lasts: 186, moves: Move::Rule(1), warns: true, ..QUIET };
const A_REST: Step = Step { lasts: 178, moves: Move::Rule(2), warns: true, ..QUIET };
const HOLDS_ITS_BREATH: Step = Step { lasts: 230, moves: Move::Rule(3), warns: true, ..QUIET };
const TAKES_ONE: Step = Step { lasts: 178, moves: Move::Rule(4), warns: true, ..QUIET };
/// Its strokes hang loose: the nearest heart hears whoever sings.
const GAPES: Step = Step { lasts: 330, moves: Move::Rule(5), ..QUIET };
/// All four are lit.
const DRAWS_BACK: Step = Step { lasts: 540, moves: Move::Rule(6), ..QUIET };
/// Between the two heads it puts itself.
const PARTS: Step = Step { lasts: 288, moves: Move::Rule(7), ..QUIET };
/// It stands there, small. Both, held.
const LISTENS: Step = Step { lasts: 100_000, moves: Move::Rule(8), ..QUIET };

const SHOWS: u64 = 171;
/// Where the hearts are, from the middle, in the first two acts, and in the last one; half the size of each.
const PLACES: [(f32, f32); 4] = [(-130.0, -84.0), (130.0, -84.0), (-110.0, 84.0), (112.0, 6.0)];
const PARTED: [(f32, f32); 4] = [(-130.0, -84.0), (130.0, 84.0), (0.0, 0.0), (-100.0, 0.0)];
const HALVES: [(f32, f32); 4] = [(11.0, 9.0), (15.0, 11.0), (12.0, 10.0), (20.0, 9.0)];
/// How high its color has to be at a heart, squared, and for how many ticks.
const SUNG: f32 = 0.0011;
const LIGHTS: f32 = 100.0;
/// How long the four have, once the first is lit (10 s), and how much more after each time they were too late.
const CLOCK: u64 = 1800;
const MORE: u64 = 360;
const MOST: u64 = 4320;
/// How far the clear place of each half goes, once they are parted.
const CLEAR: f32 = 66.0;
/// For how long both have to be held, in the end (2 s).
const HELD: i32 = 360;
/// Parted, for how long none is lit before each half is shown the way to its own (40 s).
const LOST: u64 = 7200;
const CLOSE: f32 = 22.0;
const BAND: f32 = 23.0;
const HAND: f32 = 18.0;
const GONE: u64 = 720;
const NOTHING: Shot = Shot { color: 0, speed: 0.7, radius: 5.0, waits: 0, bounces: 0 };

/// What a heart does.
const DARK: u8 = 0;
const LIT: u8 = 1;

fn heart(play: &Play, n: usize) -> (f32, f32) {
    let (x, y) = if play.stage == 2 { PARTED[n] } else { PLACES[n] };
    (play.left.0 + x, play.left.1 + y)
}

/// Whether the dark drew back from there: its heart is lit, or both voices have to get to it at once.
fn is_clear(play: &Play, n: usize) -> bool {
    let lit = |n: usize| play.each[n].what == LIT;
    match n {
        _ if play.stage == 2 || lit(n) => true,
        2 => lit(0) && lit(1),
        3 => lit(0) && lit(1) && lit(2),
        _ => false,
    }
}

fn sight(play: &Play, tick: u64) -> Option<SilenceSight> {
    if play.left == (0.0, 0.0) {
        return None;
    }
    let step = SILENCE.step(*play).map(|s| s.moves);
    let since = tick.saturating_sub(play.from);
    let look = |n: usize| HeartLook {
        at: heart(play, n),
        color: COLORS[n],
        is_lit: play.each[n].what == LIT,
        hears: (play.runs[n].to.0 / LIGHTS).min(1.0),
        gapes: step == Some(Move::Rule(5)) && play.body == n,
    };
    let clock = (play.stage == 1 && play.notes[1] > 0)
        .then(|| (play.notes[1] as u64).saturating_sub(tick) as f32 / limit(play) as f32);
    Some(SilenceSight::Dark {
        middle: play.left,
        hearts: [0, 1, 2, 3].map(look),
        clear: [0, 1, 2, 3].map(|n| is_clear(play, n) || step == Some(Move::Rule(6)) || step == Some(Move::Rule(8))),
        clock,
        small: match step {
            Some(Move::Rule(6)) => Some(0.0),
            Some(Move::Rule(8)) => Some((play.notes[2] as f32 / HELD as f32).clamp(0.001, 1.0)),
            _ => None,
        },
        leads: match (play.stage, step) {
            (2, Some(Move::Rule(0..=5))) if tick.saturating_sub(play.notes[0] as u64) > LOST => {
                [0, 1, 2, 3].map(|n| match (play.each[0].what, play.each[2].what) {
                    (DARK, _) => n < 2,
                    (_, DARK) => n == 2,
                    _ => n == 3,
                })
            }
            _ => [false; 4],
        },
        parts: (step == Some(Move::Rule(7))).then_some((since as f32 / PARTS.lasts as f32).min(1.0)),
    })
}

fn limit(play: &Play) -> u64 {
    (CLOCK + MORE * play.notes[3] as u64).min(MOST)
}

/// `left`: the middle of the room; `notes[0]`: when a heart was last lit; `each[n]`: whether each heart is lit; `runs[n].to.0`: for how long it was sung to;
/// `stage`: which act it is; `notes[1]`: when the clock runs out; `notes[2]`: for how long both keys were held;
/// `notes[3]`: how many times one was too late; `body`: the heart that gapes; `prey`, `aimed`: a band, from where to
/// where.
fn is_answered(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let step = SILENCE.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let m = arena.middle_of_the_lair();
    if play.left == (0.0, 0.0) {
        play.left = m;
        (0..4).for_each(|n| arena.draw_the_dark_back(n, false));
        arena.give_the_voices_back();
        play.notes[0] = tick as i32;
        // Whoever fled comes back to the act it was in, from its start.
        let begun = arena.first_left(&ACTS);
        ACTS[begun..].iter().for_each(|act| arena.mend_it(act));
        play.stage = arena.stage_of(&SILENCE).min(2);
        match begun {
            2 => play.goes_on_to(ASIDE + 2, tick, PARTS.lasts),
            3 => {
                (0..4).for_each(|n| play.each[n].what = LIT);
                play.goes_on_to(ASIDE + 3, tick, LISTENS.lasts);
            }
            _ => {}
        }
        return;
    }
    if step.is_none() {
        return;
    }
    let me = arena.player_soon_at(0);
    let gapes = is(5).then_some(play.body);
    for n in 0..4 {
        arena.draw_the_dark_back(n, is_clear(play, n) || gapes == Some(n) || is(6) || is(7) || is(8));
    }

    if is(8) {
        play.notes[2] = if arena.are_both_held() { play.notes[2] + 1 } else { (play.notes[2] - 2).max(0) };
        if play.notes[2] >= HELD {
            arena.wear_it(LAST, 1.0);
        }
        return;
    }
    if is(6) {
        if tick + 1 >= play.until {
            play.each = Default::default();
            (0..4).for_each(|n| play.runs[n].to.0 = 0.0);
            (play.notes[1], play.notes[3]) = (0, 0);
            play.stage = arena.stage_of(&SILENCE);
            if play.stage == 2 {
                play.goes_on_to(ASIDE + 2, tick, PARTS.lasts);
            }
        }
        return;
    }
    if is(7) {
        if tick + 1 >= play.until {
            arena.part_the_voices(Some(m));
            play.notes[0] = tick as i32;
        }
        return;
    }

    // The hearts.
    let other = arena.other_half().map(|h| h.0);
    let far = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1);
    for n in 0..4 {
        if play.each[n].what == LIT {
            continue;
        }
        let at = heart(play, n);
        // Parted, each voice only gets as far as its own clear place; and what is after what was before.
        let may = match (play.stage, other) {
            (2, Some(big)) => match n {
                0 => far(me, at) < CLEAR,
                1 => far(big, at) < CLEAR,
                2 => play.each[0].what == LIT && play.each[1].what == LIT && far(me, at) < CLEAR,
                _ => play.each[2].what == LIT,
            },
            _ => true,
        };
        let sung = may && arena.sung_there(at, HALVES[n], COLORS[n]) > SUNG;
        let hears = &mut play.runs[n].to.0;
        *hears = if sung { *hears + 1.0 } else { (*hears - 0.4).max(0.0) };
    }
    // What is that loud lights one of them: the nearest; parted, the next.
    if arena.feels_the_bomb(tick) {
        let dark = (0..4).filter(|&n| play.each[n].what == DARK);
        let away = |n: usize| if play.stage == 2 { n as f32 } else { far(me, heart(play, n)) };
        if let Some(n) = dark.min_by(|&a, &b| away(a).total_cmp(&away(b))) {
            play.runs[n].to.0 = LIGHTS;
            if play.stage == 2 && n < 2 {
                (play.runs[0].to.0, play.runs[1].to.0) = (LIGHTS, LIGHTS);
            }
        }
    }
    let full = |play: &Play, n: usize| play.each[n].what == DARK && play.runs[n].to.0 >= LIGHTS;
    for n in 0..4 {
        // Nobody could be at both, there: they are lit together, or not at all.
        let alone = play.stage == 2 && n < 2 && !(full(play, 0) && full(play, 1));
        if full(play, n) && !alone {
            play.each[n].what = LIT;
            play.notes[0] = tick as i32;
            arena.wear_it(ACTS[play.stage], 0.24);
            if n == 0 && play.stage == 2 {
                play.each[1].what = LIT;
            }
            if play.stage == 1 && play.notes[1] == 0 {
                play.notes[1] = (tick + limit(play)) as i32;
            }
        }
    }
    if (0..4).all(|n| play.each[n].what == LIT) {
        arena.wear_it(ACTS[play.stage], 1.0);
        arena.call_off_the_strikes();
        play.notes[1] = 0;
        if play.stage == 2 {
            // The two halves fly at each other.
            arena.give_the_voices_back();
            play.goes_on_to(ASIDE + 3, tick, LISTENS.lasts);
        } else {
            play.goes_on_to(ASIDE + 1, tick, DRAWS_BACK.lasts);
        }
        return;
    }
    // Too late: they go out, and there is a little more time.
    if play.stage == 1 && play.notes[1] > 0 {
        if arena.is_silent(0) || arena.is_silent(1) {
            play.notes[1] += 1;
        }
        if tick >= play.notes[1] as u64 {
            play.each = Default::default();
            (0..4).for_each(|n| play.runs[n].to.0 = 0.0);
            play.notes[1] = 0;
            play.notes[3] += 1;
            arena.mend_it(ACTS[1]);
        }
    }
    if is(5) {
        return;
    }

    if is(1) && since == 0 {
        arena.strike_the_player(CLOSE, 20, 180);
    }
    if (is(2) || is(4)) && since == 0 {
        let ahead = arena.player_soon_at(30);
        let way = (arena.somewhere() % 180) as f32 * TAU / 360.0;
        play.prey = arena.on_to_the_wall(ahead, (ahead.0 + 50.0 * way.cos(), ahead.1 + 50.0 * way.sin()));
        play.aimed = arena.on_to_the_wall(ahead, (ahead.0 - 50.0 * way.cos(), ahead.1 - 50.0 * way.sin()));
        let zone = Zone::Lane { from: play.prey, to: play.aimed, half: if is(2) { BAND } else { HAND } };
        // The hand wounds nobody: it takes something else.
        if is(2) { arena.call_strike(zone, SHOWS) } else { arena.call_a_shove(zone, SHOWS) }
    }
    if is(4) && since == SHOWS - 1 {
        let zone = Zone::Lane { from: play.prey, to: play.aimed, half: HAND };
        if zone.depth(me) > -3.0 {
            arena.take_a_voice(arena.last_voice(), GONE);
        }
    }
    if is(3) && since == 180 {
        let gap = (me.1 - m.1).atan2(me.0 - m.0) + 1.1;
        for n in 0..12 {
            let way = gap + (n as f32 + 0.5) * TAU / 12.0;
            if turn(gap, way).abs() > 0.4 {
                arena.throw_out(m, way, 20.0, NOTHING);
            }
        }
    }
    if tick + 1 >= play.until && !is(0) {
        // The one that is the nearest, of those that are not lit.
        let left = (0..4).filter(|&n| play.each[n].what == DARK && n < 3 || n == 3 && is_clear(play, 3));
        let left = left.filter(|&n| play.each[n].what == DARK);
        let near = left.min_by(|&a, &b| far(me, heart(play, a)).total_cmp(&far(me, heart(play, b))));
        if let Some(n) = near.filter(|_| play.stage < 2) {
            play.body = n;
            play.goes_on_to(ASIDE, tick, GAPES.lasts);
        }
    }
}
