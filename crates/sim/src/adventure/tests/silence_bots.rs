// SPDX-License-Identifier: GPL-3.0-or-later
//! What someone who knows the trick of each boss of the country of the Silence does, for the simple players of
//! the trial: `PLAIN=1` has them only fire at what is bare.

use super::storm_bots::{Aim, Spot, far};
use super::wood_bots::at_what_is_bare;
use super::*;
use crate::boss::kit::Play;

const BOTH: [bool; 2] = [true, true];

/// The trick, if this boss has one and now is the time for it.
pub(super) fn trick(a: &Adventure) -> Option<Aim> {
    if let Some(crate::arena::SilenceSight::Ships { planks, are_bare: false, .. }) = a.arena.silence_sight() {
        return theseus(a, &planks);
    }
    if std::env::var("PLAIN").is_ok() {
        return None;
    }
    if let Some(crate::arena::SilenceSight::Ships { ships, are_bare: true, .. }) = a.arena.silence_sight() {
        // Their keels, whichever is the nearer: from abeam.
        let (m, p) = (a.arena.middle_of_the_lair(), (a.arena.player().x, a.arena.player().y));
        let (at, _) = ships.into_iter().min_by(|x, y| far(x.0, p).total_cmp(&far(y.0, p)))?;
        return Some((at, [false, true], (at.0, at.1 + 64.0 * (m.1 - at.1).signum())));
    }
    let boss = a.arena.boss()?;
    let crate::boss::Mood::Fighting(crate::boss::Act::Kit(play)) = boss.mood else { return None };
    match boss.kind().name() {
        "THE OTHER ECHO" => other_echo(a, &play),
        "THE DOOR" => door(a, &play),
        "THE SILENCE" => silence(a, &play),
        "THE SPHINX" => sphinx(a, &play),
        "THE CANDLE" => candle(a, &play),
        "THE DEBRIS RING" => debris(a, &play),
        "THE MOSQUITO" => mosquito(a, &play),
        "THE CHORD" => chord(a, &play),
        "THE WASHING MACHINE" => washing(a, &play),
        _ => None,
    }
}

/// A point told from one, its front that way, as things are drawn: front downward.
fn from_there(at: Spot, front: f32, (x, y): Spot) -> Spot {
    let (sin, cos) = (front - std::f32::consts::FRAC_PI_2).sin_cos();
    (at.0 + x * cos - y * sin, at.1 + x * sin + y * cos)
}

/// Sings at nobody with both keys, goes across the room, and is there as it does the same.
fn other_echo(a: &Adventure, play: &Play) -> Option<Aim> {
    const HOLDS: usize = 500;
    // From where each bead is hit best, once its tail is unrolled; as it shakes its head.
    const OPEN: [Spot; 5] = [(52.0, 56.0), (56.0, 34.0), (74.0, -90.0), (-80.0, -42.0), (-70.0, -30.0)];
    const NEXT: [Spot; 5] = [(70.0, 50.0), (100.0, -16.0), (90.0, -35.0), (0.0, -100.0), (0.0, -90.0)];
    let arena = &a.arena;
    let gone = arena.boss()?.to_break().filter(|&i| arena.structures()[i].is_broken()).count().min(4);
    match play.aside() {
        Some(0) => return at_what_is_bare(a, |_| OPEN[gone], false),
        Some(_) => return at_what_is_bare(a, |_| NEXT[gone], false),
        None if play.step == 1 => return None,
        None => {}
    }
    let (m, p) = (arena.middle_of_the_lair(), (arena.player().x, arena.player().y));
    let both = |ago: usize| arena.done_ago(ago).is_some_and(|d| d.keys == BOTH);
    let late = if play.stage == 1 { 540 } else { 666 };
    // Where one sang long enough, lately, and it has not yet.
    let song = (0..late).find(|&ago| both(ago) && (ago..ago + 200).all(both));
    let (stand, aim) = ((m.0 - 60.0, m.1), (m.0 + 100.0, m.1));
    match song {
        Some(ago) if ago > 0 => {
            let there = if play.stage == 1 { (m.0, m.1 - 48.0) } else { (m.0 + 60.0, m.1) };
            let front = if play.stage == 1 { std::f32::consts::FRAC_PI_2 } else { std::f32::consts::PI };
            Some((there, [false; 2], arena.within_the_walls(from_there(there, front, OPEN[gone]), 8.0)))
        }
        _ => {
            let sung = (0..HOLDS).take_while(|&ago| both(ago)).count();
            Some((aim, if far(p, stand) < 14.0 && sung < HOLDS { BOTH } else { [false; 2] }, stand))
        }
    }
}

