// SPDX-License-Identifier: GPL-3.0-or-later
//! What someone who knows the trick of each boss of the Fair does, for the simple players of the
//! trial: `PLAIN=1` has them only fire at what is bare.

use super::storm_bots::{Aim, Spot, bare, far};
use super::trial::room_of;
use super::*;
use std::f32::consts::{PI, TAU};

/// The trick, if this boss has one and now is the time for it.
pub(super) fn trick(a: &Adventure) -> Option<Aim> {
    if std::env::var("PLAIN").is_ok() {
        return None;
    }
    let boss = a.arena.boss()?;
    let crate::boss::Mood::Fighting(crate::boss::Act::Kit(play)) = boss.mood else { return None };
    match boss.kind().name() {
        "THE SHOOTING GALLERY" => gallery(a, &play),
        "THE LOVE TESTER" => love_tester(a),
        "THE KNIFE THROWER" => knife_thrower(a),
        "THE CAROUSEL" => carousel(a),
        "NARCISSUS" => narcissus(a, &play),
        "THE LOOKING GLASS" => looking_glass(a, &play),
        "THE SHADOW HANDS" => shadow_hands(a, &play),
        "THE SPIRIT PHOTOGRAPHER" => photographer(a, &play),
        "THE PHONOGRAPH" => phonograph(a, &play),
        "THE DODGEMS" => dodgems(a, &play),
        _ => None,
    }
}

/// How many ticks ago the ship fired first, of what the late one has still to do again.
fn fired_since(a: &Adventure) -> Option<usize> {
    fired_by(a, |fired| fired != [false; 2])
}

/// The same, of those shots alone.
fn fired_by(a: &Adventure, with: impl Fn([bool; 2]) -> bool) -> Option<usize> {
    let long = a.arena.late_track().len();
    a.arena.late_track().position(|m| with(m.fired)).map(|first| long - first)
}

/// Two seconds of fire at a duck, though it lies flat; then aside, and quiet, until the late one did
/// it again; then at all of them, while the chain is jammed.
fn gallery(a: &Adventure, play: &crate::boss::kit::Play) -> Option<Aim> {
    let arena = &a.arena;
    let front = arena.in_its_frame((0.0, 1.0)).1 - arena.in_its_frame((0.0, 0.0)).1;
    let before = |at: Spot, far: f32| (at.0, at.1 + front * far);
    if (arena.tick() as i32) < play.notes[1] {
        let (at, keys) = bare(a)?;
        return Some((at, keys, before(at, 62.0)));
    }
    let p = (arena.player().x, arena.player().y);
    let ducks = arena.boss()?.to_break().filter(|&i| !arena.structures()[i].is_broken());
    let i = ducks.min_by(|&i, &j| {
        let of = |k: usize| far(arena.structures()[k].center(), arena.in_its_frame((0.0, -70.0)));
        of(i).total_cmp(&of(j))
    })?;
    let (at, color) = (arena.structures()[i].center(), arena.structures()[i].color()?);
    let keys = [color != SHOT_LEVELS[2], color != SHOT_LEVELS[0]];
    match fired_since(a) {
        None => Some((at, keys, before(at, 62.0))),
        Some(ago) if ago < 360 => Some((at, keys, before(at, 62.0))),
        // Away from where one fired, and nothing more.
        Some(_) => {
            let c = arena.in_its_frame((0.0, 30.0));
            let side = if p.0 < c.0 { -1.0 } else { 1.0 };
            Some((at, [false; 2], (c.0 + side * 70.0, c.1)))
        }
    }
}

