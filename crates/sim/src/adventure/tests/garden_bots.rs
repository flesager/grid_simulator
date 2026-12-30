// SPDX-License-Identifier: GPL-3.0-or-later
//! What someone who knows the trick of each boss of the Borrowed Garden does, for the simple players of
//! the trial: `PLAIN=1` has them only fire at what is bare.

// At what is green from a little farther than at the rest: from close by, the two voices are not one yet.
use super::storm_bots::{Aim, Spot, far};
use super::wood_bots::at_what_is_bare;
use super::*;
use crate::boss::kit::Play;

const BLUE: [bool; 2] = [true, false];
const BOTH: [bool; 2] = [true, true];
const RED: [bool; 2] = [false, true];

/// Whether this player means to be robbed.
pub(super) fn is_robbed_on_purpose(a: &Adventure) -> bool {
    let is_she = a.arena.boss().is_some_and(|b| b.kind().name() == "THE MAGPIE");
    is_she && std::env::var("PLAIN").is_err()
}

/// The trick, if this boss has one and now is the time for it.
pub(super) fn trick(a: &Adventure) -> Option<Aim> {
    if std::env::var("PLAIN").is_ok() {
        return None;
    }
    let boss = a.arena.boss()?;
    let crate::boss::Mood::Fighting(crate::boss::Act::Kit(play)) = boss.mood else { return None };
    match boss.kind().name() {
        "THE CHAMELEON" => chameleon(a, &play),
        "THE HIVE" => hive(a, &play),
        "THE WOLF IN SHEEP'S CLOTHING" => wolf(a, &play),
        "THE PIED PIPER" => piper(a, &play),
        "THE MAGPIE" => magpie(a, &play),
        "THE TWO DYERS" => dyers(a, &play),
        "VERTUMNUS" => vertumnus(a, &play),
        "THE STRANGLER FIG" => fig(a, &play),
        "THE BOWERBIRD" => bowerbird(a, &play),
        "THE TEAKETTLE" => teakettle(a, &play),
        _ => None,
    }
}

/// From where one sings to a tree there: that far from its middle, on this side of it, in the room.
fn before_a_tree(a: &Adventure, tree: Spot, by: f32) -> Spot {
    let p = (a.arena.player().x, a.arena.player().y);
    let toward = (p.1 - tree.1).atan2(p.0 - tree.0);
    let places = [0.0, 0.4, -0.4, 0.8, -0.8, 1.2, -1.2, 1.6, -1.6, 2.2, -2.2, 3.0];
    let on = |off: f32| (tree.0 + by * (toward + off).cos(), tree.1 + by * (toward + off).sin());
    let mut places = places.into_iter().map(on);
    places.find(|q| a.arena.fits(q.0, q.1) && a.arena.is_in_the_room(*q)).unwrap_or(p)
}

/// Another color at its tree, or at the next one once it is quick; then at it, on its back.
fn chameleon(a: &Adventure, play: &Play) -> Option<Aim> {
    let arena = &a.arena;
    match play.aside() {
        Some(0) => return at_what_is_bare(a, |k| [(0.0, 84.0), (82.0, -14.0), (62.0, 4.0)][k], false),
        Some(1) => return at_what_is_bare(a, |_| (0.0, 78.0), false),
        _ => {}
    }
    let (trees, k) = (arena.lair_trees(), play.stage);
    let n = play.notes[0] as usize;
    let far_from = |m: usize| far(trees[m].at, trees[n].at);
    // Where it goes next.
    let next = (0..trees.len()).filter(|&m| m != n).min_by(|&x, &y| far_from(x).total_cmp(&far_from(y)))?;
    let tree = trees[if k == 2 { next } else { n }];
    if tree.is_taught {
        return None;
    }
    let from = before_a_tree(a, tree.at, 62.0);
    let p = (arena.player().x, arena.player().y);
    Some((
        tree.at,
        if far(p, from) > 16.0 {
            [false; 2]
        } else if k == 0 {
            BOTH
        } else {
            BLUE
        },
        from,
    ))
}

/// A point told from that of a body, its front down.
fn from_its_point(a: &Adventure, (x, y): Spot) -> Spot {
    let (c, turned) = (a.arena.point_of(0), a.arena.front_of(0) - std::f32::consts::FRAC_PI_2);
    let (sin, cos) = turned.sin_cos();
    (c.0 + x * cos - y * sin, c.1 + x * sin + y * cos)
}

/// Down the hole, with the small voice: before it, or behind the tree that has the color of what is there.
fn hive(a: &Adventure, play: &Play) -> Option<Aim> {
    if play.aside().is_some() {
        return None;
    }
    let from = [(0.0, 100.0), (-50.0, 150.0), (50.0, 150.0)][play.stage];
    let p = (a.arena.player().x, a.arena.player().y);
    let from = from_its_point(a, from);
    Some((from_its_point(a, (0.0, 20.0)), [far(p, from) < 12.0, false], from))
}

