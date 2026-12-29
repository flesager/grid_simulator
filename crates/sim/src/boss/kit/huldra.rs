// SPDX-License-Identifier: GPL-3.0-or-later
//! The Huldra, level 72: lovely from the front, hollow behind, and nobody gets behind her: she faces
//! the ship, always. But what nobody calls is not there, and what is not there does not turn round: be
//! quiet, go through her, and call her from the other side.

use super::{ASIDE, Besides, Move, NO_SHELTER, PLAIN, Play, Recipe, Shot, Stage, Step};
use crate::arena::{Arena, Events, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, turn, with_specks};
use crate::footprint::Side;
use std::f32::consts::PI;

const RIM: &str = "rim of her hollow";
const PITH: &str = "pith";
const EMBER: &str = "ember";
const OPEN: &[&str] = &[RIM, PITH, EMBER];

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 72.0,
        'g' => 22.0,
        _ => 36.0,
    }
}

fn drawn(shape: &'static str) -> Blueprint {
    Blueprint {
        in_order: true,
        reads: |rows| with_specks(rows, "bgr"),
        pivots: vec![(51.0, 33.0)],
        ..Blueprint::new(
            shape,
            vec![
                Piece::new(RIM, 'b', ALL, Role::Limb),
                Piece::new(PITH, 'g', ALL, Role::Limb),
                Piece::new(EMBER, 'r', ALL, Role::Core),
                Piece::new("bark", '#', ALL, Role::Armor),
            ],
            strength,
        )
    }
}

macro_rules! poses {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || drawn(include_str!(concat!("../../../../../art/monsters/boss-huldra/", $file, ".txt"))),
            ..PLAIN
        };)*
    };
}
poses! {
    FACES "shape";
    CALLS "shape-calls";
    TAIL "shape-tail";
    TWIGS "shape-twigs";
    BACK_GREEN "shape-back-green";
    BACK_RED "shape-back-red";
    COVERED "shape-covered";
    CURTSIES "shape-curtsies";
    CURTSIES_GREEN "shape-curtsies-green";
    CURTSIES_RED "shape-curtsies-red";
}
/// Her back, by stage; then what else she does.
const BACK: usize = 0;
const HER_FACE: usize = 1;
const SHE_CALLS: usize = 2;
const TAIL_UP: usize = 3;
const WITH_TWIGS: usize = 4;
const BACKS: [usize; 3] = [BACK, 5, 6];
const SHAWL: usize = 7;
const CURTSY: usize = 8;

pub(crate) static HULDRA: Recipe = Recipe {
    name: "THE HULDRA",
    epithet: "she never turns her back",
    blueprint: || drawn(include_str!("../../../../../art/monsters/boss-huldra/shape-back.txt")),
    medal: Some(include_str!("../../../../../art/monsters/boss-huldra/shape.txt")),
    poses: &[
        (0, &FACES),
        (0, &CALLS),
        (0, &TAIL),
        (0, &TWIGS),
        (0, &BACK_GREEN),
        (0, &BACK_RED),
        (0, &COVERED),
        (0, &CURTSIES),
        (0, &CURTSIES_GREEN),
        (0, &CURTSIES_RED),
    ],
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[WALKS, HERD, WALKS, SWEEPS, WALKS, THROWS] },
        Stage { standing: 2, pace: 1.0, steps: &[WALKS, HERD_BACK, WALKS, THROWS, WALKS, SWEEPS] },
        Stage { standing: 0, pace: 1.0, steps: &[WALKS, HERD_BACK, WALKS, SWEEPS, WALKS, THROWS] },
    ],
    aside: &[CAUGHT, CURTSIED],
    keeps_aside: true,
    goes_on: true,
    one_by_one: true,
    drawn: Some(Side::Bottom),
    in_turn: OPEN,
    room: NO_SHELTER,
    rule: Some(is_there_if_called),
    besides: Some(|play, _| Besides::Hush { gone: play.each[0].from > 0, at: play.runs[0].at, front: play.swings }),
    ..PLAIN
};

const WALKS: Step = Step { lasts: 300, moves: Move::Rule(0), does: &[], open: OPEN, warns: false, yields: false };
/// The herd nobody sees; from the second stage on, a second one crosses its way.
const HERD: Step = Step { lasts: 210, moves: Move::Rule(1), warns: true, ..WALKS };
const HERD_BACK: Step = Step { lasts: 372, moves: Move::Rule(2), warns: true, ..WALKS };
const SWEEPS: Step = Step { lasts: 200, moves: Move::Rule(3), warns: true, ..WALKS };
const THROWS: Step = Step { lasts: 300, moves: Move::Rule(4), warns: true, ..WALKS };
/// Called from behind.
const CAUGHT: Step = Step { lasts: 810, moves: Move::Rule(5), ..WALKS };
const CURTSIED: Step = Step { lasts: 400, moves: Move::Rule(6), ..WALKS };

/// How long nobody has to call for her not to be there, by stage; after how long she comes by herself,
/// and for how long she stays then, whatever one does.
const FADES: [u64; 3] = [360, 360, 270];
const COMES_BACK: u64 = 1080;
const STAYS: u64 = 300;
/// How fast she drifts in the last stage, not there; how fast she walks, and how near she comes.
const DRIFTS: f32 = 0.22;
const WALK: f32 = 0.45;
const NEAR: f32 = 66.0;
/// How far off her front one is behind her, in radians.
const BEHIND: f32 = 1.9;
/// How far off the ship she looks as she curtsies: most of her back shows.
const ASIDE_FROM_HER: f32 = 1.9;
/// The covering of her back, at the end of an opening.
const SHAWL_ON: u64 = 70;
const SHOWS: u64 = 171;
/// When the second herd is called, and the first twigs fly.
const AND_AGAIN: u64 = 162;
const HERD_HALF: f32 = 20.0;
const TWIG: Shot = Shot { color: 0, speed: 0.9, radius: 3.5, waits: 0, bounces: 0 };

