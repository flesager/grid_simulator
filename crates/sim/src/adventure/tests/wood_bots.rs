// SPDX-License-Identifier: GPL-3.0-or-later
//! What someone who knows the trick of each boss of the Unseen Wood does, for the simple players of the
//! trial: `PLAIN=1` has them only fire at what is bare.

use super::storm_bots::{Aim, Spot, bare, far};
use super::*;
use crate::arena::Knocking;
use crate::boss::kit::Play;
use std::f32::consts::{PI, TAU};

/// The trick, if this boss has one and now is the time for it.
pub(super) fn trick(a: &Adventure) -> Option<Aim> {
    if std::env::var("PLAIN").is_ok() {
        return None;
    }
    let boss = a.arena.boss()?;
    let crate::boss::Mood::Fighting(crate::boss::Act::Kit(play)) = boss.mood else { return None };
    match boss.kind().name() {
        "THE TREE THAT FELL" => fallen_tree(a, &play),
        "THE HULDRA" => huldra(a, &play),
        "DIOGENES" => diogenes(a, &play),
        "THE BAT" => bat(a, &play),
        "THE STAR-NOSED MOLE" => mole(a, &play),
        "THE LESHY" => leshy(a, &play),
        "THE LOG DRIVER" => log_driver(a, &play),
        "THE BOITATA" => boitata(a, &play),
        "THE DAHU" => dahu(a, &play),
        "THE FIREFLY" => firefly(a, &play),
        _ => None,
    }
}

/// Quiet until she is not there; through her, and called from behind; then at her back.
fn huldra(a: &Adventure, play: &Play) -> Option<Aim> {
    let arena = &a.arena;
    let p = (arena.player().x, arena.player().y);
    let (c, front) = (play.runs[0].at, play.swings);
    let behind = |by: f32| (c.0 - by * front.cos(), c.1 - by * front.sin());
    if let Some((_, keys)) = bare(a) {
        return Some(match play.aside() {
            Some(0) => (behind(8.0), keys, behind(62.0)),
            _ => (c, keys, p),
        });
    }
    if play.each[0].from > 0 {
        let there = far(p, behind(56.0)) < 16.0;
        return Some((c, [there, false], behind(56.0)));
    }
    // Not a sound meanwhile.
    Some((c, [false; 2], if far(p, c) > 100.0 { c } else { p }))
}

/// At the part that is bare, from a place told as its body is drawn, its front down: or from the nearest one
/// round there where one holds.
pub(super) fn at_what_is_bare(a: &Adventure, from: impl Fn(usize) -> Spot, mirrored: bool) -> Option<Aim> {
    let arena = &a.arena;
    let i = arena.boss()?.to_break().find(|&i| !arena.structures()[i].is_broken() && !arena.is_sheltered(i))?;
    let color = arena.structures()[i].color()?;
    let k = SHOT_LEVELS.iter().position(|&l| l == color)?;
    let (c, turned) = (arena.point_of(0), arena.front_of(0) - PI / 2.0);
    let (x, y) = from(k);
    let x = if mirrored { -x } else { x };
    // From there, or a little round; nearer, or farther, where leaves are in the way.
    let round = [0.0, 0.3, -0.3, 0.6, -0.6, 0.9, -0.9];
    let places: Vec<Spot> = [1.0, 0.72, 1.3]
        .into_iter()
        .flat_map(|share: f32| {
            round.map(|by: f32| {
                let (sin, cos) = (turned + by).sin_cos();
                let (x, y) = (share * x, share * y);
                (c.0 + x * cos - y * sin, c.1 + x * sin + y * cos)
            })
        })
        .collect();
    // Nor through leaves of another color.
    let at = arena.structures()[i].center();
    let clear = |q: &Spot| arena.coat_on_the_way(*q, at).is_none_or(|c| c == color);
    let holds = |q: &Spot| arena.fits(q.0, q.1) && arena.is_in_the_room(*q);
    let fits = || places.iter().copied();
    let to = fits().find(|q| holds(q) && clear(q)).or_else(|| fits().find(holds))?;
    Some((arena.structures()[i].center(), [color != SHOT_LEVELS[2], color != SHOT_LEVELS[0]], to))
}

