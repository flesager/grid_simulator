// SPDX-License-Identifier: GPL-3.0-or-later
//! The drum machine: each drum is a falling sine, a second one over it, and
//! noise through a filter. The numbers are in `sounds.rs`.

use std::f32::consts::TAU;

use super::{BLOCK, Layer, Note, fading, panned, soft};
use crate::sounds;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Drum {
    /// The kick of the calm: muffled, felt more than heard.
    Thump,
    Kick,
    Snare,
    Clap,
    Hat,
    /// An open hat, which the closed one cuts short.
    Open,
    Ride,
    Shaker,
    Rim,
    Tom,
    Crash,
    /// A boss wakes, strikes, falls.
    Impact,
    /// A breath that rises, as long as it is held.
    Riser,
    /// The heartbeat of a hull almost gone.
    Heart,
    /// The player is hit.
    Thud,
    /// A shot leaves: a tick, the higher the shorter its wave.
    Snap,
    /// Something gives way: a spark.
    Crack,
    /// Something is torn to pieces: noise, cut in slices.
    Crunch,
    /// Something large falls: metal.
    Clang,
}

impl Drum {
    #[cfg(test)]
    pub(crate) const ALL: [Drum; 19] = [
        Drum::Thump,
        Drum::Kick,
        Drum::Snare,
        Drum::Clap,
        Drum::Hat,
        Drum::Open,
        Drum::Ride,
        Drum::Shaker,
        Drum::Rim,
        Drum::Tom,
        Drum::Crash,
        Drum::Impact,
        Drum::Riser,
        Drum::Heart,
        Drum::Thud,
        Drum::Snap,
        Drum::Crack,
        Drum::Crunch,
        Drum::Clang,
    ];
}

/// How a drum sounds.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Skin {
    /// A sine that falls from a frequency to another, in about so many
    /// seconds; its height, and the seconds it takes to die out.
    pub(crate) fall: (f32, f32, f32),
    pub(crate) tone: (f32, f32),
    /// A second one: how many times as high, its height, its own decay. All
    /// that small speakers play of the low drums.
    pub(crate) body: (f32, f32, f32),
    /// Saturation of both.
    pub(crate) drive: f32,
    /// Noise: its height, its decay, the frequency it is around, or above.
    pub(crate) noise: (f32, f32, f32),
    pub(crate) above: bool,
    /// The share of a clang of metal in the noise.
    pub(crate) metal: f32,
    /// Bursts before the noise rings: hands never clap quite together.
    pub(crate) bursts: u32,
    pub(crate) gain: f32,
}

/// A drum that makes no sound, for the others to change.
pub(crate) const MUTE: Skin = Skin {
    fall: (200.0, 200.0, 1.0),
    tone: (0.0, 0.01),
    body: (1.0, 0.0, 0.01),
    drive: 0.0,
    noise: (0.0, 0.01, 1000.0),
    above: false,
    metal: 0.0,
    bursts: 0,
    gain: 0.3,
};

/// Seconds between two hands of a clap, and what each takes to die out.
const HANDS: f32 = 0.011;
const HAND: f32 = 0.005;

/// The square waves whose product clangs, in hertz: unrelated, so that no pitch
/// comes out of it.
const CLANG: [f32; 4] = [1187.0, 2713.0, 3851.0, 5437.0];

/// Below this, a drum is over.
const GONE: f32 = 4e-4;

/// A drum being played.
#[derive(Clone, Copy)]
pub(super) struct Hit {
    pub(super) drum: Drum,
    pub(super) layer: Layer,
    phase: f32,
    body_phase: f32,
    body_ratio: f32,
    /// Its frequency, in cycles a frame, and where it falls to.
    frequency: f32,
    to: f32,
    fall: f32,
    /// Heights of the tone, the body and the noise, and what is left of each
    /// after a block.
    heights: [f32; 3],
    keeps: [f32; 3],
    /// What makes the tone fill the saturation, and back; 0: no saturation.
    push: f32,
    pull: f32,
    /// The height the noise comes back to at each burst, the bursts left, and
    /// the blocks to the next one.
    noise: f32,
    bursts: u32,
    until_burst: u32,
    between_bursts: u32,
    hand: f32,
    /// The noise's filter: its settings, then its state.
    cut: f32,
    /// What it is multiplied by at each block, while it rises.
    cut_climbs: f32,
    damping: f32,
    above: bool,
    band: f32,
    low: f32,
    metal: f32,
    clang: [u32; 4],
    clang_by: [u32; 4],
    rise: f32,
    rise_by: f32,
    pan: [f32; 2],
    /// Heights at the end of the last block.
    now: [f32; 3],
}

