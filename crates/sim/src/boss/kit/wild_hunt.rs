// SPDX-License-Identifier: GPL-3.0-or-later
//! The Wild Hunt, level 57: horses without riders, and hounds, over the whole room but for one road.
//! In the middle of it one is between them, and every brand faces the road.

use super::{Besides, Does, Move, NO_SHELTER, PLAIN, Play, Recipe, Stage, Step};
use crate::arena::{Arena, Events, Zone};
use crate::boss::Role;
use crate::boss::drawing::{Blueprint, Canvas, Piece, rows as rows_of};
use crate::footprint::Side;

const BRANDS: &[&str] =
    &["first blue brand", "blue brand", "first green brand", "green brand", "first red brand", "red brand"];
const HORSES: usize = 6;
const HOUNDS: [usize; 2] = [6, 7];
const COATS: [&str; HORSES] = ["first coat", "second coat", "third coat", "fourth coat", "fifth coat", "last coat"];

macro_rules! shape {
    ($file:literal) => {
        include_str!(concat!("../../../../../art/monsters/boss-wild-hunt/", $file, ".txt"))
    };
}
/// How large the drawing of all of them is; where the point of each is on it.
const SIZE: (usize, usize) = (152, 140);
const AT: [(usize, usize); 8] = [(58, 34), (94, 34), (58, 104), (94, 104), (18, 104), (134, 104), (18, 24), (134, 24)];

pub(crate) static WILD_HUNT: Recipe = Recipe {
    name: "THE WILD HUNT",
    epithet: "nobody has seen who leads it",
    blueprint: || {
        let around = |k: usize| {
            let (x, y) = AT[k];
            (x - 17, y.saturating_sub(35), x + 17, y + 35)
        };
        let mut pieces = Vec::new();
        for k in 0..HORSES {
            let letter = ['b', 'g', 'r'][k / 2];
            pieces.push(Piece::new(BRANDS[k], letter, around(k), Role::Core).of_body(k));
            pieces.push(Piece::new(COATS[k], '#', around(k), Role::Armor).hanging_on(BRANDS[k]).of_body(k));
        }
        for (hound, name) in HOUNDS.into_iter().zip(["hound", "other hound"]) {
            pieces.push(Piece::new(name, '#', around(hound), Role::Armor).of_body(hound));
        }
        Blueprint {
            in_order: true,
            reads: |first| {
                let mut all = Canvas::new(SIZE);
                all.lay(first, (16, 33), AT[0]);
                let others = [
                    shape!("shape-left"),
                    shape!("shape-green"),
                    shape!("shape-green-left"),
                    shape!("shape-red"),
                    shape!("shape-red-left"),
                ];
                for (k, other) in others.into_iter().enumerate() {
                    all.lay(&rows_of(other), (16, 33), AT[k + 1]);
                }
                HOUNDS.into_iter().for_each(|h| all.lay(&rows_of(shape!("shape-hound")), (8, 17), AT[h]));
                all.rows()
            },
            pivots: AT.map(|(x, y)| (x as f32, y as f32)).to_vec(),
            ..Blueprint::new(shape!("shape"), pieces, |letter| match letter {
                'b' => 2.6,
                'g' => 8.0,
                _ => 2.8,
            })
        }
    },
    medal: Some(shape!("shape-red")),
    stages: &[
        Stage { standing: 6, pace: 1.0, steps: &[HORN, RIDES] },
        // One of them comes back, alone.
        Stage { standing: 3, pace: 1.0, steps: &[HORN, RIDES, STRAGGLES, HORN, RIDES] },
        // Sooner, and faster.
        Stage { standing: 0, pace: 1.0, steps: &[SOON, RIDES_ON, STRAGGLES] },
    ],
    drawn: Some(Side::Bottom),
    room: NO_SHELTER,
    // No road for the one that comes alone.
    besides: Some(|play, tick| {
        Besides::Road(
            road(play).filter(|_| nears(play, tick) > 0.0).map(|r| (r.from, r.to, nears(play, tick), herd(play, tick))),
        )
    }),
    rule: Some(rides),
    ..PLAIN
};

/// A horn, far off, and a road lights up.
const HORN: Step = Step { lasts: 300, moves: Move::Rule(0), does: &[], open: BRANDS, warns: true, yields: false };
const SOON: Step = Step { lasts: 230, ..HORN };
/// They come through the wall, and go out by the other one: as long as it takes.
const RIDES: Step = Step { lasts: 2000, moves: Move::Rule(1), warns: false, ..HORN };
const RIDES_ON: Step = Step { moves: Move::Rule(2), ..RIDES };
const STRAGGLES: Step = Step { lasts: 1200, moves: Move::Rule(3), ..RIDES };