/// Not a sound, out of its way, until its ears are down and it has gone by; then one call.
fn dahu(a: &Adventure, play: &Play) -> Option<Aim> {
    let arena = &a.arena;
    let mirrored = play.way > 0;
    match play.aside() {
        // On its back, from the hill; up again, from below.
        Some(1) => return at_what_is_bare(a, |k| [(52.0, 58.0), (56.0, -4.0), (56.0, -16.0)][k], mirrored),
        Some(2) => return at_what_is_bare(a, |k| [(-58.0, 8.0), (-58.0, -4.0), (-58.0, -4.0)][k], mirrored),
        _ => {}
    }
    let p = (arena.player().x, arena.player().y);
    let c = play.runs[0].at;
    let to_me = (p.1 - c.1).atan2(p.0 - c.0);
    let off = (to_me - arena.front_of(0) + PI).rem_euclid(TAU) - PI;
    let calls = play.notes[0] == 1 && off.abs() > 2.0 && far(p, c) < 150.0;
    // Out of its ring, toward a corner of the room.
    let hill = arena.middle_of_the_lair();
    let corner = |v: f32, half: f32| if v < 0.0 { -half } else { half };
    let from = (hill.0 + corner(p.0 - hill.0, 112.0), hill.1 + corner(p.1 - hill.1, 84.0));
    Some((c, [calls, false], from))
}

/// As many short presses as she flashed, then none.
fn firefly(a: &Adventure, play: &Play) -> Option<Aim> {
    let arena = &a.arena;
    if matches!(play.aside(), Some(1 | 2)) {
        return at_what_is_bare(a, |k| [(-66.0, -14.0), (66.0, -14.0), (0.0, -68.0)][k], false);
    }
    let p = (arena.player().x, arena.player().y);
    let presses = match play.talk.does {
        Knocking::Listens { heard } if play.step < 100 && play.step % 2 == 1 => {
            heard < play.notes[0] as u32 && (arena.tick() - play.talk.since) % 54 > 40
        }
        _ => false,
    };
    Some((arena.point_of(0), [presses, false], p))
}

/// At its crown while it lies there; then round, behind the stump.
fn fallen_tree(a: &Adventure, play: &Play) -> Option<Aim> {
    let arena = &a.arena;
    match play.aside() {
        Some(0) => return at_what_is_bare(a, |k| [(-30.0, -66.0), (32.0, -66.0), (0.0, -72.0)][k], false),
        Some(_) => return at_what_is_bare(a, |_| (0.0, 74.0), false),
        _ => {}
    }
    let (c, p) = (arena.point_of(0), (arena.player().x, arena.player().y));
    let since = arena.tick().saturating_sub(play.from);
    let lies = play.step.is_multiple_of(4) && (185..500).contains(&(since % 564));
    let crown = (c.0 + 82.0 * play.swings.cos(), c.1 + 82.0 * play.swings.sin());
    // From beside it.
    let from = (c.0 + 100.0 * (play.swings + 0.75).cos(), c.1 + 100.0 * (play.swings + 0.75).sin());
    let from = if lies && arena.fits(from.0, from.1) { from } else { p };
    Some((if lies { crown } else { c }, [lies && far(p, from) < 24.0, false], from))
}

/// Behind the trunk that is the farthest from it, calling it all the while; then round it.
fn bat(a: &Adventure, play: &Play) -> Option<Aim> {
    let arena = &a.arena;
    match play.aside() {
        Some(3) => return at_what_is_bare(a, |k| [(0.0, 74.0), (0.0, 74.0), (52.0, 50.0)][k], false),
        Some(1) => return at_what_is_bare(a, |_| (0.0, 74.0), false),
        _ => {}
    }
    let (p, m, c) = ((arena.player().x, arena.player().y), arena.middle_of_the_lair(), play.runs[0].at);
    let trees = [(-78.0, -60.0), (78.0, -60.0), (-78.0, 60.0), (78.0, 60.0)].map(|(x, y)| (m.0 + x, m.1 + y));
    let tree = trees.into_iter().min_by(|x, y| far(*x, p).total_cmp(&far(*y, p)))?;
    let long = far(tree, c).max(1.0);
    let behind = (tree.0 + 27.0 * (tree.0 - c.0) / long, tree.1 + 27.0 * (tree.1 - c.1) / long);
    let near = far(p, behind) < 14.0;
    // A call now and then keeps the tree there.
    Some((tree, [near && arena.tick() % 180 < 20, false], behind))
}