/// Red on the hot palm for two seconds, then blue on the cold one, as the late one warms the first; its
/// heart when it is bare. From beyond the screens.
fn love_tester(a: &Adventure) -> Option<Aim> {
    let arena = &a.arena;
    if arena.boss_part_is_bare("heart") {
        let at = arena.in_its_frame((0.0, -60.0));
        return Some((at, [true; 2], arena.in_its_frame((0.0, 10.0))));
    }
    // The hand that wants red, open or shut.
    let hot = if arena.has_a_body(1) {
        -1.0
    } else if arena.has_a_body(4) {
        1.0
    } else {
        return None;
    };
    let at = |side: f32| arena.in_its_frame((side * 66.0, -62.0));
    let from = |side: f32| arena.in_its_frame((side * 76.0, 22.0));
    let p = (arena.player().x, arena.player().y);
    let near = |side: f32| far(p, from(side)) < 24.0;
    Some(match fired_by(a, |fired| fired == [false, true]) {
        Some(ago) if ago > 380 => (at(-hot), [near(-hot), false], from(-hot)),
        _ => (at(hot), [false, near(hot)], from(hot)),
    })
}

/// Behind the one that is open. Else in the middle for a while, then to a corner before they stop: they
/// are nearly all nearer to who comes after.
fn dodgems(a: &Adventure, play: &crate::boss::kit::Play) -> Option<Aim> {
    let arena = &a.arena;
    let p = (arena.player().x, arena.player().y);
    let motor = |b: usize| {
        let mut parts = arena.boss().into_iter().flat_map(|boss| boss.to_break());
        parts.find(|&i| !arena.is_sheltered(i) && far(arena.structures()[i].center(), arena.point_of(b)) < 24.0)
    };
    let open: Vec<(usize, usize)> =
        (0..4).filter(|&b| arena.has_a_body(b)).filter_map(|b| Some((b, motor(b)?))).collect();
    let (room, c) = (room_of(a), middle(room_of(a)));
    if let Some(&(b, i)) =
        open.iter().min_by(|x, y| far(arena.point_of(x.0), p).total_cmp(&far(arena.point_of(y.0), p)))
    {
        let (at, angle) = (arena.point_of(b), arena.front_of(b));
        let behind = |by: f32| (at.0 - by * angle.cos(), at.1 - by * angle.sin());
        let color = arena.structures()[i].color()?;
        let keys = [color != SHOT_LEVELS[2], color != SHOT_LEVELS[0]];
        let from = [66.0, 54.0, 44.0].map(behind).into_iter().find(|q| {
            let inside = |v: f32, low: usize, high: usize| (low as f32 + 8.0..high as f32 - 8.0).contains(&v);
            inside(q.0, room.0, room.2) && inside(q.1, room.1, room.3)
        });
        if let Some(from) = from {
            return Some((behind(12.0), keys, from));
        }
    }
    let leaves = play.step == 0 && arena.tick() > play.from + 130 || play.step == 1 || play.step == 2;
    Some((p, [false; 2], if leaves { (c.0 + 116.0, c.1 + 84.0) } else { c }))
}

/// Fire at its throat for a while; then round to its back without a sound, until the late one speaks;
/// then at the crank, or at the drum, as long as it has its back turned.
fn phonograph(a: &Adventure, play: &crate::boss::kit::Play) -> Option<Aim> {
    let arena = &a.arena;
    let (c, front) = (arena.point_of(0), arena.front_of(0));
    let p = (arena.player().x, arena.player().y);
    let way = (p.1 - c.1).atan2(p.0 - c.0);
    let at = |angle: f32, far: f32| (c.0 + far * angle.cos(), c.1 + far * angle.sin());
    let off = |from: f32| (way - from + PI).rem_euclid(TAU) - PI;
    let (reed, crank) = (arena.stands("reed"), arena.stands("crank"));
    if reed && !crank {
        return None;
    }
    let back = if crank { [true, true] } else { [false, true] };
    // Behind it, and it does not turn, or it listens to somebody else.
    let behind = off(front + PI).abs() < 0.5;
    let hears_the_late_one = arena.late().is_some_and(|l| far(l.0.at, play.prey) < 14.0) && far(p, play.prey) > 60.0;
    if (crank || !reed) && (play.aside().is_some() || (behind && hears_the_late_one)) {
        return Some((at(front + PI, 16.0), back, at(front + PI, 84.0)));
    }
    match fired_since(a) {
        // Its throat, or nothing much once that is gone: a call.
        None => Some((at(way, 30.0), [reed, !reed], at(way, 96.0))),
        Some(ago) if ago < 230 => Some((at(way, 30.0), [reed, !reed], at(way, 96.0))),
        Some(_) => {
            // Round, by steps, to the other side of where the late one will speak from.
            let speaks = arena.late_track().find(|m| m.fired != [false; 2])?.at;
            let from = (speaks.1 - c.1).atan2(speaks.0 - c.0);
            let left = -off(from + PI);
            let next = if left.abs() < 0.5 { from + PI } else { way + 0.7 };
            Some((c, [false; 2], at(next, 96.0)))
        }
    }
}