impl Hit {
    pub(super) fn new(drum: Drum, note: &Note, rate: f32) -> Self {
        let s = sounds::skin(drum);
        let up = 2f32.powf(note.pitch as f32 / 12.0);
        let height = s.gain * note.velocity;
        let around = (s.noise.2 * up).min(rate * 0.32);
        let blocks = |seconds: f32| (seconds * rate / BLOCK as f32).max(1.0);
        // A riser rises for as long as it is held; all others at once.
        let rise_by = if drum == Drum::Riser { 1.0 / blocks(note.length.max(0.05)) } else { 1.0 };
        let clang = |hertz: f32| (hertz * up / rate * 2f32.powi(32)) as u32;
        Self {
            drum,
            layer: note.layer,
            phase: 0.0,
            body_phase: 0.0,
            body_ratio: s.body.0,
            frequency: s.fall.0 * up / rate,
            to: s.fall.1 * up / rate,
            fall: fading(s.fall.2, rate),
            heights: [s.tone.0, s.body.1, s.noise.0].map(|h| h * height),
            keeps: [s.tone.1, s.body.2, s.noise.1].map(|d| fading(d, rate)),
            push: if s.drive > 0.0 { s.drive / height } else { 0.0 },
            pull: height,
            noise: s.noise.0 * height,
            bursts: s.bursts,
            until_burst: blocks(HANDS) as u32,
            between_bursts: blocks(HANDS) as u32,
            hand: fading(HAND, rate),
            // A riser's filter opens by two octaves on its way.
            cut: (TAU / 2.0 * around / rate).tan(),
            cut_climbs: if drum == Drum::Riser { 4f32.powf(rise_by) } else { 1.0 },
            damping: 1.0,
            above: s.above,
            band: 0.0,
            low: 0.0,
            metal: s.metal,
            clang: [0; 4],
            clang_by: CLANG.map(clang),
            rise: 0.0,
            rise_by,
            pan: panned(note.pan),
            now: [0.0; 3],
        }
    }

    /// Dies out faster: what is left after a block, at most.
    pub(super) fn choke(&mut self, keeps: f32) {
        self.keeps = self.keeps.map(|k| k.min(keeps));
    }

    /// Adds its next block to `bus`; false once it is over.
    pub(super) fn render(&mut self, noise: &mut u32, bus: &mut [[f32; BLOCK]; 2]) -> bool {
        let rising = self.rise < 1.0;
        self.rise = (self.rise + self.rise_by).min(1.0);
        if rising {
            self.cut *= self.cut_climbs;
        } else {
            for (height, keeps) in self.heights.iter_mut().zip(self.keeps) {
                *height *= keeps;
            }
        }
        if self.bursts > 0 {
            self.heights[2] *= self.hand;
            self.until_burst -= 1;
            if self.until_burst == 0 {
                self.bursts -= 1;
                self.heights[2] = self.noise;
                self.until_burst = self.between_bursts;
            }
        }
        // Squared: a long rise starts from almost nothing.
        let rise = self.rise * self.rise;
        let over = !rising && self.bursts == 0 && self.heights.iter().all(|&h| h < GONE);
        let goal = self.heights.map(|h| if h < GONE { 0.0 } else { h * rise });
        let by: [f32; 3] = std::array::from_fn(|k| (goal[k] - self.now[k]) / BLOCK as f32);
        self.frequency = self.to + (self.frequency - self.to) * self.fall;
        let [mut tone, mut body, mut hiss] = self.now;
        let mut sound = [0.0; BLOCK];
        // Each half only while it is heard.
        let sounds = |k: usize| self.now[k] > 0.0 || goal[k] > 0.0;
        if sounds(0) || sounds(1) {
            for v in &mut sound {
                tone += by[0];
                body += by[1];
                self.phase += self.frequency;
                self.phase -= self.phase as i32 as f32;
                self.body_phase += self.frequency * self.body_ratio;
                self.body_phase -= self.body_phase as i32 as f32;
                *v = sine(self.phase) * tone + sine(self.body_phase) * body;
            }
            if self.push > 0.0 {
                sound.iter_mut().for_each(|v| *v = soft(*v * self.push) * self.pull);
            }
        }
        if sounds(2) {
            let scale = 1.0 / (1.0 + self.cut * (self.cut + self.damping));
            for v in &mut sound {
                hiss += by[2];
                *noise ^= *noise << 13;
                *noise ^= *noise >> 17;
                *noise ^= *noise << 5;
                let mut white = *noise as i32 as f32 * (1.0 / 2f32.powi(31));
                if self.metal > 0.0 {
                    for (phase, by) in self.clang.iter_mut().zip(self.clang_by) {
                        *phase = phase.wrapping_add(by);
                    }
                    let clang = if self.clang.iter().fold(0, |all, phase| all ^ phase) >> 31 == 0 { 0.6 } else { -0.6 };
                    white += (clang - white) * self.metal;
                }
                let high = (white - self.low - (self.cut + self.damping) * self.band) * scale;
                let band = self.band + self.cut * high;
                self.band = band + self.cut * high;
                let low = self.low + self.cut * band;
                self.low = low + self.cut * band;
                *v += if self.above { high } else { band } * hiss;
            }
        }
        let [left, right] = bus;
        for ((v, left), right) in sound.iter().zip(left).zip(right) {
            *left += v * self.pan[0];
            *right += v * self.pan[1];
        }
        self.now = goal;
        !over
    }
}

/// A sine from its phase, from 0 to 1: a parabola, corrected, within 0.1%.
fn sine(phase: f32) -> f32 {
    let x = 2.0 * phase - 1.0;
    let y = 4.0 * x * (x.abs() - 1.0);
    y * (0.775 + 0.225 * y.abs())
}
