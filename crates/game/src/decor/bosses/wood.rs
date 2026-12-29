// SPDX-License-Identifier: GPL-3.0-or-later
//! What is drawn of the bosses of the Unseen Wood besides themselves: all of it over the night, for one
//! always sees who can hurt. In dashes, what is not there.

use crate::decor::sprite::Sprite;
use crate::hud::PLAYER;
use crate::shapes::{Part, Point, Shape, arc, stroke};
use sim::arena::{Arena, WoodSight, Zone};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::LazyLock;

macro_rules! sprites {
    ($($name:ident $file:literal;)*) => {
        $(static $name: LazyLock<Sprite> = LazyLock::new(|| {
            Sprite::read(include_str!(concat!("../../../../../art/monsters/", $file, ".txt")))
        });)*
    };
}
sprites! {
    PINE_UP "boss-fallen-tree/shape-pine-up";
    PINE_LEANS "boss-fallen-tree/shape-pine-leans";
    PINE_UNHEARD "boss-fallen-tree/shape-pine-unheard";
    PINE "boss-fallen-tree/shape-pine";
    GONE "boss-huldra/shape-gone";
    GONE_BACK "boss-huldra/shape-gone-back";
    BELL "boss-huldra/shape-bell";
    HOOF "boss-huldra/shape-hoof";
    MARMOT "boss-dahu/shape-marmot";
    HOLE "boss-star-nosed-mole/shape-hole";
    RIDGE "boss-star-nosed-mole/shape-ridge";
    RIDGE_HIGH "boss-star-nosed-mole/shape-ridge-high";
    MARK "boss-firefly/shape-mark";
    THROWN_PINE "boss-leshy/shape-pine";
}

const EDGE: [u8; 4] = [206, 206, 194, 255];
const BARK: [u8; 4] = [74, 66, 62, 255];
const EARTH: [u8; 4] = [150, 134, 116, 255];
/// What lies there and stops nobody: faint, with no edge.
const BROKEN: [u8; 4] = [120, 106, 92, 90];
const HOLLOW: [u8; 4] = [10, 9, 12, 255];
/// The marks on the back of the Firefly, from her point as she is drawn.
const MARKS: [Point; 4] = [(0.0, 13.0), (0.0, 4.0), (0.0, -5.0), (0.0, -14.0)];
/// How long a length of ridge is.
const LENGTH: f32 = 24.0;

fn pale(alpha: f32) -> [u8; 4] {
    [EDGE[0], EDGE[1], EDGE[2], (255.0 * alpha.clamp(0.0, 1.0)) as u8]
}

/// Two colors: one for the edges, one for what is between.
fn two(edge: [u8; 4], fill: [u8; 4]) -> impl Fn(char) -> Option<[u8; 4]> {
    move |letter| match letter {
        '#' => Some(edge),
        'o' => Some(fill),
        _ => None,
    }
}

fn on(at: Point, front: f32, (x, y): Point) -> Point {
    let (sin, cos) = (front - FRAC_PI_2).sin_cos();
    (at.0 + x * cos - y * sin, at.1 + x * sin + y * cos)
}

