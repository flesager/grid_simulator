// SPDX-License-Identifier: GPL-3.0-or-later
//! Measures the rhythm: how many sounds start, and whether they come back in
//! time.

use crate::filter::Biquad;

/// Seconds between two looks at the sound.
const HOP: f32 = 0.005;
/// Two starts closer than this, in looks, are one.
const APART: usize = 8;

pub struct Rhythm {
    /// Sounds that start, a second.
    pub onsets: f32,
    /// How strong they are together, a second.
    pub drive: f32,
    /// How alike the starts are a beat later, and a bar of four beats later,
    /// from 0 (no pulse) to 1 (a machine).
    pub beat: f32,
    pub bar: f32,
}

/// How much a rise counts for in each band: the highs have little power, and
/// are heard as well.
const WEIGHTS: [f32; 5] = [1e3, 1e3, 3e3, 1e4, 2e4];
/// A sound starts where the bands together rise by this much, in nepers.
const START: f32 = 3.0;

/// How much louder the sound gets at each look, five bands of it together, on
/// the ear's scale.
fn starts(samples: &[f32], rate: u32) -> Vec<f32> {
    let cuts = [150.0, 500.0, 2000.0, 6000.0];
    let mut bands: Vec<Vec<Biquad>> = (0..5)
        .map(|k| {
            let low = (k < 4).then(|| Biquad::pass(false, cuts[k.min(3)], rate));
            let high = (k > 0).then(|| Biquad::pass(true, cuts[k.max(1) - 1], rate));
            low.into_iter().chain(high).collect()
        })
        .collect();
    let hop = (HOP * rate as f32) as usize;
    let mut before = [None; 5];
    samples
        .chunks_exact(hop)
        .map(|chunk| {
            let mut rise = 0.0;
            for ((band, before), weight) in bands.iter_mut().zip(&mut before).zip(WEIGHTS) {
                let heard = |&v: &f32| band.iter_mut().fold(v, |v, f| f.run(v)).powi(2);
                let power = chunk.iter().map(heard).sum::<f32>() / hop as f32;
                let level = (1.0 + weight * power).ln();
                rise += (level - before.unwrap_or(level)).max(0.0);
                *before = Some(level);
            }
            rise
        })
        .collect()
}

/// The rhythm of a sound at that many beats a minute.
pub fn measure(samples: &[f32], rate: u32, tempo: f32) -> Rhythm {
    let starts = starts(samples, rate);
    let smooth: Vec<f32> =
        (0..starts.len()).map(|k| starts[k.saturating_sub(1)..(k + 2).min(starts.len())].iter().sum()).collect();
    let mean = smooth.iter().sum::<f32>() / smooth.len() as f32;
    let around: Vec<f32> = smooth.iter().map(|v| v - mean).collect();
    let spread = (around.iter().map(|v| v * v).sum::<f32>() / around.len() as f32).sqrt();
    let is_start = |k: usize| {
        let near = &around[k.saturating_sub(APART)..(k + APART + 1).min(around.len())];
        smooth[k] > START && near.iter().all(|&v| v <= around[k])
    };
    let count = (0..around.len()).filter(|&k| is_start(k)).count();
    let alike = |lag: usize| {
        let pairs = around.iter().zip(&around[lag..]);
        let count = (around.len() - lag) as f32;
        pairs.map(|(a, b)| a * b).sum::<f32>() / count / (spread * spread).max(1e-9)
    };
    // The tempo moves a little, and falls between two looks.
    let around_lag = |beats: f32| {
        let lag = beats * 60.0 / tempo / HOP;
        ((0.99 * lag) as usize..=(1.01 * lag) as usize + 1).map(alike).fold(0.0, f32::max)
    };
    Rhythm {
        onsets: count as f32 / (starts.len() as f32 * HOP),
        drive: starts.iter().sum::<f32>() / (starts.len() as f32 * HOP),
        beat: around_lag(1.0),
        bar: around_lag(4.0),
    }
}