/// Half as wide as the road is; how far from its middle the horses go, and how far one is behind the
/// other; how far aside the hounds go.
const ROAD: f32 = 21.0;
const BESIDE: f32 = 37.0;
const BEHIND: f32 = 68.0;
const RUT: f32 = 10.0;
/// How fast they ride, at first and in the end; the hounds; and who comes alone. In cells per tick.
const RIDE: [f32; 2] = [0.6, 0.78];
const HOUND: f32 = 1.0;
const ALONE: f32 = 1.3;
/// How long before the hounds show, after the horses are in; and between the two.
const LOOSED: u64 = 170;
const APART: u64 = 150;
/// How far from the wall, in cells, a horse is over the ground, not on it.
const OVER: f32 = 34.0;

/// A road across the room, told from its middle: from where to where, and which way that is.
struct Road {
    from: (f32, f32),
    to: (f32, f32),
}

/// `notes`: the way they ride, 1 down, 2 right, 3 up, 4 left, 0 for none; how far beside the middle
/// the road is, and how far from it to the walls it goes through, in cells.
fn road(play: &Play) -> Option<Road> {
    let ((ux, uy), aside, half) = (way(play.notes[0])?, play.notes[1] as f32, play.notes[2] as f32);
    let at = |along: f32| (along * ux - aside * uy, along * uy + aside * ux);
    Some(Road { from: at(-half), to: at(half) })
}

fn way(number: i32) -> Option<(f32, f32)> {
    Some(match number {
        1 => (0.0, 1.0),
        2 => (1.0, 0.0),
        3 => (0.0, -1.0),
        4 => (-1.0, 0.0),
        _ => return None,
    })
}

fn nears(play: &Play, tick: u64) -> f32 {
    match WILD_HUNT.step(*play).map(|s| s.moves) {
        Some(Move::Rule(0)) => (tick.saturating_sub(play.from) as f32 / (play.until - play.from) as f32).min(1.0),
        Some(Move::Rule(1 | 2)) => 2.0,
        _ => 0.0,
    }
}

/// How far along their way the first of them all are, and the last, from the middle of the room.
fn herd(play: &Play, tick: u64) -> Option<(f32, f32)> {
    let k = match WILD_HUNT.step(*play)?.moves {
        Move::Rule(1) => 0,
        Move::Rule(2) => 1,
        _ => return None,
    };
    let front = tick.checked_sub(play.from)? as f32 * RIDE[k] - play.notes[2] as f32 - OVER;
    let behind = (play.each[1].what.count_ones().max(1) - 1) as f32 * BEHIND;
    Some((front + 24.0, front - behind - 30.0))
}

/// Settles a road: across the room, the other way than the last one, not far from the player, nor so
/// near that they are on it already.
fn choose_a_road(arena: &Arena, play: &mut Play) {
    let me = arena.as_in_its_frame(arena.player_soon_at(0));
    let (w, h) = arena.size_of_the_lair();
    // Down or up, then right or left.
    let upright = play.notes[0] % 2 == 0;
    let (along, across) = if upright { (me.1, me.0) } else { (me.0, me.1) };
    let (long, wide) = if upright { (h, w) } else { (w, h) };
    // From the wall they are the farther from.
    let forth = along > 0.0;
    let number = match (upright, forth) {
        (true, true) => 1,
        (true, false) => 3,
        (false, true) => 2,
        (false, false) => 4,
    };
    let most = wide / 2.0 - ROAD - 34.0;
    let far = 58.0 + (arena.somewhere() % 40) as f32;
    let side = if across > 0.0 { -1.0 } else { 1.0 };
    let place = (across + side * far).clamp(-most, most);
    // Aside is to the right of who rides down, on the left of the map.
    let (ux, uy) = way(number).expect("a way");
    let aside = if upright { place * -uy } else { place * ux };
    play.notes = [number, aside as i32, (long / 2.0) as i32, play.notes[3]];
}

