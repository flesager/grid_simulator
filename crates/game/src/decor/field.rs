// SPDX-License-Identifier: GPL-3.0-or-later
//! What only the field of the survival mode has: the light of its lamps on the ground, as far as it
//! helps, and in its middle the medal of the boss that is back.

use super::ground::dashes;
use super::{Theme, buffer};
use crate::play::Play;
use crate::shapes::{Part, Shape, View, arc, is_near};
use sim::tuning::LAMP_SHINES;
use std::f32::consts::TAU;

/// The light of a lamp, on the ground: warm, and faint enough for waves to show.
const LIGHT: [u8; 3] = [255, 214, 140];

/// Where a lit lamp helps: a pool of light, its edge drawn.
pub(super) fn lamplight(play: &Play, view: View, parts: &mut Vec<Part>) {
    for at in play.arena().lamplights().filter(|&at| is_near(view, at)) {
        for (share, alpha) in [(1.0, 16), (0.72, 16), (0.44, 18)] {
            let [r, g, b] = LIGHT;
            parts.push(Part { shape: Shape::Disc(at, LAMP_SHINES * share), color: [r, g, b, alpha] });
        }
        let [r, g, b] = LIGHT;
        arc(at, LAMP_SHINES, (0.0, TAU), 0.7, [r, g, b, 90], parts);
    }
}

/// The medal one flies onto, a ring round it that beats.
pub(super) fn medal(play: &Play, theme: Theme, view: View, parts: &mut Vec<Part>) {
    let Some((at, level)) = play.survival().and_then(|s| s.medal()).filter(|(at, _)| is_near(view, *at)) else {
        return;
    };
    let beat = 0.5 + 0.5 * (play.tick() as f32 * 0.05).sin();
    let [r, g, b] = [211, 214, 224];
    arc(at, 24.0 + 4.0 * beat, (0.0, TAU), 1.0, [r, g, b, (120.0 + 100.0 * beat) as u8], parts);
    dashes(at, 34.0, [r, g, b, 110], parts);
    buffer::medal_of(level, at, theme, parts);
}
