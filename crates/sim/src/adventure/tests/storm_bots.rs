// SPDX-License-Identifier: GPL-3.0-or-later
//! What someone who knows the trick of each boss of the Storm does, for the simple players of the
//! trial: `PLAIN=1` has them only fire at what is bare, for how much faster the trick is.

use super::trial::room_of;
use super::*;
use crate::arena::Lead;
use std::f32::consts::{FRAC_PI_2, PI};

/// A point of the map, in cells.
pub(super) type Spot = (f32, f32);
/// What to fire at, with which cannons, and from where.
pub(super) type Aim = (Spot, [bool; 2], Spot);

const RAIN: [bool; 2] = [true, false];
const CALL: [bool; 2] = [true, true];
const HEAT: [bool; 2] = [false, true];

pub(super) fn far((ax, ay): Spot, (bx, by): Spot) -> f32 {
    (ax - bx).hypot(ay - by)
}

/// The trick, if this boss has one and now is the time for it.
pub(super) fn trick(a: &Adventure) -> Option<Aim> {
    if std::env::var("PLAIN").is_ok() {
        return None;
    }
    let boss = a.arena.boss()?;
    let crate::boss::Mood::Fighting(crate::boss::Act::Kit(play)) = boss.mood else { return None };
    match boss.kind().name() {
        "THE BLASTED OAK" => oak(a, &play),
        "THE RAIJU" => raiju(a, &play),
        "THE TELEGRAPH" => telegraph(a),
        "THE BALL LIGHTNING" => ball(a),
        "THE WEATHER HOUSE" => weather_house(a),
        "THE WILD HUNT" => hunt(a),
        "THE LEYDEN JAR" => jar(a),
        "THE GATES OF YS" => gates(a),
        "THE KRAKEN" => kraken(a),
        "THE STORM CLOUD" => cloud(a),
        _ => None,
    }
}

/// The way out of ground about to be struck, seen for so many ticks.
pub(super) fn off_the_live_ground(a: &Adventure, reacts: u64) -> Option<Spot> {
    let p = (a.arena.player().x, a.arena.player().y);
    let seen = reacts as f32 / crate::tuning::BOLT_WARNS as f32;
    // Nor in reach of an arm that leans out: it is about to sweep.
    if let (Some(play), true) = (play_of(a), a.arena.boss().is_some_and(|b| b.kind().name() == "THE KRAKEN")) {
        let sweeps = (0..6).filter(|&k| matches!(play.each[k].what, 3 | 4) && a.arena.has_a_body(k + 1));
        let near = sweeps.map(|k| a.arena.point_of(k + 1)).find(|&q| far(q, p) < 92.0);
        if let Some(q) = near {
            let away = far(q, p).max(1.0);
            return Some(((p.0 - q.0) / away, (p.1 - q.1) / away));
        }
    }
    // Nor where the cuckoo flies.
    if let Some(crate::arena::StormSight::Beam { bird: Some((from, _)), .. }) = a.arena.storm_sight()
        && (from.0 - p.0).abs() < 22.0
    {
        return Some(((middle(room_of(a)).0 - p.0).signum(), 0.0));
    }
    // Nor in reach of a ball that floats to them.
    if a.arena.boss().is_some_and(|b| b.kind().name() == "THE BALL LIGHTNING") {
        let c = middle(room_of(a));
        let balls = (0..3).filter(|&b| a.arena.has_a_body(b)).map(|b| a.arena.point_of(b));
        if let Some(q) = balls.filter(|&q| far(q, p) < 42.0).min_by(|x, y| far(*x, p).total_cmp(&far(*y, p))) {
            let away = far(q, p).max(1.0);
            let (ux, uy) = ((p.0 - q.0) / away, (p.1 - q.1) / away);
            // Away, and to the side where there is more room.
            let side = if (c.0 - p.0) * -uy + (c.1 - p.1) * ux > 0.0 { 1.0 } else { -1.0 };
            return Some((0.6 * ux - 0.8 * side * uy, 0.6 * uy + 0.8 * side * ux));
        }
    }
    let live = a.arena.leads().filter(|l| l.crackles.is_some_and(|near| near >= seen)).map(|l| middle(l.bounds));
    let near: Vec<Spot> = live.filter(|&c| far(c, p) < 60.0).collect();
    if !near.iter().any(|&c| far(c, p) < 14.0) {
        return None;
    }
    // Whichever way leaves it the soonest.
    let ways = (0..16).map(|k| (std::f32::consts::TAU * k as f32 / 16.0).sin_cos());
    ways.min_by_key(|&(dx, dy)| {
        let out = (1..12).find(|&k| {
            let q = (p.0 + 6.0 * k as f32 * dx, p.1 + 6.0 * k as f32 * dy);
            a.arena.fits(q.0, q.1) && near.iter().all(|&c| far(c, q) > 10.0)
        });
        out.unwrap_or(99)
    })
}