/// Where to go whatever is about to fall there, if that is the trick.
pub(super) fn keeps_to(a: &Adventure) -> Option<(f32, f32)> {
    if holds_still(a) {
        return Some((0.0, 0.0));
    }
    let to = second_in_the_picture(a)?;
    let p = (a.arena.player().x, a.arena.player().y);
    Some(if far(p, to) > 5.0 { (to.0 - p.0, to.1 - p.1) } else { (0.0, 0.0) })
}

/// Where the ship and the late one are both in the frame as the picture is taken: on the line from the
/// camera to where the late one will be, a good way from it.
fn second_in_the_picture(a: &Adventure) -> Option<Spot> {
    let boss = a.arena.boss().filter(|b| b.kind().name() == "THE SPIRIT PHOTOGRAPHER")?;
    let crate::boss::Mood::Fighting(crate::boss::Act::Kit(play)) = boss.mood else { return None };
    if std::env::var("PLAIN").is_ok() || play.aside().is_some() || ![1, 5].contains(&play.step) {
        return None;
    }
    let left = play.until.saturating_sub(12).saturating_sub(a.arena.tick());
    let late = a.arena.late_soon_at(left)?;
    let (c, room) = (a.arena.point_of(0), room_of(a));
    let long = far(late, c).max(1.0);
    let (ux, uy) = ((late.0 - c.0) / long, (late.1 - c.1) / long);
    let inside = |q: &Spot| {
        let holds = |v: f32, low: usize, high: usize| (low as f32 + 8.0..high as f32 - 8.0).contains(&v);
        holds(q.0, room.0, room.2) && holds(q.1, room.1, room.3) && far(*q, c) > 62.0
    };
    [56.0, -56.0, 46.0, -46.0].map(|by| (late.0 + by * ux, late.1 + by * uy)).into_iter().find(inside)
}

/// Whether the trick is not to move now: he outlines them.
fn holds_still(a: &Adventure) -> bool {
    let Some(boss) = a.arena.boss().filter(|b| b.kind().name() == "THE KNIFE THROWER") else { return false };
    let crate::boss::Mood::Fighting(crate::boss::Act::Kit(play)) = boss.mood else { return false };
    let outlines = [1, 5].contains(&play.step) && play.stage == 0
        || [3, 7].contains(&play.step) && play.stage == 1
        || [1, 7].contains(&play.step) && play.stage == 2;
    std::env::var("PLAIN").is_err() && outlines
}

/// Straight behind him while he bends over his knives.
fn knife_thrower(a: &Adventure) -> Option<Aim> {
    let arena = &a.arena;
    let (_, keys) = bare(a)?;
    let (c, front) = (arena.point_of(0), arena.front_of(0));
    let behind = |far: f32| (c.0 - far * front.cos(), c.1 - far * front.sin());
    Some((behind(12.0), keys, behind(76.0)))
}

/// Straight behind it while its cloth is off; before it, for its lens. Else, before a picture, one stands
/// still where there is room beyond: the late one will be there.
fn photographer(a: &Adventure, play: &crate::boss::kit::Play) -> Option<Aim> {
    let arena = &a.arena;
    let (c, front) = (arena.point_of(0), arena.front_of(0));
    if let Some((_, keys)) = bare(a) {
        let side = if arena.stands("plate holder") || arena.stands("shutter") { -1.0 } else { 1.0 };
        let on = |far: f32| (c.0 + side * far * front.cos(), c.1 + side * far * front.sin());
        return Some((on(12.0), keys, on(80.0)));
    }
    let p = (arena.player().x, arena.player().y);
    ([0, 4].contains(&play.step) && far(p, c) > 72.0).then_some((c, [false; 2], p))
}