/// Sings to each lamp what it wants, goes through, and is behind it.
fn door(a: &Adventure, play: &Play) -> Option<Aim> {
    let arena = &a.arena;
    let (c, front, p) = (play.runs[0].at, play.swings, (arena.player().x, arena.player().y));
    match play.aside() {
        Some(0) => return at_what_is_bare(a, |k| [(-51.0, -92.0), (-31.0, -100.0), (40.0, -92.0)][k], false),
        Some(1) => return at_what_is_bare(a, |_| (0.0, 84.0), false),
        Some(_) => {
            let (sin, cos) = front.sin_cos();
            let (dx, dy) = (p.0 - c.0, p.1 - c.1);
            let (ahead, aside) = (dx * cos + dy * sin, dy * cos - dx * sin);
            let to = if aside.abs() < 9.0 || ahead < 14.0 { (0.0, -60.0) } else { (0.0, 44.0) };
            return Some((c, [false; 2], from_there(c, front, to)));
        }
        None if matches!(play.step, 1) || play.stage == 0 && play.step == 3 || play.stage == 1 && play.step == 5 => {
            return None;
        }
        None => {}
    }
    // Red, blue, green, violet.
    let wanted = [2, 3, 4][play.stage];
    let lamp = (0..wanted).find(|&n| play.each[n].what == 0)?;
    if lamp == 3 {
        let plate = arena.structures().iter().find(|s| s.exchange().is_some())?.center();
        let m = arena.middle_of_the_lair();
        let long = far(plate, m).max(1.0);
        let on = |by: f32| (plate.0 + by * (m.0 - plate.0) / long, plate.1 + by * (m.1 - plate.1) / long);
        return Some((plate, [false, true], on(50.0)));
    }
    let x = [-44.0, -11.0, 12.0][lamp];
    let at = from_there(c, front, (x, 20.0));
    let keys = [[false, true], [true, false], BOTH];
    let is_open = play.stage != 1 || lamp == 2 || arena.tick() < play.each[lamp].until;
    let fire = if is_open { keys[lamp] } else { keys[1 - lamp] };
    Some((at, fire, arena.within_the_walls(from_there(c, front, (0.6 * x, 100.0)), 10.0)))
}

/// Dries one heap as the floor turns slowly, and is there as it falls.
fn washing(a: &Adventure, play: &Play) -> Option<Aim> {
    let arena = &a.arena;
    let (c, p) = (arena.middle_of_the_lair(), (arena.player().x, arena.player().y));
    let side = if p.0 < c.0 { -1.0 } else { 1.0 };
    match play.aside() {
        Some(0) => return at_what_is_bare(a, |k| [(64.0, 60.0), (90.0, -14.0), (6.0, 84.0)][k], p.0 < c.0),
        Some(_) => return at_what_is_bare(a, |k| [(0.0, 84.0), (84.0, 0.0), (0.0, 84.0)][k], false),
        None => {}
    }
    // The one it began with, or the nearest.
    let heap = |n: usize| {
        let way = play.swings + n as f32 * std::f32::consts::TAU / 3.0;
        (c.0 + 72.0 * way.cos(), c.1 + 72.0 * way.sin())
    };
    if (0..3).any(|n| play.runs[n].to.0 >= 230.0) {
        return None;
    }
    let cost = |n: &usize| far(heap(*n), p) - 0.4 * play.runs[*n].to.0;
    let n = (0..3).min_by(|x, y| cost(x).total_cmp(&cost(y)))?;
    let at = heap(n);
    let from = (at.0 + 40.0 * side, at.1 + 6.0);
    (play.step != 2).then_some((at, [false, far(p, at) < 58.0], arena.within_the_walls(from, 8.0)))
}

/// The frog to sing to next, the lowest first: none once they all ring.
fn next_frog(a: &Adventure, play: &Play) -> Option<usize> {
    let boss = a.arena.boss()?;
    let parts: Vec<usize> = boss.to_break().collect();
    let is_left = |n: usize| !a.arena.structures()[parts[n]].is_broken();
    (0..4).rev().filter(|&n| is_left(n) && !(n == 3 && play.stage == 0)).find(|&n| play.each[n].what != 1)
}

/// From the pond, the lowest first; then at the throats, from the pond's side.
fn chord(a: &Adventure, play: &Play) -> Option<Aim> {
    const KEYS: [[bool; 2]; 4] = [[true, false], BOTH, [false, true], [false; 2]];
    let arena = &a.arena;
    let m = arena.middle_of_the_lair();
    let parts: Vec<usize> = arena.boss()?.to_break().collect();
    if play.aside() == Some(0) {
        let n = (0..3).rev().find(|&n| !arena.structures()[parts[n]].is_broken())?;
        let at = arena.structures()[parts[n]].center();
        let long = far(at, m).max(1.0);
        let from = (at.0 + 84.0 * (m.0 - at.0) / long, at.1 + 84.0 * (m.1 - at.1) / long);
        return Some((at, KEYS[n], from));
    }
    if play.step != 0 && play.step != 2 {
        return None;
    }
    let n = next_frog(a, play)?;
    Some((arena.structures()[parts[n]].center(), KEYS[n], m))
}

