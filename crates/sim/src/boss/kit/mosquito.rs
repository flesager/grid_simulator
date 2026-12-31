// SPDX-License-Identifier: GPL-3.0-or-later
//! The Mosquito, level 96: the smallest of a hundred, and nothing hits it in flight. Be still, and quiet: it
//! comes and sits by whoever is. Then be quick.

use super::{ASIDE, Besides, Move, NO_SHELTER, PLAIN, Play, Recipe, Shot, Stage, Step};
use crate::arena::{Arena, Events, GnatLook, SilenceSight, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of, turn};
use crate::footprint::Side;
use crate::structure::Rect;
use std::f32::consts::{FRAC_PI_2, TAU};

/// It, another one, and she: a body each, one after the other.
const BELLIES: &[&str] = &["belly", "other belly", "her belly"];
const SHE: usize = 2;
const LATER: &[&str] = &[BELLIES[1], BELLIES[2]];

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 42.0,
        _ => 25.0,
    }
}

macro_rules! shape {
    ($file:literal) => {
        include_str!(concat!("../../../../../art/monsters/boss-mosquito/", $file, ".txt"))
    };
}

fn belly(n: usize, at: Rect) -> Piece {
    Piece::new(BELLIES[n], if n == SHE { 'r' } else { 'b' }, at, if n == SHE { Role::Core } else { Role::Limb })
}

static FULL_ONE: Recipe = Recipe {
    blueprint: || Blueprint {
        in_order: true,
        pivots: vec![(27.0, 24.0)],
        ..Blueprint::new(shape!("shape-full-body"), vec![belly(0, ALL)], strength)
    },
    ..PLAIN
};
static FULL_OTHER: Recipe = Recipe {
    blueprint: || Blueprint {
        in_order: true,
        pivots: vec![(27.0, 24.0)],
        ..Blueprint::new(shape!("shape-full-body"), vec![belly(1, ALL)], strength)
    },
    ..PLAIN
};
const THIN: usize = 0;
const FULL: usize = 1;

const SIZE: (usize, usize) = (150, 56);
const AT: [(usize, usize); 3] = [(24, 28), (70, 28), (118, 28)];

pub(crate) static MOSQUITO: Recipe = Recipe {
    name: "THE MOSQUITO",
    epithet: "it only wants to be near you",
    blueprint: || Blueprint {
        in_order: true,
        reads: |rows| {
            let mut all = Canvas::new(SIZE);
            all.lay(rows, (20, 16), AT[0]);
            all.lay(rows, (20, 16), AT[1]);
            all.lay(&rows_of(shape!("shape-she-body")), (30, 26), AT[2]);
            all.rows()
        },
        pivots: AT.map(|(x, y)| (x as f32, y as f32)).to_vec(),
        away: LATER,
        ..Blueprint::new(
            shape!("shape-body"),
            vec![belly(0, (0, 0, 46, 56)), belly(1, (46, 0, 92, 56)).of_body(1), belly(2, (92, 0, 150, 56)).of_body(2)],
            strength,
        )
    },
    medal: Some(shape!("shape")),
    poses: &[(0, &FULL_ONE), (1, &FULL_OTHER)],
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[BUZZES, TEASES, BUZZES, SHAKES] },
        Stage { standing: 2, pace: 1.0, steps: &[BUZZES, TEASES, BUZZES, SHAKES] },
        Stage { standing: 0, pace: 1.0, steps: &[BUZZES, TEASES, BUZZES, SHAKES] },
    ],
    aside: &[ON_ITS_BACK, BY_THE_LAMP, IS_FULL, LANDS],
    keeps_aside: true,
    helpless: 1.0,
    goes_on: true,
    drawn: Some(Side::Bottom),
    in_turn: BELLIES,
    room: NO_SHELTER,
    rule: Some(comes_to_who_is_still),
    besides: Some(|play, tick| Besides::Silence(sight(play, tick))),
    ..PLAIN
};

const BUZZES: Step = Step { lasts: 900, moves: Move::Rule(0), does: &[], open: BELLIES, warns: false, yields: false };
const TEASES: Step = Step { lasts: SHOWS + 2 * APART + 40, moves: Move::Rule(1), warns: true, ..BUZZES };
const SHAKES: Step = Step { lasts: 300, moves: Move::Rule(2), warns: true, ..BUZZES };
const ON_ITS_BACK: Step = Step { lasts: 612, moves: Move::Rule(3), ..BUZZES };
const BY_THE_LAMP: Step = Step { lasts: 440, moves: Move::Rule(4), ..BUZZES };
const IS_FULL: Step = Step { lasts: 900, moves: Move::Rule(5), ..BUZZES };
const LANDS: Step = Step { lasts: COMES + BITES + 6, moves: Move::Rule(6), ..BUZZES };