/// The hollow ground of its room.
fn hollows(a: &Adventure) -> impl Iterator<Item = crate::arena::LeadLook> + '_ {
    let room = room_of(a);
    let is_here = move |b: Rect| crate::structure::rects_overlap(b, room);
    a.arena.leads().filter(move |l| is_here(l.bounds) && matches!(l.lead, Lead::Gutter { .. }))
}

/// Rain on the gutter of the side one is on, then the lightning; at what is bare otherwise.
fn oak(a: &Adventure, play: &crate::boss::kit::Play) -> Option<Aim> {
    let (arena, p) = (&a.arena, (a.arena.player().x, a.arena.player().y));
    // Struck, and all of it bare: that first.
    if play.aside().is_some() {
        return None;
    }
    let c = middle(room_of(a));
    let drunk = play.notes[0] > 0 && ((arena.tick() + 500 - play.notes[0] as u64) / 1800).is_multiple_of(2);
    let side = match play.notes[0] {
        0 => (p.0 - c.0).signum(),
        _ => {
            if drunk {
                1.0
            } else {
                -1.0
            }
        }
    };
    let coming = arena.rods().any(|r| r.1.is_some());
    if coming {
        return None;
    }
    let on_it = |x: f32| (x - c.0) * side > 0.0;
    let is_wet = |l: &crate::arena::LeadLook| l.lead == Lead::Gutter { wet: true };
    let gutter: Vec<_> = hollows(a).filter(|l| on_it(middle(l.bounds).0)).collect();
    let columns: std::collections::BTreeSet<usize> = gutter.iter().map(|l| l.bounds.0).collect();
    let dry = columns.iter().find(|&&x| !gutter.iter().any(|l| l.bounds.0 == x && is_wet(l)));
    let from = (c.0 + side * 100.0, c.1 + 44.0);
    Some(match dry {
        Some(&x) => ((x as f32 + 3.0, c.1 + 6.0), RAIN, from),
        None => ((c.0 + side * 120.0, c.1 + 6.0), CALL, from),
    })
}

/// A rod in reach is called to while it is in the cloud, from behind where it will hold it; then its
/// back.
fn raiju(a: &Adventure, play: &crate::boss::kit::Play) -> Option<Aim> {
    let (arena, p) = (&a.arena, (a.arena.player().x, a.arena.player().y));
    if arena.glows_at().is_none() {
        // Straight behind it.
        let (at, angle) = (arena.boss_body(0)?.0, arena.front_of(0));
        let bare = arena.boss()?.to_break().find(|&i| !arena.structures()[i].is_broken() && !arena.is_sheltered(i))?;
        let color = arena.structures()[bare].color()?;
        let keys = [color != SHOT_LEVELS[2], color != SHOT_LEVELS[0]];
        return Some((at, keys, (at.0 - 74.0 * angle.cos(), at.1 - 74.0 * angle.sin())));
    }
    let c = middle(room_of(a));
    let last = play.stage == 2;
    let rods = arena.rods_of_the_lair().into_iter().enumerate();
    let rods = rods.filter(|(k, _)| !last || play.notes[1] != *k as i32 + 1);
    let (_, rod) = rods.min_by(|x, y| far(x.1.at, p).total_cmp(&far(y.1.at, p)))?;
    let out = far(rod.at, c);
    let from = (rod.at.0 + 96.0 * (rod.at.0 - c.0) / out, rod.at.1 + 96.0 * (rod.at.1 - c.1) / out);
    Some((rod.at, if rod.falls { [false; 2] } else { CALL }, from))
}