/// The nearest one, by its number; between two as near, always the same.
fn nearest_tree(a: &Adventure) -> usize {
    let (trees, p) = (a.arena.lair_trees(), (a.arena.player().x, a.arena.player().y));
    let cost = |n: &usize| far(trees[*n].at, p) + 24.0 * *n as f32;
    (0..trees.len()).min_by(|x, y| cost(x).total_cmp(&cost(y))).expect("some trees")
}

/// With these keys at that tree, from near enough.
fn sing_at(a: &Adventure, tree: Spot, keys: [bool; 2]) -> Aim {
    let from = before_a_tree(a, tree, 62.0);
    let p = (a.arena.player().x, a.arena.player().y);
    (tree, if far(p, from) > 16.0 { [false; 2] } else { keys }, from)
}

/// The nearest tree blue; then behind him.
fn bowerbird(a: &Adventure, play: &Play) -> Option<Aim> {
    let arena = &a.arena;
    let trees = arena.lair_trees();
    match play.aside() {
        Some(0) => return at_what_is_bare(a, |k| [(-22.0, -72.0), (46.0, -84.0), (0.0, -78.0)][k], false),
        Some(1) => return at_what_is_bare(a, |_| (0.0, -78.0), false),
        Some(_) => {
            // Where one will be behind him.
            let tree = trees[play.notes[0] as usize].at;
            return Some((tree, [false; 2], arena.out_of_a_tree(tree, 132.0)));
        }
        None => {}
    }
    Some(sing_at(a, trees[nearest_tree(a)].at, BLUE))
}

/// Its next tree red, before it comes out of it.
fn teakettle(a: &Adventure, play: &Play) -> Option<Aim> {
    match play.aside() {
        Some(0) => return at_what_is_bare(a, |k| [(0.0, 78.0), (-86.0, 26.0), (66.0, 26.0)][k], false),
        Some(1) => return at_what_is_bare(a, |_| (0.0, 78.0), false),
        _ => {}
    }
    let trees = a.arena.lair_trees();
    let n = if play.step == 0 || play.aside().is_some() { play.notes[0] } else { (play.notes[0] + 1) % 4 };
    let tree = trees[n as usize];
    // Then one waits for it, where it will come out.
    let waits = a.arena.out_of_a_tree(tree.at, 136.0);
    Some(if tree.is_taught { (tree.at, [false; 2], waits) } else { sing_at(a, tree.at, RED) })
}

/// At the one whose bleat was broad, once he bleated; then at him.
fn wolf(a: &Adventure, play: &Play) -> Option<Aim> {
    match play.aside() {
        Some(0) => return at_what_is_bare(a, |k| [(-68.0, 14.0), (88.0, 6.0), (0.0, 78.0)][k], false),
        Some(1) => return at_what_is_bare(a, |_| (0.0, 78.0), false),
        _ => {}
    }
    let heard = play.each[0].from > play.from && a.arena.tick() > play.each[0].from + 45;
    let p = (a.arena.player().x, a.arena.player().y);
    let c = play.runs[0].at;
    (play.step < 100 && heard).then(|| (c, BLUE, if far(p, c) > 110.0 { c } else { p }))
}

/// A tree another color, then behind it, seen from him.
fn piper(a: &Adventure, play: &Play) -> Option<Aim> {
    let arena = &a.arena;
    match play.aside() {
        Some(0) => return at_what_is_bare(a, |k| [(-68.0, 14.0), (88.0, 6.0), (0.0, 78.0)][k], false),
        Some(1) => return at_what_is_bare(a, |_| (0.0, 78.0), false),
        _ => {}
    }
    let (trees, c) = (arena.lair_trees(), play.runs[0].at);
    let green = SHOT_LEVELS[1];
    if let Some(t) = trees.iter().find(|t| t.is_taught && t.color == green) {
        // Behind it, as near as it goes.
        let long = far(t.at, c).max(1.0);
        let behind = (t.at.0 + 34.0 * (t.at.0 - c.0) / long, t.at.1 + 34.0 * (t.at.1 - c.1) / long);
        let behind = arena.within_the_walls(behind, 6.0);
        return Some((c, [false; 2], behind));
    }
    Some(sing_at(a, trees[nearest_tree(a)].at, BOTH))
}

/// Red from behind the arbour, at the middle knot; then at the figs.
fn fig(a: &Adventure, play: &Play) -> Option<Aim> {
    match play.aside() {
        Some(0) => return at_what_is_bare(a, |k| [(-60.0, 84.0), (62.0, 84.0), (0.0, 98.0)][k], false),
        Some(1) => return at_what_is_bare(a, |k| [(-34.0, 100.0), (34.0, 100.0), (-34.0, 100.0)][k], false),
        _ => {}
    }
    let from = from_its_point(a, (if play.stage == 2 { 10.0 } else { 0.0 }, 166.0));
    let p = (a.arena.player().x, a.arena.player().y);
    Some((from_its_point(a, (0.0, 54.0)), if far(p, from) < 12.0 { RED } else { [false; 2] }, from))
}

