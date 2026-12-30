// SPDX-License-Identifier: GPL-3.0-or-later
//! The leaves of the Borrowed Garden, under all that moves: a kind of leaf for each color, that nobody mixes
//! up without it; ragged and turned every way on a tree that learns, in rows behind a hard line on a clipped
//! one; new leaves come one by one as it learns. A tag tells the color again, by the sign it has everywhere.

use super::sprite::Sprite;
use super::things::DARK;
use crate::colors::shot_color;
use crate::shapes::{Part, Point, Shape, View, is_near, stroke};
use sim::arena::{Arena, LeavesKind, LeavesLook};
use sim::structure::{Rect, middle};
use sim::tuning::{SHOT_LEVELS, YELLOW};
use std::f32::consts::FRAC_PI_2;
use std::sync::LazyLock;

/// One leaf of a color: upright, aslant, for a thin hedge, small.
struct Kind {
    upright: Sprite,
    aslant: Sprite,
    thin: Sprite,
    small: Sprite,
    tag: Sprite,
    tub: Sprite,
}

macro_rules! kind {
    ($leaf:literal, $color:literal) => {
        LazyLock::new(|| Kind {
            upright: read!(concat!("leaf-", $leaf)),
            aslant: read!(concat!("leaf-", $leaf, "-aslant")),
            thin: read!(concat!("leaf-", $leaf, "-thin")),
            small: read!(concat!("leaf-", $leaf, "-small")),
            tag: read!(concat!("tag-", $color)),
            tub: read!(concat!("tub-", $color)),
        })
    };
}
macro_rules! read {
    ($file:expr) => {
        Sprite::read(include_str!(concat!("../../../../art/garden/", $file, ".txt")))
    };
}
static NEEDLES: LazyLock<Kind> = kind!("needles", "blue");
static OVALS: LazyLock<Kind> = kind!("ovals", "green");
static FANS: LazyLock<Kind> = kind!("fans", "yellow");
static HANDS: LazyLock<Kind> = kind!("hands", "red");
static CRICKET: LazyLock<Sprite> = LazyLock::new(|| read!("cricket"));
static CRICKET_SINGS: LazyLock<Sprite> = LazyLock::new(|| read!("cricket-sings"));

/// The leaves of a loose tree in the order they are laid: the middle of each, from that of the tree, its
/// quarter turns and whether it is the one aslant.
static SLOTS: LazyLock<Vec<(Point, u8, bool)>> = LazyLock::new(|| {
    let lines = include_str!("../../../../art/garden/slots.txt").lines().filter(|l| !l.starts_with(';'));
    let read = |line: &str| {
        let n: Vec<f32> = line.split_whitespace().map(|w| w.parse().expect("a number")).collect();
        ((n[0] + 6.0 - WIDE / 2.0, n[1] + 6.0 - WIDE / 2.0), n[2] as u8, n[3] > 0.0)
    };
    lines.filter(|l| !l.trim().is_empty()).map(read).collect()
});
/// How wide a loose tree is as it is drawn, in cells: its leaves hang over its edge.
const WIDE: f32 = 54.0;
/// A slot, in cells.
const SLOT: f32 = 12.0;

/// How strong they are next to all that is played with, and the shade under them.
const LIGHT: f32 = 0.6;
const RIB: f32 = 0.68;
const SHADE: f32 = 0.26;
const CARD: [u8; 4] = [228, 228, 234, 220];
const INK: [u8; 4] = [24, 24, 32, 255];
const WOOD: [u8; 4] = [176, 160, 140, 220];

fn kind_of(color: f32) -> &'static Kind {
    match color {
        c if c == SHOT_LEVELS[0] => &NEEDLES,
        c if c == SHOT_LEVELS[1] => &OVALS,
        c if c == YELLOW => &FANS,
        _ => &HANDS,
    }
}

/// The color of a letter of a drawing of the garden, for leaves of that color.
fn paint(color: f32) -> impl Fn(char) -> Option<[u8; 4]> + Copy {
    let [r, g, b, _] = shot_color(color);
    let leaf = move |share: f32| {
        let of = |v: u8| (v as f32 * share * LIGHT) as u8;
        Some([of(r), of(g), of(b), 255])
    };
    move |letter| match letter {
        '*' => leaf(1.0),
        '+' => leaf(RIB),
        '-' => leaf(SHADE),
        '#' => Some(CARD),
        '=' => Some(WOOD),
        'o' => Some(INK),
        _ => None,
    }
}

fn block((x0, y0): Point, (x1, y1): Point, color: [u8; 4]) -> Part {
    Part { shape: Shape::Fan(vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]), color }
}

fn as_floats((x0, y0, x1, y1): Rect) -> (Point, Point) {
    ((x0 as f32, y0 as f32), (x1 as f32, y1 as f32))
}

/// All the trees and hedges near the view, and the crickets.
pub(super) fn leaves(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    let ship = (arena.player().x, arena.player().y);
    for tree in arena.trees() {
        let (x0, y0, x1, y1) = tree.at;
        let corners = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)].map(|(x, y)| (x as f32, y as f32));
        if corners.into_iter().chain([middle(tree.at)]).any(|c| is_near(view, c)) {
            match tree.kind {
                LeavesKind::Clipped => clipped(&tree, parts),
                LeavesKind::Loose => loose(&tree, ship, arena.tick(), parts),
                LeavesKind::Tub => tub(&tree, parts),
            }
        }
    }
    for (at, near) in arena.crickets().filter(|(at, _)| is_near(view, *at)) {
        // Its wings are up as it sings, and a moment before.
        let sings = !(0.12..0.97).contains(&near);
        (if sings { &CRICKET_SINGS } else { &CRICKET }).lay(at, FRAC_PI_2, paint(SHOT_LEVELS[0]), parts);
    }
}