/// The nearest part that waves can hurt now, and the keys for it.
pub(super) fn bare(a: &Adventure) -> Option<(Spot, [bool; 2])> {
    let (arena, p) = (&a.arena, (a.arena.player().x, a.arena.player().y));
    let open = arena.boss()?.to_break().filter(|&i| !arena.structures()[i].is_broken() && !arena.is_sheltered(i));
    let i = open
        .min_by(|&i, &j| far(arena.structures()[i].center(), p).total_cmp(&far(arena.structures()[j].center(), p)))?;
    let color = arena.structures()[i].color()?;
    Some((arena.structures()[i].center(), [color != SHOT_LEVELS[2], color != SHOT_LEVELS[0]]))
}

/// What the boss is besides its bodies, now.
fn besides(a: &Adventure) -> Option<crate::boss::kit::Besides> {
    a.arena.boss()?.besides(a.arena.tick())
}

/// Heat on the first gap before a message, from beside it; else at the drum that is open.
fn telegraph(a: &Adventure) -> Option<Aim> {
    let crate::boss::kit::Besides::Line { messages, lit, .. } = besides(a)? else { return None };
    let arena = &a.arena;
    let going = messages.into_iter().flatten().filter(|m| !m.1).map(|m| m.0);
    let coming = lit.map(|x| (x, -54.0));
    let first = going.max_by(|a, b| a.1.total_cmp(&b.1)).or(coming);
    let gaps = |(x, y): Spot| {
        [-24.0, 24.0].into_iter().find(|gap| gap + 14.0 > y).map(|gap| {
            let gap = gap.max((y + 10.0).min(gap + 12.0));
            arena.in_its_frame((x, gap))
        })
    };
    if let Some(gap) = first.and_then(gaps) {
        let is_wet = arena.hollow_ground().filter(|(p, _)| far(*p, gap) < 24.0).any(|g| g.1);
        let side = if arena.player().x > gap.0 { 1.0 } else { -1.0 };
        if is_wet {
            return Some((gap, HEAT, (gap.0 + side * 34.0, gap.1)));
        }
    }
    let (at, keys) = bare(a)?;
    let front = arena.in_its_frame((0.0, 1.0)).1 - arena.in_its_frame((0.0, 0.0)).1;
    Some((at, keys, (at.0, at.1 + front * 60.0)))
}

/// Rain on the road beside one, that a ball crosses on its way; else at the one that is bare.
fn ball(a: &Adventure) -> Option<Aim> {
    if let Some((at, keys)) = bare(a) {
        let p = (a.arena.player().x, a.arena.player().y);
        let off = far(at, p).max(1.0);
        return Some((at, keys, (at.0 + 58.0 * (p.0 - at.0) / off, at.1 + 58.0 * (p.1 - at.1) / off)));
    }
    let c = middle(room_of(a));
    // From behind the stake of the road on the side one is on.
    let p = (a.arena.player().x - c.0, a.arena.player().y - c.1);
    let side = if p.0 < 0.0 { -1.0 } else { 1.0 };
    let gutter = || hollows(a).filter(move |l| (middle(l.bounds).0 - c.0) * side > 20.0);
    let wet = gutter().filter(|l| l.lead == Lead::Gutter { wet: true }).count();
    // Beside its end, where there is room to get away.
    let from = (c.0 + side * 104.0, c.1 - 62.0);
    let keys = if wet < 18 { RAIN } else { [false; 2] };
    Some(((c.0 + side * 60.0, c.1), keys, from))
}

/// Whoever is out, from beside the yard; the rain, or the heat, that brings the other one out.
fn weather_house(a: &Adventure) -> Option<Aim> {
    let arena = &a.arena;
    let front = arena.in_its_frame((0.0, 1.0)).1 - arena.in_its_frame((0.0, 0.0)).1;
    if let Some((at, keys)) = bare(a) {
        let c = middle(room_of(a));
        let side = (at.0 - c.0).signum();
        return Some((at, keys, (at.0 + side * 50.0, at.1 + front * 6.0)));
    }
    let boss = arena.boss()?;
    let left = boss.to_break().find(|&i| !arena.structures()[i].is_broken())?;
    let he = arena.structures()[left].color() == Some(SHOT_LEVELS[2]);
    let dry = hollows(a).filter(|l| (l.lead == Lead::Gutter { wet: false }) == he).map(|l| middle(l.bounds));
    let p = (arena.player().x, arena.player().y);
    let to = dry.min_by(|a, b| far(*a, p).total_cmp(&far(*b, p)))?;
    Some((to, if he { RAIN } else { HEAT }, arena.in_its_frame((0.0, 66.0))))
}

