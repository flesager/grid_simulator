// SPDX-License-Identifier: GPL-3.0-or-later
//! Preset setups showing classic wave phenomena. Each one resets the field.

use std::f32::consts::TAU;

use crate::{Emitter, WaveField};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// A preset of the wave playground.
pub enum Scene {
    /// Nothing: a blank field to draw on.
    Empty,
    /// Plane wave through two slits.
    DoubleSlit,
    /// Two coherent point sources.
    TwoSources,
    /// Point source at the focus of a parabolic mirror.
    ParabolicReflector,
    /// Steered beam from a line of phased emitters.
    PhasedArray,
}

impl Scene {
    /// Every scene, in the order of the number keys.
    pub const ALL: [Scene; 5] =
        [Scene::Empty, Scene::DoubleSlit, Scene::TwoSources, Scene::ParabolicReflector, Scene::PhasedArray];

    /// Display name.
    pub fn name(self) -> &'static str {
        match self {
            Scene::Empty => "Empty",
            Scene::DoubleSlit => "Double slit",
            Scene::TwoSources => "Two sources",
            Scene::ParabolicReflector => "Parabolic reflector",
            Scene::PhasedArray => "Phased array",
        }
    }

    /// Resets the field and sets the scene up in it.
    pub fn apply(self, field: &mut WaveField) {
        field.clear_all();
        field.set_absorbing_edges(true);
        match self {
            Scene::Empty => {}
            Scene::DoubleSlit => double_slit(field),
            Scene::TwoSources => two_sources(field),
            Scene::ParabolicReflector => parabolic_reflector(field),
            Scene::PhasedArray => phased_array(field, PHASED_ARRAY_STEERING_DEG),
        }
    }
}

/// A plane wave hitting a barrier with two narrow gaps: the gaps act as two
/// coherent sources and produce an interference fan behind the barrier.
fn double_slit(f: &mut WaveField) {
    let (w, h) = (f.width(), f.height());
    let (cy, barrier_x) = (h / 2, w * 2 / 5);
    let (gap, half_spacing) = (3, 12); // gap half-width, slit half-distance
    for y in 0..h {
        let in_slit = y.abs_diff(cy - half_spacing) <= gap || y.abs_diff(cy + half_spacing) <= gap;
        if !in_slit {
            f.set_wall(barrier_x, y, true);
            f.set_wall(barrier_x + 1, y, true);
        }
    }
    // A full column of in-phase emitters makes a flat (plane) wavefront.
    let source_x = barrier_x / 2;
    for y in 1..h - 1 {
        f.add_emitter(Emitter::new(source_x, y));
    }
}

/// Two coherent point sources: bands of constructive and destructive
/// interference fan out between them.
fn two_sources(f: &mut WaveField) {
    let (cx, cy) = (f.width() / 3, f.height() / 2);
    f.add_emitter(Emitter::new(cx, cy - 15));
    f.add_emitter(Emitter::new(cx, cy + 15));
}

/// A point source at the focus of a parabolic mirror: the reflection leaves
/// as a plane wave, like a satellite dish or a headlight.
fn parabolic_reflector(f: &mut WaveField) {
    let (w, h) = (f.width(), f.height());
    let cy = h as f32 / 2.0;
    let (vertex_x, focal) = (w as f32 * 0.15, 25.0);
    let half_aperture = h as f32 * 0.38;

    // x = vertex + dy² / 4f. Fill horizontally between consecutive rows so
    // the steep ends of the curve have no holes.
    let mut prev_x: Option<usize> = None;
    let y_start = (cy - half_aperture) as usize;
    let y_end = (cy + half_aperture) as usize;
    for y in y_start..=y_end {
        let dy = y as f32 - cy;
        let x = (vertex_x + dy * dy / (4.0 * focal)).round() as usize;
        let x = x.min(w - 2);
        let (lo, hi) = match prev_x {
            Some(p) => (p.min(x), p.max(x)),
            None => (x, x),
        };
        for xi in lo.saturating_sub(1)..=hi {
            f.set_wall(xi, y, true);
        }
        prev_x = Some(x);
    }
    f.add_emitter(Emitter::new((vertex_x + focal).round() as usize, cy as usize));
}

const PHASED_ARRAY_ELEMENTS: usize = 16;
const PHASED_ARRAY_STEERING_DEG: f32 = 25.0;

/// A vertical line of emitters spaced half a wavelength apart, each delayed
/// a bit more than the previous one. The delays tilt the combined wavefront,
/// steering a narrow beam with no moving parts (radar, 5G antennas).
///
/// Positive angles steer toward +y (down on screen).
fn phased_array(f: &mut WaveField, steering_deg: f32) {
    let template = Emitter::new(0, 0);
    let wavelength = template.wavelength();
    let spacing = (wavelength / 2.0).round() as usize;
    let n = PHASED_ARRAY_ELEMENTS;
    let x = f.width() / 4;
    let y0 = f.height() / 2 - spacing * (n - 1) / 2;
    // Element k is (k · spacing · sinθ) closer to a far point in direction
    // θ; delaying it by that path in phase makes all arrivals line up.
    let phase_step = -TAU * spacing as f32 * steering_deg.to_radians().sin() / wavelength;
    for k in 0..n {
        let phase = (phase_step * k as f32).rem_euclid(TAU);
        f.add_emitter(Emitter { phase, ..Emitter::new(x, y0 + k * spacing) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scenes_are_valid_on_various_sizes() {
        for (w, h) in [(320, 200), (200, 160), (480, 270)] {
            let mut f = WaveField::new(w, h);
            for scene in Scene::ALL {
                scene.apply(&mut f);
                for e in f.emitters() {
                    assert!(!f.is_wall(e.x, e.y), "{scene:?}: emitter inside a wall");
                }
                for _ in 0..50 {
                    f.step();
                }
                assert!(f.values().iter().all(|v| v.is_finite()));
            }
        }
    }

    #[test]
    fn phased_array_steers_its_beam() {
        let (w, h) = (320, 200);
        let mut f = WaveField::new(w, h);
        Scene::PhasedArray.apply(&mut f);
        for _ in 0..400 {
            f.step(); // let the beam establish
        }
        // Probes at ±steering angle, same distance from the array center.
        let (cx, cy, r) = (w as f32 / 4.0, h as f32 / 2.0, 80.0);
        let theta = PHASED_ARRAY_STEERING_DEG.to_radians();
        let x = (cx + r * theta.cos()) as usize;
        let toward = (cy + r * theta.sin()) as usize * w + x;
        let away = (cy - r * theta.sin()) as usize * w + x;

        // Mean squared amplitude (wave power) at both probes.
        let (mut p_toward, mut p_away) = (0.0, 0.0);
        for _ in 0..200 {
            f.step();
            p_toward += f.values()[toward].powi(2);
            p_away += f.values()[away].powi(2);
        }
        assert!(p_toward > 4.0 * p_away, "toward {p_toward}, away {p_away}");
    }
}