/// `runs[0]`: where she is, there or not; `swings`: the way her front is. `each[0]`: `from`, the tick she
/// stopped being there, `until`, that she cannot before.
fn is_there_if_called(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let k = arena.first_standing(&[RIM, PITH]);
    let step = HULDRA.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let me = arena.player_soon_at(0);
    if play.runs[0].at == (0.0, 0.0) {
        arena.takes_its_mark(play, 0);
        play.swings = arena.front_of(0);
        arena.take_the_pose(0, HER_FACE);
    }
    let c = play.runs[0].at;
    let to_me = (me.1 - c.1).atan2(me.0 - c.0);
    let bare = is(5) && tick + SHAWL_ON < play.until || is(6);
    play.lays_bare(3, bare, tick);
    if step.is_none() {
        return;
    }

    // Since she last came, if that is later: who waits longer still finds her gone again.
    let quiet = arena.quiet_for().min(tick + STAYS - play.each[0].until.min(tick + STAYS));
    if play.each[0].from > 0 {
        // Not there: nothing goes on, and she does not turn.
        play.from += 1;
        play.until += 1;
        if k == 2 {
            let on = (c.0 + DRIFTS * play.swings.cos(), c.1 + DRIFTS * play.swings.sin());
            play.runs[0].at = arena.spot_for(0, on);
        }
        let called = quiet < 3 && !events.fired.is_empty();
        if !called && quiet < COMES_BACK {
            return;
        }
        play.each[0] = super::Does { what: 0, from: 0, until: tick + STAYS };
        let is_behind = called && turn(play.swings, to_me).abs() > BEHIND;
        if !is_behind {
            play.swings = if called { play.swings } else { to_me };
        }
        arena.puts_a_body(0, play.runs[0].at, play.swings, false);
        if is_behind {
            arena.take_the_pose(0, BACKS[k]);
            play.begins(ASIDE, tick, CAUGHT.lasts);
        }
        return;
    }
    // Not on a tick where she calls something: it would never come, all shown as it is.
    let calls = !is(0) && matches!(since, 0 | AND_AGAIN | 210);
    if play.aside().is_none() && quiet >= FADES[k] && tick >= play.each[0].until && !calls {
        arena.take_the_pose(0, HER_FACE);
        arena.send_away(0);
        play.each[0].from = tick;
        return;
    }

    // Which way she looks: at the ship; or away from it, as long as she looks for it; or aside.
    let wants = if is(5) && tick + SHAWL_ON < play.until {
        to_me + PI
    } else if is(6) {
        to_me + ASIDE_FROM_HER
    } else {
        to_me
    };
    if tick.is_multiple_of(3) {
        let most = if is(5) && tick + SHAWL_ON < play.until { 0.03 } else { 0.11 };
        play.swings += turn(play.swings, wants).clamp(-most, most);
        let far = (me.0 - c.0).hypot(me.1 - c.1);
        if is(0) && far > NEAR {
            let by = 3.0 * WALK / far;
            play.runs[0].at = arena.spot_for(0, (c.0 + by * (me.0 - c.0), c.1 + by * (me.1 - c.1)));
        }
        let pose = match () {
            _ if is(5) && tick + SHAWL_ON < play.until => BACKS[k],
            _ if is(5) => SHAWL,
            _ if is(6) => CURTSY + k,
            _ if is(1) || is(2) => SHE_CALLS,
            _ if is(3) => TAIL_UP,
            _ if is(4) => WITH_TWIGS,
            _ => HER_FACE,
        };
        arena.take_the_pose(0, pose);
        arena.puts_a_body(0, play.runs[0].at, play.swings, false);
    }

    if (is(1) || is(2)) && since == 0 {
        // From wall to wall, through the ship; then the other way across, where it is by then.
        let to = arena.player_soon_at(60);
        let off = if (to.0 - c.0).abs() > (to.1 - c.1).abs() { (0.0, 1.0) } else { (1.0, 0.0) };
        play.aimed = off;
    }
    let herd = |arena: &mut Arena, (dx, dy): (f32, f32), way: f32| {
        let to = arena.player_soon_at(60);
        let from = arena.on_to_the_wall(to, (to.0 - way * dx, to.1 - way * dy));
        let to = arena.on_to_the_wall(to, (to.0 + way * dx, to.1 + way * dy));
        arena.call_strike(Zone::Lane { from, to, half: HERD_HALF }, SHOWS);
    };
    if (is(1) || is(2)) && since == 0 {
        herd(arena, play.aimed, 1.0);
    }
    if is(2) && since == AND_AGAIN {
        let (dx, dy) = play.aimed;
        herd(arena, (dy, dx), -1.0);
    }
    if (is(1) || is(2) || is(3)) && tick + 1 >= play.until {
        play.goes_on_to(ASIDE + 1, tick, CURTSIED.lasts);
        return;
    }
    if is(3) && since == 0 {
        let at = (c.0 + 34.0 * to_me.cos(), c.1 + 34.0 * to_me.sin());
        arena.strike_there(at, 42.0, 162);
    }
    if is(4) && (since == AND_AGAIN || since == 210) {
        // Five, then between them.
        let count = if since == AND_AGAIN { 5 } else { 4 };
        arena.fan_from_a_body(0, (count, if count == 5 { 1.0 } else { 0.75 }), TWIG, 20);
    }
}