/// Whether the trick is to press the action key now.
pub(super) fn acts(a: &Adventure) -> bool {
    let Some(play) = play_of(a) else { return false };
    if std::env::var("PLAIN").is_ok() || a.arena.boss().is_none_or(|b| b.kind().name() != "THE CHORD") {
        return false;
    }
    let is_toads = play.aside().is_none() && next_frog(a, &play) == Some(3);
    is_toads && (a.arena.charge().is_some() || a.arena.well_in_reach().is_some())
}

/// Still, and quiet, until it sits; then quick.
fn mosquito(a: &Adventure, play: &Play) -> Option<Aim> {
    let arena = &a.arena;
    let at = play.runs[0].at;
    let p = (arena.player().x, arena.player().y);
    let keys = if play.stage == 2 { [false, true] } else { [true, false] };
    // From where one is, or a little nearer.
    let near = if far(p, at) > 70.0 { arena.within_the_walls((at.0, at.1 + 60.0), 10.0) } else { p };
    match (play.aside(), play.step) {
        // Half a second to see that it sat down.
        (Some(3), _) => {
            let sat = arena.tick().saturating_sub(play.from) > 90 + 60;
            Some((at, if sat { keys } else { [false; 2] }, p))
        }
        (Some(_), _) => Some((at, keys, near)),
        (None, 1 | 3) => None,
        (None, _) => Some((at, [false; 2], p)),
    }
}

/// Waits by a wreck until one of its own color comes up on the other ring, and breaks it then.
fn debris(a: &Adventure, play: &Play) -> Option<Aim> {
    use std::f32::consts::TAU;
    let arena = &a.arena;
    let (c, p) = (arena.middle_of_the_lair(), (arena.player().x, arena.player().y));
    match play.aside() {
        Some(0) => return at_what_is_bare(a, |k| [(-92.0, 0.0), (96.0, -14.0), (0.0, 92.0)][k], false),
        Some(_) => return at_what_is_bare(a, |_| (0.0, 88.0), false),
        None if a.arena.strikes().is_empty() => {}
        None => return None,
    }
    let whole = |n: usize| play.each[n].what == 0;
    let color = |n: usize| [0usize, 1, 2, 0, 1, 2, 0, 1][n];
    let outer = |n: usize| play.swings + n as f32 * TAU / 5.0;
    let inner = |n: usize| play.prey.0 + (n - 5) as f32 * TAU / 3.0;
    // How fast the inner ring gains on the outer one; in how many ticks they meet.
    let gains = play.way as f32 * 0.0075 - 0.004;
    let meet = |a: usize, b: usize| {
        let off = outer(a) - inner(b);
        if gains > 0.0 { off.rem_euclid(TAU) / gains } else { (-off).rem_euclid(TAU) / -gains }
    };
    let me = (p.1 - c.1).atan2(p.0 - c.0);
    let all = (0..5usize).flat_map(|a| (5..8usize).map(move |b| (a, b)));
    let there = all.filter(|&(a, b)| color(a) == color(b) && whole(a) && whole(b)).filter_map(|(a, b)| {
        let ticks = meet(a, b);
        // Where the outer one is then, and whether one gets there.
        let way = outer(a) + 0.004 * ticks;
        let off = (way - me + TAU / 2.0).rem_euclid(TAU) - TAU / 2.0;
        (ticks > 70.0 + 130.0 * off.abs() / 0.9).then_some((ticks, a, way))
    });
    let (ticks, n, way) = there.min_by(|x, y| x.0.total_cmp(&y.0))?;
    let at = (c.0 + 90.0 * outer(n).cos(), c.1 + 90.0 * outer(n).sin());
    let from = (c.0 + 128.0 * way.cos(), c.1 + 128.0 * way.sin());
    let keys = [[true, false], BOTH, [false, true]][color(n)];
    Some((at, if ticks < 165.0 { keys } else { [false; 2] }, arena.within_the_walls(from, 8.0)))
}

