// SPDX-License-Identifier: GPL-3.0-or-later
//! What is drawn of the bosses of the Fair besides themselves: knives in the floor, the frame of a
//! picture, a floor that turns, the shadows of two hands, a pool and who gets up from it.

use crate::decor::sprite::Sprite;
use crate::shapes::{Part, Point, Shape, arc, stroke};
use sim::arena::{Arena, FairSight, Zone};
use std::f32::consts::{FRAC_PI_2, TAU};
use std::sync::LazyLock;

macro_rules! sprites {
    ($($name:ident $file:literal;)*) => {
        $(static $name: LazyLock<Sprite> = LazyLock::new(|| {
            Sprite::read(include_str!(concat!("../../../../../art/monsters/", $file, ".txt")))
        });)*
    };
}
sprites! {
    STALL "boss-shooting-gallery/shape";
    GUN "boss-shooting-gallery/shape-gun";
    KNIFE "boss-knife-thrower/shape-knife-stands";
    DISC "boss-carousel/shape-disc";
    MUSIC_BOX "boss-carousel/shape-music-box";
    DOG "boss-shadow-hands/shape-shadow-dog";
    BIRD "boss-shadow-hands/shape-shadow-bird";
    POOL "boss-narcissus/shape-pool";
    RINGS "boss-narcissus/shape-pool-rings";
    HIS_IMAGE "boss-narcissus/shape";
    THE_OTHER "boss-narcissus/shape-other";
    ITS_MIRROR_DOWN "boss-narcissus/shape-other-down";
    FLOWER "boss-narcissus/shape-flower";
}

const PALE: [u8; 3] = [214, 214, 226];
const STEEL: [u8; 4] = [206, 212, 222, 255];
const GRIP: [u8; 4] = [120, 92, 70, 255];
const WATER: [u8; 4] = [34, 52, 68, 235];
/// Paler than the ground, that is nearly black: a shadow would not show on it.
const SHADOW: [u8; 4] = [66, 64, 80, 215];
/// How far from its middle the music box is, over the disc.
const BOX: f32 = 96.0;
/// The water, inside the rim of the pool.
const INSIDE: f32 = 37.0;

fn pale(alpha: u8) -> [u8; 4] {
    [PALE[0], PALE[1], PALE[2], alpha]
}

/// Two colors: one for the edges, one for what is between.
fn two(edge: [u8; 4], fill: [u8; 4]) -> impl Fn(char) -> Option<[u8; 4]> {
    move |letter| match letter {
        '#' => Some(edge),
        'o' => Some(fill),
        _ => None,
    }
}

/// On the ground, under what stands.
pub(super) fn under(arena: &Arena) -> Vec<Part> {
    let mut parts = Vec::new();
    match arena.fair_sight() {
        Some(FairSight::Frame { from, to, half }) => frame(from, to, half, &mut parts),
        Some(FairSight::Disc { at, turned }) => {
            DISC.lay(at, FRAC_PI_2 + turned, two([96, 84, 74, 255], [50, 46, 50, 255]), &mut parts);
            MUSIC_BOX.lay((at.0, at.1 - BOX), FRAC_PI_2, two([150, 134, 112, 255], [66, 58, 60, 255]), &mut parts);
        }
        Some(FairSight::Pool { at, weeps, image, .. }) => {
            let drawn = if weeps { &RINGS } else { &POOL };
            drawn.lay(at, FRAC_PI_2, two([126, 146, 160, 255], WATER), &mut parts);
            if image {
                his_image(arena, at, &mut parts);
            }
        }
        _ => {}
    }
    match arena.boss().map(|b| b.kind().name()) {
        Some("THE SHOOTING GALLERY") => stall(arena, &mut parts),
        Some("THE SHADOW HANDS") => shadows(arena, &mut parts),
        Some("NARCISSUS") => {
            // The flowers to come, that open as they do.
            for (at, _, near) in discs(arena) {
                let white = pale((60.0 + 180.0 * near) as u8);
                FLOWER.lay(at, FRAC_PI_2, two(white, [168, 176, 168, white[3]]), &mut parts);
            }
        }
        _ => {}
    }
    parts
}

/// Over all of it.
pub(super) fn over(arena: &Arena) -> Vec<Part> {
    let mut parts = Vec::new();
    match arena.fair_sight() {
        Some(FairSight::Knives(knives)) => {
            for at in knives {
                parts.push(Part { shape: Shape::Disc((at.0 + 0.8, at.1 + 5.0), 3.2), color: SHADOW });
                KNIFE.lay(at, FRAC_PI_2, two(STEEL, GRIP), &mut parts);
            }
        }
        Some(FairSight::Pool { other: Some((at, front, lowers)), .. }) => {
            // Its heart and its mirror are its body: here, only its outline.
            let drawn = if lowers { &ITS_MIRROR_DOWN } else { &THE_OTHER };
            drawn.lay(at, front, two(pale(255), pale(110)), &mut parts);
        }
        _ => {}
    }
    parts
}