/// To his lamp as soon as he sets it down; then away with it, and at him as he comes.
fn diogenes(a: &Adventure, play: &Play) -> Option<Aim> {
    let arena = &a.arena;
    let (p, c, m) = ((arena.player().x, arena.player().y), play.runs[0].at, arena.middle_of_the_lair());
    match play.aside() {
        Some(0) if bare(a).is_some() => {
            let (at, keys) = bare(a)?;
            // Round the room, before him.
            let away = (p.0 - c.0, p.1 - c.1);
            let long = far(p, c).max(1.0);
            let back = (c.0 + 84.0 * away.0 / long, c.1 + 84.0 * away.1 / long);
            let to = if arena.is_in_the_room((back.0 + 8.0 * away.0 / long, back.1 + 8.0 * away.1 / long)) {
                back
            } else {
                m
            };
            return Some((at, keys, if far(p, c) < 74.0 { to } else { p }));
        }
        Some(0) => return Some((c, [false; 2], if far(m, c) > 70.0 { m } else { (2.0 * p.0 - c.0, 2.0 * p.1 - c.1) })),
        Some(_) => return at_what_is_bare(a, |_| (0.0, 78.0), false),
        _ => {}
    }
    let lamp = arena.nearest_lamp(p)?;
    let is_down = play.step < 100 && DIO_ROLLS.contains(&(play.stage, play.step));
    Some((
        c,
        [false; 2],
        if is_down {
            lamp
        } else if far(p, c) > 100.0 {
            m
        } else {
            p
        },
    ))
}
const DIO_ROLLS: [(usize, usize); 6] = [(0, 1), (0, 5), (1, 1), (1, 5), (2, 3), (2, 7)];

/// Whether the trick is to press the action key now.
pub(super) fn acts(a: &Adventure) -> bool {
    if std::env::var("PLAIN").is_ok() {
        return false;
    }
    let Some(boss) = a.arena.boss() else { return false };
    match boss.kind().name() {
        "DIOGENES" => a.arena.lamp_in_reach(),
        "THE LESHY" => {
            let p = a.arena.as_in_its_frame((a.arena.player().x, a.arena.player().y));
            if a.arena.lamp_in_hand() { p.0 > 116.0 } else { p.0 < 20.0 && a.arena.lamp_in_reach() }
        }
        _ => false,
    }
}

/// At the hole it digs to, from between that one and the one it comes from; then at that one.
fn mole(a: &Adventure, play: &Play) -> Option<Aim> {
    let arena = &a.arena;
    let (p, m) = ((arena.player().x, arena.player().y), arena.middle_of_the_lair());
    let hole = |n: i32| {
        let at = [(-72.0, -48.0), (72.0, -48.0), (72.0, 48.0), (-72.0, 48.0)][n.rem_euclid(4) as usize];
        (m.0 + at.0, m.1 + at.1)
    };
    let (from, to) = (hole(play.notes[0]), hole(play.notes[1]));
    let on = |share: f32| (from.0 + share * (to.0 - from.0), from.1 + share * (to.1 - from.1));
    let inward =
        |q: Spot, by: f32| (q.0 + by * (m.0 - q.0) / far(q, m).max(1.0), q.1 + by * (m.1 - q.1) / far(q, m).max(1.0));
    match play.aside() {
        Some(3) => at_what_is_bare(a, |k| [(-64.0, -30.0), (64.0, -30.0), (10.0, -70.0)][k], false),
        Some(1) => at_what_is_bare(a, |k| [(-20.0, 74.0), (20.0, 74.0), (0.0, 76.0)][k], false),
        Some(2) => Some((from, [false; 2], inward(from, 62.0))),
        _ => Some((to, [far(p, to) < 90.0, false], inward(on(0.62), 30.0))),
    }
}