/// Blows from the other side of the notch, a little aslant if there is a wind; in line with it once it lies.
fn candle(a: &Adventure, play: &Play) -> Option<Aim> {
    use std::f32::consts::PI;
    let arena = &a.arena;
    let (c, p) = (arena.middle_of_the_lair(), (arena.player().x, arena.player().y));
    let red = [false, true];
    if play.stage < 2 {
        let wind = match play.stage {
            1 if (arena.tick() / 1440).is_multiple_of(2) => 0.8,
            1 => -0.8,
            _ => 0.0,
        };
        let wick = (c.0, c.1 - if play.stage == 0 { 12.0 } else { 5.0 });
        let from = play.swings + PI - wind;
        let to = (wick.0 + 100.0 * from.cos(), wick.1 + 100.0 * from.sin());
        return Some((wick, if far(p, to) < 24.0 { red } else { [false; 2] }, to));
    }
    let end = |by: f32| (c.0 + by * play.swings.cos(), c.1 + by * play.swings.sin());
    let by = if far(end(110.0), p) < far(end(-110.0), p) { 1.0 } else { -1.0 };
    let to = end(118.0 * by);
    Some((end(53.0 * by), if far(p, to) < 24.0 { red } else { [false; 2] }, to))
}

/// Goes and stands on the right answer; then before her.
fn sphinx(a: &Adventure, play: &Play) -> Option<Aim> {
    match (play.aside(), play.step) {
        (Some(0), _) => return at_what_is_bare(a, |k| [(-90.0, 14.0), (92.0, 20.0), (0.0, 96.0)][k], false),
        (Some(1), _) => return at_what_is_bare(a, |k| [(-20.0, 92.0), (72.0, 60.0), (0.0, 92.0)][k], false),
        _ => {}
    }
    let asks = play.aside().is_none() && if play.stage == 0 { play.step == 1 } else { play.step % 4 == 1 };
    // Three seconds to think it over.
    if !asks || a.arena.tick() < play.from + 540 {
        return None;
    }
    let at = crate::boss::kit::answer_of_the_sphinx(play);
    Some((play.runs[0].at, [false; 2], at))
}

/// At the plank that is the nearest to come off, on the side of the room; at the one that flies, but for who does
/// not know.
fn theseus(a: &Adventure, planks: &[crate::arena::Plank]) -> Option<Aim> {
    let arena = &a.arena;
    let (m, p) = (arena.middle_of_the_lair(), (arena.player().x, arena.player().y));
    let keys = |color: f32| match color {
        c if c == SHOT_LEVELS[0] => [true, false],
        c if c == SHOT_LEVELS[1] => BOTH,
        _ => [false, true],
    };
    let knows = std::env::var("PLAIN").is_err();
    if let Some(f) = planks.iter().find(|q| q.flies).filter(|_| knows) {
        return Some((f.at, keys(f.color), p));
    }
    let to_room = |q: &&crate::arena::Plank| {
        let inward = if q.at.1 < m.1 { 1.0 } else { -1.0 };
        !q.flies && (q.at.1 - m.1) * -inward < arena.size_of_the_lair().1 * 0.5 - 40.0
    };
    let cost = |q: &&crate::arena::Plank| far(q.at, p) - 200.0 * q.hurt;
    let q = planks.iter().filter(to_room).min_by(|x, y| cost(x).total_cmp(&cost(y)))?;
    let inward = if q.at.1 < m.1 { 1.0 } else { -1.0 };
    Some((q.at, keys(q.color), (q.at.0, q.at.1 + 76.0 * inward)))
}

/// Answers itself, heart after heart; parted, is at both ends of the room; then holds both keys.
fn silence(a: &Adventure, play: &Play) -> Option<Aim> {
    let arena = &a.arena;
    let (small, big) = ([true, false], [false, true]);
    let crate::arena::SilenceSight::Dark { middle: m, hearts, .. } = arena.silence_sight()? else { return None };
    let on = |(x, y): Spot| (m.0 + x, m.1 + y);
    match play.aside() {
        Some(3) => return Some((m, BOTH, on((0.0, 60.0)))),
        Some(0) | None => {}
        Some(_) => return None,
    }
    let p = (arena.player().x, arena.player().y);
    let n = (0..4).find(|&n| !hearts[n].is_lit)?;
    let at = hearts[n].at;
    if play.stage == 2 {
        return Some(match n {
            0 | 1 => (hearts[0].at, BOTH, on((-94.0, -62.0))),
            2 => (at, BOTH, on((0.0, 34.0))),
            _ => (on((400.0, 0.0)), big, on((140.0, 0.0))),
        });
    }
    // The hush that heart lies in.
    let open = arena.hushes().find(|h| h.is_the_dark && crate::structure::holds(h.at, at)).map(|h| h.open.map(|o| o.0));
    let stand = on((0.0, -10.0));
    // Shut, it wants the other voice first; the last word of one answer is the first of the next.
    let is_shut = open == Some(None);
    Some(match n {
        0 => (at, if is_shut { big } else { small }, stand),
        1 => (at, if is_shut { small } else { big }, stand),
        2 => (at, BOTH, on((-40.0, 40.0))),
        _ => {
            let there = on((146.0, 0.0));
            (on((400.0, 0.0)), if far(p, there) < 30.0 { big } else { [false; 2] }, there)
        }
    })
}