/// `each`: the horse that comes alone, and since when; the pairs that ride, a bit each.
fn rides(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let Some(step) = WILD_HUNT.step(*play).filter(|_| play.from <= tick) else { return };
    let since = tick - play.from;
    let standing: Vec<usize> = (0..HORSES).filter(|&k| arena.is_a_body_left(k)).collect();
    if since == 0 {
        // Gone in the night.
        for b in 0..8 {
            if arena.has_a_body(b) {
                arena.send_away(b);
            }
        }
    }
    if step.moves == Move::Rule(0) {
        if since == 0 {
            choose_a_road(arena, play);
        }
        return;
    }
    if !since.is_multiple_of(2) {
        return;
    }
    let (Some((ux, uy)), half) = (way(play.notes[0]), play.notes[2] as f32) else { return };
    if step.moves == Move::Rule(3) {
        come_alone(arena, play, tick, &standing, events);
        return;
    }
    let speed = RIDE[usize::from(step.moves == Move::Rule(2))];
    let aside = play.notes[1] as f32;
    let at = |along: f32, off: f32| {
        let off = aside + off;
        (along * ux - off * uy, along * uy + off * ux)
    };
    let angle = uy.atan2(ux);
    // From where their noses are out of the wall.
    let front = since as f32 * speed - half - OVER;
    if since == 0 {
        // Those that ride keep their place in it, whoever falls.
        play.each[1].what = (0..3).filter(|r| standing.iter().any(|k| k / 2 == *r)).map(|r| 1 << r).sum();
    }
    let rows: Vec<usize> = (0..3).filter(|r| play.each[1].what >> r & 1 == 1).collect();
    for (n, &row) in rows.iter().enumerate() {
        let along = front - n as f32 * BEHIND;
        for k in [2 * row, 2 * row + 1].into_iter().filter(|k| standing.contains(k)) {
            // The brand of the first is on its left as it rides: it goes on the right of the road.
            let off = if k % 2 == 0 { BESIDE } else { -BESIDE };
            ride_there(arena, k, (along, half), at(along, off), angle);
        }
    }
    // All the others, that nobody sees well: over all but the road.
    let me = arena.as_in_its_frame(arena.player_soon_at(0));
    let (along, off) = (me.0 * ux + me.1 * uy, me.1 * ux - me.0 * uy - aside);
    let last = front - (rows.len().max(1) - 1) as f32 * BEHIND;
    if off.abs() > ROAD + 3.0 && along < front + 24.0 && along > last - 30.0 {
        // Thrown onto the road.
        let s = -off.signum();
        arena.strike_the_player_down((-s * uy, s * ux), events);
    }
    for (n, hound) in HOUNDS.into_iter().enumerate() {
        let from = LOOSED + n as u64 * APART;
        let Some(gone) = since.checked_sub(from) else { continue };
        let along = gone as f32 * HOUND - half - 20.0;
        let off = if (n == 0) == (play.notes[3] % 2 == 0) { RUT } else { -RUT };
        ride_there(arena, hound, (along, half), at(along, off), angle);
        if along.abs() < half - OVER && arena.has_a_body(hound) {
            arena.run_over(hound, events);
        }
    }
    if last > half + 30.0 && since > LOOSED + APART + (2.0 * half / HOUND) as u64 + 60 {
        play.until = tick + 1;
        play.notes[3] += 1;
    }
}

/// A horse, or a hound, on its way: over the walls, on the ground between them, gone beyond.
fn ride_there(arena: &mut Arena, body: usize, (along, half): (f32, f32), at: (f32, f32), angle: f32) {
    if along.abs() > half + 28.0 {
        if arena.has_a_body(body) {
            arena.send_away(body);
        }
        return;
    }
    arena.puts_a_body(body, arena.in_its_frame(at), angle, along.abs() > half - OVER);
}

/// One horse, across the room through where they are.
fn come_alone(arena: &mut Arena, play: &mut Play, tick: u64, standing: &[usize], events: &mut Events) {
    let does = play.each[0];
    if does.from < play.from {
        // Its brand is on its left, or on its right: it shows to who gets out of its way on that side.
        let k = standing[play.notes[3] as usize % standing.len()];
        play.each[0] = Does { what: k as u8, from: tick.max(play.from), until: 0 };
        let me = arena.player_soon_at(100);
        let c = arena.middle_of_the_lair();
        let (w, h) = arena.size_of_the_lair();
        let from_a_side = (me.0 - c.0).abs() / w > (me.1 - c.1).abs() / h;
        let from = if from_a_side {
            (c.0 - (me.0 - c.0).signum() * (w / 2.0 + 20.0), me.1)
        } else {
            (me.0, c.1 - (me.1 - c.1).signum() * (h / 2.0 + 20.0))
        };
        let to = if from_a_side { (2.0 * c.0 - from.0, me.1) } else { (me.0, 2.0 * c.1 - from.1) };
        (play.left, play.aimed) = (from, to);
        arena.call_strike(Zone::Lane { from, to, half: 18.0 }, 162);
        return;
    }
    let k = does.what as usize;
    if !arena.is_a_body_left(k) {
        play.until = tick + 1;
        return;
    }
    let ((x0, y0), (x1, y1)) = (play.left, play.aimed);
    let long = (x1 - x0).hypot(y1 - y0).max(1.0);
    let Some(gone) = (tick - does.from).checked_sub(162).map(|t| t as f32 * ALONE) else { return };
    if gone > long {
        arena.send_away(k);
        play.until = tick + 1;
        return;
    }
    let at = (x0 + gone * (x1 - x0) / long, y0 + gone * (y1 - y0) / long);
    let near = gone.min(long - gone) < 20.0 + OVER;
    arena.puts_a_body(k, at, (y1 - y0).atan2(x1 - x0), near);
    if !near {
        arena.run_over(k, events);
    }
}