const SHOWS: u64 = 165;
const APART: u64 = 90;
/// For how long one has to be still and quiet (1.4 s); how long it takes to come down, and to bite then.
const STILL: i32 = 252;
const COMES: u64 = 90;
const BITES: u64 = 198;
/// How far from one it sits, middle to middle; how far it bites; how far one has to go for it to think again.
const BY: f32 = 29.0;
const REACH: f32 = 36.0;
const GONE: f32 = 70.0;
/// How much of its strength a hit has to take, as it sits, to knock it over.
const KNOCKED: f32 = 0.02;
const FLIES: f32 = 1.5;
const SHE_FLIES: f32 = 0.9;
const WADDLES: f32 = 0.4;
const LANE: f32 = 12.0;
const DROP: Shot = Shot { color: 0, speed: 0.75, radius: 4.0, waits: 0, bounces: 0 };
/// The puddles, as shares of half the room, and the lamp on its wall.
pub(crate) const PUDDLES: [(f32, f32); 3] = [(-0.55, -0.4), (0.5, 0.05), (-0.35, 0.6)];

/// Which one it is now.
fn who(play: &Play) -> usize {
    play.stage.min(2)
}

fn sight(play: &Play, tick: u64) -> Option<SilenceSight> {
    let at = play.runs[0].at;
    if at == (0.0, 0.0) {
        return None;
    }
    let step = MOSQUITO.step(*play).map(|s| s.moves);
    let since = tick.saturating_sub(play.from);
    let look = match step {
        Some(Move::Rule(3)) => GnatLook::Kicks,
        Some(Move::Rule(4)) => GnatLook::Sits,
        Some(Move::Rule(6)) if since >= COMES => GnatLook::Sits,
        _ => GnatLook::Flies,
    };
    let is_full = step == Some(Move::Rule(5));
    let leaf = (play.stage == 1 && look == GnatLook::Flies).then_some(play.runs[1].at);
    Some(SilenceSight::Mosquito { at, front: play.swings, look, is_she: who(play) == SHE, is_full, leaf })
}