/// In the middle of the road, beside the nearest brand.
fn hunt(a: &Adventure) -> Option<Aim> {
    let crate::boss::kit::Besides::Road(Some((from, to, ..))) = besides(a)? else { return None };
    let arena = &a.arena;
    let (from, to) = (arena.in_its_frame(from), arena.in_its_frame(to));
    let long = far(from, to);
    let (ux, uy) = ((to.0 - from.0) / long, (to.1 - from.1) / long);
    let p = (arena.player().x, arena.player().y);
    let along = ((p.0 - from.0) * ux + (p.1 - from.1) * uy).clamp(50.0, long - 40.0);
    let shot = bare(a).filter(|b| far(b.0, p) < 90.0);
    let on = shot.map_or(along, |(q, _)| ((q.0 - from.0) * ux + (q.1 - from.1) * uy).clamp(30.0, long - 24.0));
    let (at, keys) = shot.unwrap_or((to, [false; 2]));
    // Off the rut of the hound that comes.
    let hounds = [6, 7].into_iter().filter(|&h| arena.has_a_body(h)).map(|h| arena.point_of(h));
    let mut coming = hounds.filter(|q| (q.0 - from.0) * ux + (q.1 - from.1) * uy < on + 30.0);
    let off =
        coming.next_back().map_or(0.0, |q| if (q.1 - from.1) * ux - (q.0 - from.0) * uy > 0.0 { -13.0 } else { 13.0 });
    Some((at, keys, (from.0 + on * ux - off * uy, from.1 + on * uy + off * ux)))
}

/// Rain on a hollow that it has to cross to get to them. Else at its glass.
fn jar(a: &Adventure) -> Option<Aim> {
    let arena = &a.arena;
    if let Some((at, keys)) = bare(a) {
        // Straight at it, from the side it shows it on: its left, its right, or behind.
        let angle = arena.front_of(0);
        let way = match keys {
            [true, false] => angle + FRAC_PI_2,
            [true, true] => angle - FRAC_PI_2,
            _ => angle + PI,
        };
        return Some((at, keys, (at.0 + 60.0 * way.cos(), at.1 + 60.0 * way.sin())));
    }
    // The hollow it is the nearest to: rained on before it is there, for one stands beyond it, by the
    // wall.
    let c = middle(room_of(a));
    let side = if arena.point_of(0).0 - c.0 > 0.0 { 1.0 } else { -1.0 };
    let there = hollows(a).filter(|l| (middle(l.bounds).0 - c.0) * side > 0.0);
    let wet = there.filter(|l| l.lead == Lead::Gutter { wet: true }).count();
    let keys = if wet < 150 { RAIN } else { [false; 2] };
    // Here and there across it.
    let sweep = 34.0 * (0.03 * arena.tick() as f32).sin();
    Some(((c.0 + side * 70.0, c.1 + sweep), keys, (c.0 + side * 168.0, c.1)))
}

/// From the high ground beside its water, green on the rod before the gate that is open; then at the
/// bar.
fn gates(a: &Adventure) -> Option<Aim> {
    let crate::boss::kit::Besides::Tide(tide) = besides(a)? else { return None };
    let arena = &a.arena;
    let bays = [-78.0, 0.0, 78.0];
    let k = (0..3).filter(|&k| tide[k] > 0.4).max_by(|&i, &j| tide[i].total_cmp(&tide[j]))?;
    let wet = hollows(a).filter(|l| l.lead == Lead::Gutter { wet: true }).count();
    let coming = arena.rods().any(|r| r.1.is_some());
    let side = if k == 2 { -1.0 } else { 1.0 };
    let beside = arena.in_its_frame((bays[k] + side * 46.0, 52.0));
    if tide[k] < 2.0 || (wet > 60 && !coming) {
        let rod = arena.in_its_frame((bays[k], 36.0));
        return Some((rod, if tide[k] > 0.8 { CALL } else { [false; 2] }, beside));
    }
    let (at, keys) = bare(a)?;
    Some((at, keys, if coming { beside } else { arena.in_its_frame((bays[k], 6.0)) }))
}