/// On a brake for a while, then off it, to fire at what is bare as the late one stands there.
fn carousel(a: &Adventure) -> Option<Aim> {
    let arena = &a.arena;
    let c = arena.point_of(0);
    let p = (arena.player().x, arena.player().y);
    let side = if p.0 < c.0 { -1.0 } else { 1.0 };
    let brake = (c.0 + side * 104.0, c.1);
    let on_it = |q: Spot| (q.0 - c.0).abs() > 95.0 && (q.0 - c.0).abs() < 113.0 && (q.1 - c.1).abs() < 9.0;
    // How long one has been there, of what the late one has to do again.
    let stood = arena.late_track().rev().take_while(|m| on_it(m.at)).count();
    let will = arena.late_track().filter(|m| on_it(m.at)).count();
    let late_is_there = arena.late().is_some_and(|l| on_it(l.0.at) && !l.1);
    if (will == 0 && !late_is_there) || (stood > 0 && stood < 440) {
        return Some((c, [false; 2], brake));
    }
    let (at, keys) = bare(a)?;
    let long = far(at, c).max(1.0);
    let out = if long < 20.0 {
        ((p.0 - c.0) / far(p, c), (p.1 - c.1) / far(p, c))
    } else {
        ((at.0 - c.0) / long, (at.1 - c.1) / long)
    };
    Some((at, keys, (at.0 + 52.0 * out.0, at.1 + 52.0 * out.1)))
}

/// Blue at the lamp, from where a hand does not cover it; in the dark, whoever gropes, from behind.
fn shadow_hands(a: &Adventure, play: &crate::boss::kit::Play) -> Option<Aim> {
    let arena = &a.arena;
    let p = (arena.player().x, arena.player().y);
    if arena.tick() < play.each[0].until {
        let there = [1, 2].into_iter().filter(|&b| arena.has_a_body(b));
        let b = there.min_by(|&x, &y| far(arena.point_of(x), p).total_cmp(&far(arena.point_of(y), p)))?;
        let (c, front) = (arena.point_of(b), arena.front_of(b));
        let behind = |by: f32| (c.0 - by * front.cos(), c.1 - by * front.sin());
        let red = b == 2 && arena.stands("seam of the left glove");
        let blue = b == 1 && arena.stands("seam of the right glove");
        return Some((
            c,
            if red {
                [false, true]
            } else if blue {
                [true, false]
            } else {
                [true; 2]
            },
            behind(62.0),
        ));
    }
    let lamp = arena.has_a_body(0).then(|| arena.point_of(0));
    let lamp = lamp.or_else(|| {
        let b = [1, 2].into_iter().find(|&b| arena.has_a_body(b))?;
        let (c, front) = (arena.point_of(b), arena.front_of(b));
        Some((c.0 + 26.0 * front.cos(), c.1 + 26.0 * front.sin()))
    })?;
    let down = arena.in_its_frame((0.0, 1.0)).1 - arena.in_its_frame((0.0, 0.0)).1;
    Some((lamp, [true, false], if arena.has_a_body(0) { (lamp.0, lamp.1 + 70.0 * down) } else { p }))
}

/// Where one's image looks into the leaf that is ajar, at 45 degrees; straight behind it once that has
/// fallen; at its back when it shows it on this side.
fn looking_glass(a: &Adventure, play: &crate::boss::kit::Play) -> Option<Aim> {
    let arena = &a.arena;
    let n = ["blue back", "green back", "lock"].iter().position(|name| arena.stands(name))?;
    let keys = [[true, false], [true; 2], [false, true]][n];
    let c = arena.as_in_its_frame(arena.point_of(0));
    let on = |p: Spot| arena.in_its_frame(p);
    if play.each[0].what == 1 {
        return Some((on((c.0, c.1 + 10.0)), keys, on((c.0, c.1 + 76.0))));
    }
    // What the image aims at is over there; one aims at the same place, on this side of the glass.
    let target = on((c.0, c.1 + 8.0));
    let side = if play.aside().is_some() {
        0.0
    } else if play.notes[0] == 0 {
        -1.0
    } else {
        1.0
    };
    let from = if side == 0.0 { on((c.0, c.1 + 76.0)) } else { on((c.0 + side * 58.0, c.1 + 66.0)) };
    Some((target, keys, from))
}