/// `runs[0].at`: where it is; `runs[1].at`: the shadow of a leaf, that goes about as it does; `swings`: the way its
/// front is; `notes[0]`: for how long one has been still and quiet; `prey.0`: how worn it was as it sat down;
/// `left`, `aimed`: a dart, from where to where.
fn comes_to_who_is_still(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let step = MOSQUITO.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let n = who(play);
    if play.runs[0].at == (0.0, 0.0) {
        arena.takes_its_mark(play, 0);
        play.swings = arena.front_of(0);
    }
    let sits = is(6) && since >= COMES;
    play.lays_bare(BELLIES.len(), is(3) || is(4) || is(5) || sits, tick);
    if step.is_none() {
        return;
    }
    let me = arena.player_soon_at(0);
    let c = play.runs[0].at;
    let to_me = (me.1 - c.1).atan2(me.0 - c.0);
    let speed = if n == SHE { SHE_FLIES } else { FLIES };
    let goes = |play: &mut Play, to: (f32, f32), speed: f32| {
        let at = play.runs[0].at;
        let (dx, dy) = (to.0 - at.0, to.1 - at.1);
        let left = dx.hypot(dy).max(1e-3);
        let by = left.min(speed);
        play.runs[0].at = (at.0 + by * dx / left, at.1 + by * dy / left);
        left
    };
    // The one before is broken: another comes from the wall.
    let next = arena.stage_of(&MOSQUITO);
    if next != play.stage {
        play.stage = next;
        let (m, (_, high)) = (arena.middle_of_the_lair(), arena.size_of_the_lair());
        play.runs[0].at = (m.0, m.1 - 0.5 * high + 24.0);
        play.goes_on_to(0, tick, BUZZES.lasts);
        play.notes[0] = 0;
        arena.puts_a_body(next, play.runs[0].at, FRAC_PI_2, true);
        return;
    }
    let body = n;
    // Round one, never the same way twice, as fast as it can.
    let about = |phase: f32, far: f32| {
        let t = tick as f32 * if n == SHE { 0.011 } else { 0.019 } + phase;
        (me.0 + far * (1.3 * t).cos() + 26.0 * (3.1 * t).sin(), me.1 + far * (1.7 * t).sin() + 22.0 * (2.3 * t).cos())
    };

    if is(3) || is(4) {
        if tick + 1 >= play.until {
            arena.puts_a_body(body, c, play.swings, true);
        }
        return;
    }
    if is(5) {
        // Round, and slow: away from one, as well as it can.
        let away = to_me + std::f32::consts::PI + 0.6 * (tick as f32 * 0.01).sin();
        let to = arena.within_the_walls((c.0 + 30.0 * away.cos(), c.1 + 30.0 * away.sin()), 24.0);
        goes(play, to, WADDLES);
        play.swings += turn(play.swings, away).clamp(-0.03, 0.03);
        if tick.is_multiple_of(3) {
            if n != SHE {
                arena.take_the_pose(body, FULL);
            }
            arena.puts_a_body(body, play.runs[0].at, play.swings, false);
        }
        if tick + 1 >= play.until {
            if n != SHE {
                arena.take_the_pose(body, THIN);
            }
            arena.puts_a_body(body, play.runs[0].at, play.swings, true);
        }
        return;
    }
    if is(6) {
        if since == 0 {
            let to_it = to_me + std::f32::consts::PI;
            play.runs[0].to = arena.within_the_walls((me.0 + BY * to_it.cos(), me.1 + BY * to_it.sin()), 14.0);
        }
        if since < COMES {
            let to = play.runs[0].to;
            let left = (to.0 - c.0).hypot(to.1 - c.1);
            goes(play, to, (left / (COMES - since) as f32).max(0.2));
            play.swings += turn(play.swings, to_me).clamp(-0.08, 0.08);
            if (me.0 - to.0).hypot(me.1 - to.1) > GONE {
                play.until = tick + 1;
            }
            if tick.is_multiple_of(3) {
                arena.puts_a_body(body, play.runs[0].at, play.swings, true);
            }
            return;
        }
        if since == COMES {
            play.swings = to_me;
            play.prey.0 = arena.wear_of(BELLIES[n]);
            arena.puts_a_body(body, c, to_me, false);
            arena.strike_there(c, REACH, BITES);
        }
        if arena.wear_of(BELLIES[n]) > play.prey.0 + KNOCKED {
            arena.call_off_the_strikes();
            play.goes_on_to(ASIDE, tick, ON_ITS_BACK.lasts);
            return;
        }
        if (COMES + BITES..COMES + BITES + 4).contains(&since) && events.hit {
            play.goes_on_to(ASIDE + 2, tick, IS_FULL.lasts);
            return;
        }
        if tick + 1 >= play.until {
            arena.puts_a_body(body, c, play.swings, true);
        }
        return;
    }

    let (vx, vy) = arena.player().velocity();
    let is_still = vx.hypot(vy) < 0.25 && !arena.is_a_key_down();
    play.notes[0] = if is_still { play.notes[0] + 1 } else { 0 };
    if is(0) {
        let to = arena.within_the_walls(about(0.0, 74.0), 16.0);
        goes(play, to, speed);
        let leaf = arena.within_the_walls(about(2.4, 82.0), 16.0);
        play.runs[1].at = leaf;
        if play.notes[0] >= STILL {
            play.notes[0] = 0;
            play.goes_on_to(ASIDE + 3, tick, LANDS.lasts);
            return;
        }
    }
    if is(1) {
        let dart = since / APART;
        if since.is_multiple_of(APART) && dart < 3 {
            let from = arena.within_the_walls(about(dart as f32 * 2.1, 90.0), 16.0);
            let to = arena.on_to_the_wall(from, arena.player_soon_at(30));
            play.each[dart as usize].from = tick;
            play.runs[2 + dart as usize].at = from;
            play.runs[2 + dart as usize].to = to;
            arena.call_strike(Zone::Lane { from, to, half: LANE }, SHOWS);
        }
        // Where the last one that goes off begins, then down it.
        let going = (0..3usize).rev().find(|&d| play.each[d].from > 0 && tick >= play.each[d].from + SHOWS - 20);
        let to = match going {
            Some(d) if tick >= play.each[d].from + SHOWS => play.runs[2 + d].to,
            Some(d) => play.runs[2 + d].at,
            None => play.runs[2].at,
        };
        goes(play, arena.within_the_walls(to, 14.0), if going.is_some() { 9.0 } else { 2.0 });
        if tick + 1 >= play.until {
            (0..3).for_each(|d| play.each[d].from = 0);
            // By the lamp, its front to the wall.
            let (m, (_, high)) = (arena.middle_of_the_lair(), arena.size_of_the_lair());
            play.runs[0].at = (m.0 + 60.0, m.1 - 0.5 * high + 24.0);
            play.swings = -FRAC_PI_2;
            arena.puts_a_body(body, play.runs[0].at, play.swings, false);
            play.goes_on_to(ASIDE + 1, tick, BY_THE_LAMP.lasts);
            return;
        }
    }
    if is(2) {
        if since == 0 {
            play.way = (play.way + 1).rem_euclid(3);
        }
        let (m, (wide, high)) = (arena.middle_of_the_lair(), arena.size_of_the_lair());
        let (x, y) = PUDDLES[play.way as usize];
        goes(play, (m.0 + 0.5 * wide * x, m.1 + 0.5 * high * y), 2.4);
        if since == 162 {
            let gap = to_me + 0.9;
            for k in 0..9 {
                let way = gap + (k as f32 + 0.5) * TAU / 9.0;
                if turn(gap, way).abs() > 0.45 {
                    arena.throw_out(play.runs[0].at, way, 16.0, DROP);
                }
            }
        }
    }
    let now = play.runs[0].at;
    let went = (now.0 - c.0, now.1 - c.1);
    if went.0.hypot(went.1) > 0.3 {
        play.swings += turn(play.swings, went.1.atan2(went.0)).clamp(-0.12, 0.12);
    }
    if tick.is_multiple_of(3) {
        arena.puts_a_body(body, now, play.swings, true);
    }
}