/// Rain between the basins of a side, then green on its crane, from out of the water; else at the
/// nearest suckers.
fn kraken(a: &Adventure) -> Option<Aim> {
    let arena = &a.arena;
    let p = (arena.player().x, arena.player().y);
    let c = middle(room_of(a));
    let side = if p.1 > c.1 { 1.0 } else { -1.0 };
    let coming = arena.rods().any(|r| r.1.is_some());
    // How many stand on that side.
    let there = (1..7).filter(|&b| arena.has_a_body(b) && (arena.point_of(b).1 - c.1) * side > 0.0).count();
    let other = (1..7).filter(|&b| arena.has_a_body(b)).count() - there;
    // The last ones, or the head: by hand, right before it.
    if there + other <= 2 {
        let (at, keys) = bare(a)?;
        if there + other == 0 {
            // Its eye is only bare from the front.
            return Some((at, keys, (at.0, at.1 + 56.0)));
        }
        let off = far(at, p).max(1.0);
        // Round the head, by the wall.
        if (p.0 - c.0) * (at.0 - c.0) < 0.0 || off > 130.0 {
            let by = if (at.1 - c.1).abs() < 60.0 { side } else { (at.1 - c.1).signum() };
            let beside = 95.0 * if p.0 < c.0 { -1.0 } else { 1.0 };
            return Some((
                at,
                keys,
                match (p.1 - c.1) * by {
                    there if there > 90.0 => (at.0, c.1 + by * 112.0),
                    _ if (p.0 - c.0).abs() > 80.0 => (c.0 + beside, c.1 + by * 112.0),
                    _ => (c.0 + beside, p.1),
                },
            ));
        }
        return Some((at, keys, (at.0 + 52.0 * (p.0 - at.0) / off, at.1 + 52.0 * (p.1 - at.1) / off)));
    }
    let side = if there >= other { side } else { -side };
    let dry = hollows(a)
        .filter(|l| (24.0..96.0).contains(&(middle(l.bounds).0 - c.0).abs()))
        .filter(|l| (middle(l.bounds).1 - c.1) * side > 0.0 && l.lead == Lead::Gutter { wet: false })
        .map(|l| middle(l.bounds));
    let rod = (c.0 + side * 60.0, c.1 + side * 120.0);
    // By the wall, out of the water.
    let near = (c.0, c.1 + side * 116.0);
    if coming {
        let (at, keys) = bare(a)?;
        return Some((at, keys, (c.0 + side * 60.0, c.1 + side * 40.0)));
    }
    if let Some(to) = dry.min_by(|a, b| far(*a, p).total_cmp(&far(*b, p))) {
        // From right before it, between two arms.
        let gap = if to.0 > c.0 { 60.0 } else { -60.0 };
        return Some((to, RAIN, (c.0 + gap, c.1 + side * 40.0)));
    }
    Some((rod, CALL, near))
}

/// By a horn, on its far side, its line rained on, until it is over it; then green on the rod.
fn cloud(a: &Adventure) -> Option<Aim> {
    let crate::boss::kit::Besides::Eye(eye) = besides(a)? else { return None };
    let arena = &a.arena;
    if let Some((at, ..)) = eye {
        let p = (arena.player().x, arena.player().y);
        let off = far(at, p).max(1.0);
        return Some((at, CALL, (at.0 + 30.0 * (p.0 - at.0) / off, at.1 + 30.0 * (p.1 - at.1) / off)));
    }
    let c = middle(room_of(a));
    let q = arena.point_of(0);
    let horns = [(108.0, -66.0), (108.0, 66.0), (-108.0, 66.0), (-108.0, -66.0)].map(|h| (c.0 + h.0, c.1 + h.1));
    let k = (0..4).min_by(|&i, &j| far(horns[i], q).total_cmp(&far(horns[j], q)))?;
    let h = horns[k];
    let (sx, sy) = ((h.0 - c.0).signum(), (h.1 - c.1).signum());
    let dry = hollows(a).filter(|l| {
        let m = middle(l.bounds);
        (m.0 - c.0) * sx > 0.0 && (m.1 - c.1) * sy > 0.0 && l.lead == Lead::Gutter { wet: false }
    });
    let from = (c.0 + sx * 84.0, c.1 + sy * 34.0);
    if let Some(l) = dry.map(|l| middle(l.bounds)).next() {
        return Some((l, RAIN, from));
    }
    let is_over = ((h.0 - q.0) / 58.0).hypot((h.1 - q.1) / 36.0) < 1.0;
    let coming = arena.rods().any(|r| r.1.is_some());
    Some((c, if is_over && !coming { CALL } else { [false; 2] }, from))
}