/// Under the boss, over the ground.
pub(crate) fn beneath(arena: &Arena) -> Vec<Part> {
    let mut parts = Vec::new();
    match arena.wood_sight() {
        Some(WoodSight::Pine { way, falls: Some(falls), heard }) => {
            let Some((at, _)) = arena.boss_body(0) else { return parts };
            match falls {
                _ if heard => {
                    PINE.lay(at, way, two(EDGE, BARK), &mut parts);
                }
                f if f >= 1.0 => {
                    PINE_UNHEARD.lay(at, way, two(pale(0.9), pale(0.12)), &mut parts);
                    leaves(at, way, arena.tick(), &mut parts);
                }
                f if f > 0.3 => PINE_LEANS.lay(at, way, two(pale(0.8), pale(0.2)), &mut parts),
                _ => {}
            }
        }
        Some(WoodSight::Ridge { holes, at, bumped }) => ridge(holes, at, bumped, &mut parts),
        Some(WoodSight::Marmots { hill: (at, wide), holes, near }) => {
            // Higher and higher, as on a map.
            for (k, share) in [1.0, 0.76, 0.54, 0.32].into_iter().enumerate() {
                let face = 34 + 9 * k as u8;
                parts.push(Part { shape: Shape::Disc(at, share * wide), color: [face, face, face + 6, 255] });
                arc(
                    at,
                    share * wide,
                    (0.0, TAU),
                    if k == 0 { 0.8 } else { 0.35 },
                    pale(0.9 - 0.18 * k as f32),
                    &mut parts,
                );
            }
            let (cx, cy) = arena.boss_body(0).map_or((0.0, 0.0), |b| b.0);
            for hole in holes {
                parts.push(Part { shape: Shape::Disc(hole, 9.0), color: HOLLOW });
                arc(hole, 9.0, (0.0, TAU), 0.6, EARTH, &mut parts);
                if near.is_some() {
                    let way = (cy - hole.1).atan2(cx - hole.0);
                    MARMOT.lay(hole, way, two(EDGE, BARK), &mut parts);
                }
            }
        }
        Some(WoodSight::PineOnTheGround(at)) => THROWN_PINE.lay(at, FRAC_PI_2, two(BROKEN, BROKEN), &mut parts),
        Some(WoodSight::Dark { at, far }) => {
            // A soft edge of nothing, that goes before its head.
            for (k, light) in [(1.0, 0.16), (0.92, 0.10), (0.84, 0.06)] {
                arc(at, far * k, (0.0, TAU), 0.5, pale(light), &mut parts);
            }
        }
        _ => {}
    }
    if arena.boss().is_some_and(|b| b.kind().name() == "THE HULDRA") {
        herd(arena, &mut parts);
    }
    parts
}

/// Over the boss.
pub(super) fn over(arena: &Arena) -> Vec<Part> {
    let mut parts = Vec::new();
    match arena.wood_sight() {
        Some(WoodSight::Hush { at, front, is_behind }) => {
            let drawn = if is_behind { &GONE_BACK } else { &GONE };
            drawn.lay(at, front, two(EDGE, BARK), &mut parts);
        }
        Some(WoodSight::Pine { falls, heard: false, .. }) if falls.is_none_or(|f| f <= 0.3) => {
            // Upright, seen from above: a wheel of boughs, over the stump, or behind it as its roots strain.
            if let Some((at, _)) = arena.boss_body(0) {
                let front = arena.boss_front(0);
                let strains = ["root", "sapwood", "heartwood"].iter().any(|n| arena.boss_part_is_bare(n));
                let back = if strains { 16.0 } else { 0.0 };
                let at = (at.0 - back * front.cos(), at.1 - back * front.sin());
                PINE_UP.lay(at, front, two(pale(0.9), BARK), &mut parts);
            }
        }
        Some(WoodSight::Signal { times, made, heard, lit }) => {
            if let Some((at, _)) = arena.boss_body(0) {
                let front = arena.boss_front(0);
                if lit {
                    // No light over the screen: a pale disc round her lamp, no more.
                    let lamp = on(at, front, (0.0, -25.0));
                    parts.push(Part { shape: Shape::Disc(lamp, 24.0), color: pale(0.16) });
                    parts.push(Part { shape: Shape::Disc(lamp, 8.0), color: pale(0.95) });
                }
                for (k, mark) in MARKS.iter().take(times as usize).enumerate() {
                    let at = on(at, front, *mark);
                    if (k as u32) < made {
                        MARK.lay(at, front, two(PLAYER, PLAYER), &mut parts);
                    }
                    if (k as u32) < heard {
                        arc(at, 4.4, (0.0, TAU), 0.6, PLAYER, &mut parts);
                    }
                }
            }
        }
        Some(WoodSight::Cries(cries)) => {
            for (from, far) in cries {
                cry(arena, from, far, &mut parts);
            }
        }
        _ => {}
    }
    parts
}

/// Its ring, as far as it got: broken where a trunk stood in its way.
fn cry(arena: &Arena, from: Point, far: f32, parts: &mut Vec<Part>) {
    const STEPS: usize = 96;
    let at = |k: usize, far: f32| {
        let angle = TAU * k as f32 / STEPS as f32;
        (from.0 + far * angle.cos(), from.1 + far * angle.sin())
    };
    for k in 0..STEPS {
        let (a, b) = (at(k, far), at(k + 1, far));
        if !arena.is_shaded_by_a_trunk(from, a) {
            parts.push(stroke(a, b, 0.9, pale(0.85)));
            let (a, b) = (at(k, (far - 10.0).max(0.0)), at(k + 1, (far - 10.0).max(0.0)));
            parts.push(stroke(a, b, 0.5, pale(0.35)));
        }
    }
}