/// Lets her have the small voice, and sings its color with the big one, through what is blue; then at her.
fn magpie(a: &Adventure, play: &Play) -> Option<Aim> {
    let arena = &a.arena;
    let (trees, c) = (arena.lair_trees(), play.runs[0].at);
    let p = (arena.player().x, arena.player().y);
    let blue = SHOT_LEVELS[0];
    let tree = if play.stage == 0 { trees[0] } else { trees[2] };
    match play.aside() {
        Some(0) => return at_what_is_bare(a, |k| [(-70.0, 8.0), (90.0, 0.0), (0.0, 84.0)][k], false),
        Some(1) => return at_what_is_bare(a, |_| (0.0, 84.0), false),
        // Behind the blue tree, seen from her beak.
        Some(_) => {
            let bead = (c.0 + 36.0 * play.swings.cos(), c.1 + 36.0 * play.swings.sin());
            let long = far(tree.at, bead).max(1.0);
            let by =
                |d: f32| (tree.at.0 + d * (tree.at.0 - bead.0) / long, tree.at.1 + d * (tree.at.1 - bead.1) / long);
            let behind = arena.within_the_walls(by(40.0), 6.0);
            return Some((bead, [false, far(p, behind) < 14.0], behind));
        }
        None => {}
    }
    if tree.color != blue {
        return Some(sing_at(a, tree.at, BLUE));
    }
    // The small one last; then where she comes.
    let robbed = play.step % 2 == 1 && play.runs[0].to != c;
    Some((c, [!robbed || !arena.is_a_key_down(), false], p))
}

/// Blue at a tree of the red one, or red at one of the other; then beside the two of them.
fn dyers(a: &Adventure, play: &Play) -> Option<Aim> {
    let arena = &a.arena;
    let part = |i: &usize| !arena.structures()[*i].is_broken() && !arena.is_sheltered(*i);
    match play.aside() {
        Some(0) => {
            // What hangs out above, or below; from there.
            let i = arena.boss()?.to_break().find(part)?;
            let (at, y) = (arena.structures()[i].center(), play.aimed.1);
            let color = arena.structures()[i].color()?;
            let far = if color == SHOT_LEVELS[1] { 84.0 } else { 62.0 };
            let to = (at.0, at.1 + if at.1 < y { -far } else { far });
            let to = arena.within_the_walls(to, 8.0);
            return Some((at, [color != SHOT_LEVELS[2], color != SHOT_LEVELS[0]], to));
        }
        Some(1) => return at_what_is_bare(a, |_| (0.0, 80.0), false),
        Some(3) => return Some((play.aimed, [false; 2], (play.aimed.0, arena.middle_of_the_lair().1 + 76.0))),
        Some(_) => return None,
        None => {}
    }
    let trees = arena.lair_trees();
    let p = (arena.player().x, arena.player().y);
    if play.stage == 2 {
        return Some(sing_at(a, trees[4].at, BLUE));
    }
    let tree = trees[..2].iter().min_by(|x, y| far(x.at, p).total_cmp(&(far(y.at, p) + 20.0)))?;
    Some(sing_at(a, tree.at, BLUE))
}

/// Two trees running in another color than his; then at all his masks.
fn vertumnus(a: &Adventure, play: &Play) -> Option<Aim> {
    let arena = &a.arena;
    let on_foot = play.stage == 2;
    match play.aside() {
        Some(0 | 2) if on_foot => {
            let i = arena.boss()?.to_break().last()?;
            let (at, way) = (arena.structures()[i].center(), play.prey.0);
            return Some((at, BOTH, (at.0 + 84.0 * way.cos(), at.1 + 84.0 * way.sin())));
        }
        Some(0 | 2) => return at_what_is_bare(a, |k| [(-40.0, 100.0), (44.0, 118.0), (0.0, 104.0)][k], false),
        Some(_) => return None,
        None => {}
    }
    let trees = arena.lair_trees();
    let p = (arena.player().x, arena.player().y);
    let wants = SHOT_LEVELS[if on_foot { 2 } else { play.notes[0] as usize }];
    // The lowest one, then the nearer of the two others.
    let left = trees[..3].iter().filter(|t| !(t.is_taught && t.color != wants));
    let tree = left.min_by(|x, y| (far(x.at, p)).total_cmp(&far(y.at, p)))?;
    Some(sing_at(a, tree.at, if wants == SHOT_LEVELS[1] { BLUE } else { BOTH }))
}