/// In rows, all upright, cut at its edge, with a hard line round it: its line and its shade alone, once it
/// is pecked bare.
fn clipped(tree: &LeavesLook, parts: &mut Vec<Part>) {
    let ((x0, y0), (x1, y1)) = as_floats(tree.at);
    let color = paint(tree.color);
    let kind = kind_of(tree.color);
    parts.push(block((x0, y0), (x1, y1), color('-').expect("a shade")));
    if !tree.is_bare {
        let (wide, high) = (x1 - x0, y1 - y0);
        let thin = wide.min(high) < SLOT;
        let (columns, rows) = ((wide / SLOT).ceil() as usize, (high / SLOT).ceil() as usize);
        for (i, j) in (0..rows).flat_map(|j| (0..columns).map(move |i| (i, j))) {
            // The last ones are drawn a little back, over those before, rather than cut.
            let on = |k: usize, long: f32| (k as f32 * SLOT + SLOT / 2.0).min((long - SLOT / 2.0).max(long / 2.0));
            let at = (x0 + on(i, wide), y0 + on(j, high));
            if thin {
                let way = if wide >= high { FRAC_PI_2 } else { 0.0 };
                kind.thin.lay(at, way, color, parts);
            } else {
                kind.upright.lay(at, FRAC_PI_2, color, parts);
            }
        }
    }
    let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
    let line = color('*').expect("a leaf");
    parts.extend((0..4).map(|k| stroke(corners[k], corners[(k + 1) % 4], 0.6, line)));
    if !tree.is_bare {
        kind.tag.lay(middle(tree.at), FRAC_PI_2, color, parts);
    }
}

/// A ragged round, its leaves turned every way; the new ones come from the side one sings from.
fn loose(tree: &LeavesLook, ship: Point, tick: u64, parts: &mut Vec<Part>) {
    if tree.is_bare {
        return;
    }
    let ((x0, y0), (x1, y1)) = as_floats(tree.at);
    let (c, (wide, high)) = (middle(tree.at), (x1 - x0, y1 - y0));
    let (now, kind) = (paint(tree.color), kind_of(tree.color));
    // As it is drawn for eight blocks a side; wider ones are stretched, leaf by leaf.
    let (sx, sy) = ((wide + 6.0) / WIDE, (high + 6.0) / WIDE);
    let shade = now('-').expect("a shade");
    let round: Vec<Point> = (0..20)
        .map(|k| {
            let angle = k as f32 * std::f32::consts::TAU / 20.0;
            (c.0 + 0.5 * wide * angle.cos(), c.1 + 0.5 * high * angle.sin())
        })
        .collect();
    parts.push(Part { shape: Shape::Fan(round), color: shade });
    let slots: Vec<(Point, u8, bool)> =
        SLOTS.iter().map(|&((x, y), t, a)| ((c.0 + sx * x, c.1 + sy * y), t, a)).collect();
    // Half of them at most: then all of them turn at once.
    let new = tree.learns.map(|(color, share)| (color, (share.min(1.0) * 12.0) as usize));
    let mut nearest: Vec<usize> = (0..slots.len()).collect();
    let far = |k: usize| (slots[k].0.0 - ship.0).hypot(slots[k].0.1 - ship.1);
    nearest.sort_by(|&a, &b| far(a).total_cmp(&far(b)));
    let has_turned = |k: usize| new.filter(|(_, count)| nearest[..*count].contains(&k)).map(|n| n.0);
    let lay = |at: Point, turns: u8, aslant: bool, color: f32, parts: &mut Vec<Part>| {
        let kind = kind_of(color);
        let leaf = if aslant { &kind.aslant } else { &kind.upright };
        leaf.lay(at, FRAC_PI_2 + turns as f32 * FRAC_PI_2, paint(color), parts);
    };
    for (k, &(at, turns, aslant)) in slots.iter().enumerate() {
        lay(at, turns, aslant, has_turned(k).unwrap_or(tree.color), parts);
    }
    // One that falls, slowly, and lies there a while: only a loose one does.
    let falls = ((tick + 97 * tree.at.0 as u64) % 900) as f32 / 900.0;
    let side = if (tick / 900 + tree.at.1 as u64).is_multiple_of(2) { 1.0 } else { -1.0 };
    let at =
        (c.0 + side * (0.5 * wide + 5.0 + 3.0 * (9.0 * falls).sin()), c.1 + 0.5 * high * (1.3 * falls - 0.4).min(0.7));
    kind.small.lay(at, FRAC_PI_2 + 6.0 * falls, now, parts);
    kind.tag.lay(c, FRAC_PI_2, now, parts);
}

/// An orange tree in its tub: a small round crown, the box in the middle of it.
fn tub(tree: &LeavesLook, parts: &mut Vec<Part>) {
    let (c, color, kind) = (middle(tree.at), paint(tree.color), kind_of(tree.color));
    if !tree.is_bare {
        let half = 0.5 * (tree.at.2 - tree.at.0) as f32;
        parts.push(Part { shape: Shape::Disc(c, half - 1.0), color: color('-').expect("a shade") });
        for k in 0..8 {
            let angle = k as f32 * FRAC_PI_2 / 2.0;
            let at = (c.0 + (half - 3.5) * angle.cos(), c.1 + (half - 3.5) * angle.sin());
            kind.small.lay(at, angle, color, parts);
        }
        kind.tub.lay(c, FRAC_PI_2, color, parts);
    } else {
        parts.push(block((c.0 - 6.0, c.1 - 6.0), (c.0 + 6.0, c.1 + 6.0), WOOD));
        parts.push(block((c.0 - 4.5, c.1 - 4.5), (c.0 + 4.5, c.1 + 4.5), DARK));
    }
}