/// Four holes and the low ridges between them; high where it digs.
fn ridge(holes: [Point; 4], at: Option<Point>, bumped: bool, parts: &mut Vec<Part>) {
    for k in 0..4 {
        let (a, b) = (holes[k], holes[(k + 1) % 4]);
        let (long, way) = ((b.0 - a.0).hypot(b.1 - a.1), (b.1 - a.1).atan2(b.0 - a.0));
        let (ux, uy) = (way.cos(), way.sin());
        let count = ((long - 40.0) / LENGTH).floor().max(1.0);
        for n in 0..count as usize {
            let along = 20.0 + (n as f32 + 0.5) * (long - 40.0) / count;
            let c = (a.0 + along * ux, a.1 + along * uy);
            let is_there = at.is_some_and(|p| (p.0 - c.0).hypot(p.1 - c.1) < 0.6 * LENGTH);
            let drawn = if is_there { &RIDGE_HIGH } else { &RIDGE };
            drawn.lay(c, way, two(if is_there { EDGE } else { EARTH }, BARK), parts);
        }
    }
    for hole in holes {
        HOLE.lay(hole, FRAC_PI_2, two(EARTH, HOLLOW), parts);
        parts.push(Part { shape: Shape::Disc(hole, 17.0), color: HOLLOW });
    }
    if let Some(at) = at.filter(|_| bumped) {
        // Stars, for a moment.
        for k in 0..5 {
            let angle = TAU * k as f32 / 5.0;
            let c = (at.0 + 20.0 * angle.cos(), at.1 + 14.0 * angle.sin());
            parts.push(stroke((c.0 - 2.0, c.1), (c.0 + 2.0, c.1), 0.5, EDGE));
            parts.push(stroke((c.0, c.1 - 2.0), (c.0, c.1 + 2.0), 0.5, EDGE));
        }
    }
}

/// Leaves that blow about its crown, without a sound.
fn leaves(at: Point, way: f32, tick: u64, parts: &mut Vec<Part>) {
    const LEAF: [u8; 4] = [176, 164, 143, 235];
    for k in 0..14 {
        let turns = 0.013 * tick as f32 + 2.4 * k as f32;
        let (far, aside) = (82.0 + 26.0 * (turns * 0.8).sin(), 30.0 * (turns + 0.4 * k as f32).cos());
        let c = (at.0 + far * way.cos() - aside * way.sin(), at.1 + far * way.sin() + aside * way.cos());
        let (sin, cos) = (3.0 * turns).sin_cos();
        parts.push(stroke((c.0 - 2.2 * cos, c.1 - 2.2 * sin), (c.0 + 2.2 * cos, c.1 + 2.2 * sin), 0.9, LEAF));
    }
}

/// Hoof marks along the lane of the herd nobody sees, more and more of them, and two bells.
fn herd(arena: &Arena, parts: &mut Vec<Part>) {
    for s in arena.strikes() {
        let Zone::Lane { from, to, half } = s.zone else { continue };
        let near = s.progress(arena.tick()).min(1.0);
        let (long, way) = ((to.0 - from.0).hypot(to.1 - from.1), (to.1 - from.1).atan2(to.0 - from.0));
        let on = |along: f32, aside: f32| {
            (from.0 + along * way.cos() - aside * way.sin(), from.1 + along * way.sin() + aside * way.cos())
        };
        for k in 0..(long * near / 13.0) as usize {
            let aside = 0.62 * half * (2.3 * k as f32).sin();
            HOOF.lay(on(13.0 * k as f32 + 6.0, aside), way, two(pale(0.55), pale(0.55)), parts);
        }
        for (k, aside) in [(0.0, -0.5), (24.0, 0.45)] {
            let swings = FRAC_PI_2 + 0.5 * (0.2 * arena.tick() as f32 + k).sin();
            BELL.lay(
                on((long * near - k).max(6.0), aside * half),
                swings.rem_euclid(2.0 * PI),
                two(EDGE, EARTH),
                parts,
            );
        }
    }
}