/// Called from across the pool, then hit in the back as the late one calls him; one voice in each ear;
/// then fire where the other one will stop, and be on its other side as it does.
fn narcissus(a: &Adventure, play: &crate::boss::kit::Play) -> Option<Aim> {
    let arena = &a.arena;
    let c = middle(room_of(a));
    let p = (arena.player().x, arena.player().y);
    let (h, front) = (arena.point_of(0), arena.front_of(0));
    let round = |angle: f32, far: f32| (c.0 + far * angle.cos(), c.1 + 0.86 * far * angle.sin());
    let his = (h.1 - c.1).atan2(h.0 - c.0);
    let here = (p.1 - c.1).atan2(p.0 - c.0);
    let turned = |from: f32, to: f32| (to - from + PI).rem_euclid(TAU) - PI;
    // By steps round the pool, never over it.
    let to = |angle: f32, far: f32| {
        let left = turned(here, angle);
        if left.abs() < 0.5 { round(angle, far) } else { round(here + left.signum() * 0.6, 116.0) }
    };
    if arena.stands("clasp of his cloak") {
        if play.aside().is_some() {
            return Some((h, [true, false], (h.0 - 56.0 * front.cos(), h.1 - 56.0 * front.sin())));
        }
        let hears_the_late_one = play.each[0].what == 2 && arena.tick() < play.each[0].from + 200;
        let called = fired_since(a);
        if hears_the_late_one && turned(here, his).abs() < 0.5 {
            return Some((h, [true, false], round(his, 146.0)));
        }
        return Some(match called {
            Some(ago) if ago > 90 => (h, [false; 2], to(his, 146.0)),
            _ if turned(here, his + PI).abs() < 0.6 => (h, [true, false], round(his + PI, 100.0)),
            _ => (h, [false; 2], to(his + PI, 100.0)),
        });
    }
    let (red, blue) = (arena.stands("red ear"), arena.stands("blue ear"));
    if red || blue {
        // Seen from above, his left is a quarter further: the red ear is on his right in the drawing.
        let ear = |side: f32, by: f32| (h.0 + side * by * front.sin(), h.1 - side * by * front.cos());
        let (red_side, blue_side) = (-1.0, 1.0);
        let from_red = ear(red_side, 74.0);
        let from_blue = ear(blue_side, 74.0);
        if !red || !blue {
            let (side, keys) = if red { (red_side, [false, true]) } else { (blue_side, [true, false]) };
            return Some((ear(side, 18.0), keys, ear(side, 74.0)));
        }
        if play.aside().is_some() {
            let nearer = far(p, from_red) < far(p, from_blue);
            return Some(if nearer {
                (ear(red_side, 18.0), [false, true], from_red)
            } else {
                (ear(blue_side, 18.0), [true, false], from_blue)
            });
        }
        return Some(match fired_by(a, |fired| fired == [false, true]) {
            Some(ago) if ago > 330 => (ear(blue_side, 18.0), [far(p, from_blue) < 20.0, false], from_blue),
            _ => (ear(red_side, 18.0), [false, far(p, from_red) < 20.0], from_red),
        });
    }
    // The other one: from behind it, or while its mirror is down.
    if !arena.has_a_body(1) {
        return Some((h, [false; 2], p));
    }
    let o = arena.point_of(1);
    let away = far(o, p).max(1.0);
    Some((o, [true; 2], (o.0 + 62.0 * (p.0 - o.0) / away, o.1 + 62.0 * (p.1 - o.1) / away)))
}
