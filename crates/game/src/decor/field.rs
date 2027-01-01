// SPDX-License-Identifier: GPL-3.0-or-later
//! What only the field of the survival mode has: the light of its lamps on the ground, as far as it
//! helps, in its middle the medal of the boss that is back, and over some, what breaks them: the coat an
//! ermine is about to have, the voices of who has a color no key has.

use super::ground::dashes;
use super::things::{wave, waves_of};
use super::{Theme, buffer};
use crate::colors::shot_color;
use crate::play::Play;
use crate::shapes::{Part, Shape, View, arc, is_near};
use sim::arena::Arena;
use sim::tuning::{LAMP_SHINES, SHOT_LEVELS, YELLOW};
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

/// Over an ermine about to change its coat, the sign of the next one, in a ring that fills; over who only
/// both voices break, the two of them, and over who only plates break, violet's: drawn over the bars of strength.
pub fn signs(arena: &Arena, view: View) -> Vec<Part> {
    let mut parts = Vec::new();
    for (body, color) in arena.strangers() {
        let (x, y) = arena.structures()[body].center();
        let at = (x, y - 17.0);
        if !is_near(view, at) {
            continue;
        }
        parts.push(Part { shape: Shape::Disc(at, 8.0), color: [8, 10, 16, 220] });
        let [blue, _, red] = SHOT_LEVELS;
        let voices = if color == YELLOW { vec![(blue, -2.6), (red, 2.6)] } else { vec![(color, 0.0)] };
        for (voice, off) in voices {
            let [r, g, b, _] = shot_color(voice);
            let y = at.1 + off;
            wave((at.0 - 5.5, y), (at.0 + 5.5, y), waves_of(voice), 1.6, 0.6, [r, g, b, 255], 0.0, &mut parts);
        }
    }
    for ermine in arena.changing_ermines() {
        let (x, y) = arena.structures()[ermine.body].center();
        let at = (x, y - 17.0);
        if !is_near(view, at) {
            continue;
        }
        let [r, g, b, _] = shot_color(ermine.next);
        parts.push(Part { shape: Shape::Disc(at, 8.0), color: [8, 10, 16, 220] });
        arc(at, 8.0, (-0.25 * TAU, ermine.near * TAU), 0.8, [r, g, b, 255], &mut parts);
        wave((at.0 - 5.5, at.1), (at.0 + 5.5, at.1), waves_of(ermine.next), 2.4, 0.6, [r, g, b, 255], 0.0, &mut parts);
    }
    parts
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
