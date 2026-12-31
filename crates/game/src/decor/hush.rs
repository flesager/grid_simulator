// SPDX-License-Identifier: GPL-3.0-or-later
//! What is left of the Silence: a patch of dark with thin strokes that lie in it, and nothing that moves. As it
//! lets a voice by, ways stand up across it: many thin ones for the small voice, two or three broad ones for
//! the big one. They draw in from both ends as its two seconds run out. Number and width say it; color only
//! says it again.

use crate::colors::shot_color;
use crate::shapes::{Part, Point, Shape, View, is_near};
use sim::arena::{Arena, HushLook, Voice};
use sim::structure::middle;
use sim::tuning::SHOT_LEVELS;

const DARK: [u8; 3] = [1, 1, 3];
const STROKE: [u8; 3] = [154, 158, 180];
/// How far apart the strokes lie, how wide they are, how strong when it is shut and when it is open.
const APART: f32 = 4.0;
const WIDE: f32 = 0.8;
const LIES: (f32, f32) = (0.62, 0.16);
/// The ways: how strong; how far they reach out of it on both sides.
const WAY: f32 = 0.86;
const OUT: f32 = 3.0;
/// Those of the small voice: how far apart, how wide.
const FINE: (f32, f32) = (3.0, 0.9);
/// Of the big one: how far apart at most, how wide.
const BROAD: (f32, f32) = (15.0, 6.0);

fn with(color: [u8; 3], light: f32) -> [u8; 4] {
    [color[0], color[1], color[2], (255.0 * light.clamp(0.0, 1.0)) as u8]
}

/// A box told along the long side of a patch and across it, from its middle.
struct Laid {
    middle: Point,
    /// Whether it is longer down the map than across.
    stands: bool,
    long: f32,
    thick: f32,
}

impl Laid {
    fn of(hush: &HushLook) -> Self {
        let (wide, high) = ((hush.at.2 - hush.at.0) as f32, (hush.at.3 - hush.at.1) as f32);
        let stands = high >= wide;
        Self { middle: middle(hush.at), stands, long: wide.max(high), thick: wide.min(high) }
    }

    /// From `a` to `b` along it, from `c` to `d` across.
    fn block(&self, (a, b): (f32, f32), (c, d): (f32, f32), color: [u8; 4]) -> Part {
        let on = |along: f32, across: f32| {
            let (x, y) = if self.stands { (across, along) } else { (along, across) };
            (self.middle.0 + x, self.middle.1 + y)
        };
        Part { shape: Shape::Fan(vec![on(a, c), on(b, c), on(b, d), on(a, d)]), color }
    }
}

/// All of them near the view, on the ground.
pub(super) fn hushes(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    for hush in arena.hushes().filter(|h| !h.is_the_dark) {
        let (x0, y0, x1, y1) = hush.at;
        let corners = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)].map(|(x, y)| (x as f32, y as f32));
        if corners.into_iter().chain([middle(hush.at)]).any(|c| is_near(view, c)) {
            patch(&hush, parts);
        }
    }
}

fn patch(hush: &HushLook, parts: &mut Vec<Part>) {
    let laid = Laid::of(hush);
    let (half, deep) = (laid.long / 2.0, laid.thick / 2.0);
    for k in 0..6 {
        let more = 0.5 * k as f32;
        // Open, one sees what goes through.
        let dark = if hush.open.is_some() { 0.16 } else { 0.375 };
        parts.push(laid.block((-half - more, half + more), (-deep - more, deep + more), with(DARK, dark)));
    }
    strokes(hush, &laid, if hush.open.is_some() { LIES.1 } else { LIES.0 }, parts);
    let Some((voice, left)) = hush.open else { return };
    let reach = (deep + OUT) * left;
    let color = shot_color(SHOT_LEVELS[if voice == Voice::Small { 0 } else { 2 }]);
    let color = with([color[0], color[1], color[2]], WAY);
    let (count, apart, wide) = match voice {
        Voice::Small => ((laid.long / FINE.0) as usize, FINE.0, FINE.1),
        Voice::Big => {
            let count = if laid.long < 38.0 { 2 } else { 3 };
            let most = if laid.long >= 60.0 { laid.long / 3.4 } else { laid.long / count as f32 };
            let apart = if laid.long >= 60.0 { most } else { BROAD.0.min(most) };
            (count, apart, BROAD.1.min(0.45 * apart))
        }
    };
    for k in 0..count {
        let at = (k as f32 - (count as f32 - 1.0) / 2.0) * apart;
        parts.push(laid.block((at - wide / 2.0, at + wide / 2.0), (-reach, reach), color));
    }
}

/// Rows of strokes that lie along it, broken by lot, the same ones always.
fn strokes(hush: &HushLook, laid: &Laid, light: f32, parts: &mut Vec<Part>) {
    let mut lot = (hush.at.0 as u32).wrapping_mul(0x9E37_79B1) ^ (hush.at.1 as u32).wrapping_mul(0x85EB_CA77) | 1;
    let mut toss = |from: f32, to: f32| {
        lot ^= lot << 13;
        lot ^= lot >> 17;
        lot ^= lot << 5;
        from + (to - from) * (lot & 0xffff) as f32 / 65535.0
    };
    let rows = ((laid.thick - 4.0) / APART) as usize + 1;
    for k in 0..rows {
        let across = (k as f32 - (rows as f32 - 1.0) / 2.0) * APART;
        let mut at = -laid.long / 2.0 + toss(1.0, 6.0);
        while at < laid.long / 2.0 - 2.0 {
            let end = (at + toss(9.0, 20.0)).min(laid.long / 2.0 - 1.0);
            parts.push(laid.block((at, end), (across - WIDE / 2.0, across + WIDE / 2.0), with(STROKE, light)));
            at = end + toss(3.0, 5.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Told apart without a color: how many ways there are, and how wide.
    #[test]
    fn whom_it_lets_by_is_told_by_number_and_width() {
        for at in [(0, 0, 48, 90), (0, 0, 24, 24), (0, 0, 84, 84), (0, 0, 90, 24)] {
            let count = |open| {
                let mut parts = Vec::new();
                patch(&HushLook { at, is_the_dark: false, open }, &mut parts);
                parts.len()
            };
            let shut = count(None);
            let [small, big] = [Voice::Small, Voice::Big].map(|v| count(Some((v, 1.0))) - shut);
            assert!(small >= 8 && (2..=3).contains(&big), "{at:?}: {small} and {big}");
        }
    }
}