/// The lantern out of his wood, far into the grass; then round him while he blows.
fn leshy(a: &Adventure, play: &Play) -> Option<Aim> {
    let arena = &a.arena;
    let p = (arena.player().x, arena.player().y);
    let on = |q: Spot| arena.in_its_frame(q);
    match play.aside() {
        Some(2) => return at_what_is_bare(a, |k| [(-62.0, 8.0), (62.0, 2.0), (0.0, -64.0)][k], false),
        Some(1) => return Some((play.runs[0].at, [false; 2], on((166.0, 60.0)))),
        _ => {}
    }
    if arena.lamp_in_hand() {
        return Some((p, [false; 2], on((126.0, 0.0))));
    }
    let lamp = arena.nearest_lamp(p)?;
    let is_free = play.stage < 2 || play.aside() == Some(0) || play.notes[0] == 1;
    let beside = on((20.0, 60.0));
    Some((lamp, [false; 2], if is_free && play.aside() != Some(3) { lamp } else { beside }))
}

/// A call when he is on his bank, none when he is on the river; at the end, from a log oneself.
fn log_driver(a: &Adventure, play: &Play) -> Option<Aim> {
    let arena = &a.arena;
    let on = |q: Spot| arena.in_its_frame(q);
    let f = arena.as_in_its_frame((arena.player().x, arena.player().y));
    let side = if f.0 < 0.0 { -1.0 } else { 1.0 };
    match play.aside() {
        Some(1) => return at_what_is_bare(a, |k| [(0.0, 76.0), (-14.0, 80.0), (30.0, 78.0)][k], false),
        Some(2) => return at_what_is_bare(a, |_| (0.0, 80.0), false),
        _ => {}
    }
    let middle = on((57.0 * side, 0.0));
    let calls = play.notes[1] == 0;
    let from = if play.stage == 2 && (arena.is_borne_at(on((57.0 * side, 44.0))) || f.1 < 58.0) {
        on((57.0 * side, 44.0))
    } else {
        on((57.0 * side, 84.0))
    };
    Some((middle, [calls, false], from))
}

/// From beside the ring that is bare; or before its open mouth.
fn at_a_ring(a: &Adventure) -> Option<Aim> {
    let arena = &a.arena;
    let i = arena.boss()?.to_break().find(|&i| !arena.structures()[i].is_broken() && !arena.is_sheltered(i))?;
    let (at, color) = (arena.structures()[i].center(), arena.structures()[i].color()?);
    let body = (0..8).filter(|&b| arena.has_a_body(b));
    let body = body.min_by(|&x, &y| far(arena.point_of(x), at).total_cmp(&far(arena.point_of(y), at)))?;
    let front = arena.front_of(body);
    let p = (arena.player().x, arena.player().y);
    let sides: &[f32] = if body == 0 { &[0.0, 0.3, -0.3] } else { &[PI / 2.0, -PI / 2.0, 1.2, -1.2, 1.9, -1.9] };
    let on = |by: &f32| (at.0 + 58.0 * (front + by).cos(), at.1 + 58.0 * (front + by).sin());
    let is_clear = |q: &Spot| arena.fits(q.0, q.1) && arena.is_in_the_room(*q) && arena.trunk_between(*q, at).is_none();
    let places = sides.iter().map(on).filter(is_clear);
    let to = places.min_by(|x, y| far(*x, p).total_cmp(&far(*y, p)))?;
    Some((at, [color != SHOT_LEVELS[2], color != SHOT_LEVELS[0]], to))
}

/// Behind a tree that a lamp lights, once there is one: from its head.
fn boitata(a: &Adventure, play: &Play) -> Option<Aim> {
    if matches!(play.aside(), Some(0 | 1)) {
        return at_a_ring(a);
    }
    let arena = &a.arena;
    let (p, c, m) = ((arena.player().x, arena.player().y), play.runs[0].at, arena.middle_of_the_lair());
    let trees = [(-102.0, -66.0), (102.0, -66.0), (-102.0, 66.0), (102.0, 66.0), (0.0, 0.0)];
    let trees = trees.map(|(x, y)| (m.0 + x, m.1 + y));
    let is_lit = |t: &Spot| arena.hand_lamps().any(|l| !l.in_hand && far(l.at, *t) < 58.0);
    let tree = trees.into_iter().filter(is_lit).min_by(|x, y| far(*x, p).total_cmp(&far(*y, p)))?;
    let long = far(tree, c).max(1.0);
    let behind = (tree.0 + 34.0 * (tree.0 - c.0) / long, tree.1 + 34.0 * (tree.1 - c.1) / long);
    Some((c, [false; 2], behind))
}