/// The trough the ducks go along, painted, and the gun on its chain: it swings, then holds still down
/// the lane it is about to fire along.
fn stall(arena: &Arena, parts: &mut Vec<Part>) {
    let Some((at, _)) = arena.boss_body(0) else { return };
    let front = arena.boss_front(0);
    STALL.lay(at, front, two([72, 64, 60, 255], [38, 34, 36, 255]), parts);
    let lane = arena.strikes().iter().find_map(|s| match s.zone {
        Zone::Lane { from, to, .. } => Some((from, (to.1 - from.1).atan2(to.0 - from.0))),
        _ => None,
    });
    let (sin, cos) = front.sin_cos();
    let hangs = (at.0 + 26.0 * cos - 100.0 * sin, at.1 + 26.0 * sin + 100.0 * cos);
    let swings = front + 0.35 * (arena.tick() as f32 * 0.025).sin();
    let (from, way) = lane.unwrap_or((hangs, swings));
    GUN.lay(from, way, two([190, 194, 204, 255], [96, 76, 62, 255]), parts);
}

/// Each round zone about to be hit: its middle, how wide it is, and how near that is, from 0 to 1.
fn discs(arena: &Arena) -> impl Iterator<Item = (Point, f32, f32)> + '_ {
    arena.strikes().iter().filter_map(|s| match s.zone {
        Zone::Disc { at, radius } => Some((at, radius, s.progress(arena.tick()).min(1.0))),
        _ => None,
    })
}

/// The corners of a picture about to be taken, that follow whom it is of.
fn frame(from: Point, to: Point, half: f32, parts: &mut Vec<Part>) {
    let long = (to.0 - from.0).hypot(to.1 - from.1).max(1.0);
    let (ux, uy) = ((to.0 - from.0) / long, (to.1 - from.1) / long);
    let on = |along: f32, aside: f32| (from.0 + along * ux - aside * uy, from.1 + along * uy + aside * ux);
    const ARM: f32 = 16.0;
    for (along, into) in [(0.0, 1.0), (long, -1.0)] {
        for side in [-1.0, 1.0] {
            let corner = on(along, side * half);
            parts.push(stroke(corner, on(along + into * ARM, side * half), 0.9, pale(230)));
            parts.push(stroke(corner, on(along, side * (half - ARM)), 0.9, pale(230)));
        }
    }
}

/// The dog runs down its lane as it is about to come, the bird grows where it will land.
fn shadows(arena: &Arena, parts: &mut Vec<Part>) {
    let of_a_shadow = |c: char| match c {
        'o' => Some(SHADOW),
        '#' => Some(pale(200)),
        _ => None,
    };
    for s in arena.strikes() {
        let near = s.progress(arena.tick()).min(1.0);
        match s.zone {
            // The jaws are as wide as the room: their zones are enough.
            Zone::Lane { from, to, half } if half < 24.0 => {
                let share = 0.15 + 0.75 * near;
                let at = (from.0 + share * (to.0 - from.0), from.1 + share * (to.1 - from.1));
                DOG.lay(at, (to.1 - from.1).atan2(to.0 - from.0), of_a_shadow, parts);
            }
            Zone::Disc { at, .. } => {
                let sways = 0.12 * (arena.tick() as f32 * 0.03).sin();
                BIRD.lay(at, FRAC_PI_2 + sways, of_a_shadow, parts);
            }
            _ => {}
        }
    }
}

/// Who bends over the water sees himself in it, dim, never hollow.
fn his_image(arena: &Arena, (cx, cy): Point, parts: &mut Vec<Part>) {
    let Some((his, _)) = arena.boss_body(0) else { return };
    let far = (his.0 - cx).hypot(his.1 - cy).max(1.0);
    let out = ((his.0 - cx) / far, (his.1 - cy) / far);
    // As far inside the rim as he is outside.
    let at = (cx + 8.0 * out.0, cy + 8.0 * out.1);
    let mut all = Vec::new();
    HIS_IMAGE.lay(at, out.1.atan2(out.0), two(pale(62), pale(26)), &mut all);
    parts.extend(all.into_iter().filter(|p| match &p.shape {
        Shape::Fan(corners) => corners.iter().all(|c| (c.0 - cx).hypot(c.1 - cy) < INSIDE),
        _ => true,
    }));
    arc((cx, cy), INSIDE + 1.5, (0.0, TAU), 0.3, pale(60), parts);
}
