// SPDX-License-Identifier: GPL-3.0-or-later
//! Measures the music, situation by situation: how loud, how bright, any
//! click, what it costs.

use std::f32::consts::TAU;
use std::time::Instant;

use music::{BossState, Color, Layer, Music, Scene};

use crate::RATE;
use crate::story::{Chapter, Fight, QUIET, Story};

/// Seconds each situation is measured for, once it has settled.
const MEASURED: f32 = 24.0;
const SETTLES: f32 = 10.0;

/// A second-order filter.
#[derive(Clone, Copy)]
struct Biquad {
    b: [f32; 3],
    a: [f32; 2],
    z: [f32; 2],
}

impl Biquad {
    fn new(b: [f32; 3], a: [f32; 2]) -> Self {
        Self { b, a, z: [0.0; 2] }
    }

    /// A Butterworth filter, low-pass or high-pass.
    fn pass(high: bool, cutoff: f32) -> Self {
        let w = TAU * cutoff / RATE as f32;
        let (cos, alpha) = (w.cos(), w.sin() / std::f32::consts::SQRT_2);
        let a0 = 1.0 + alpha;
        let side = if high { (1.0 + cos) / 2.0 } else { (1.0 - cos) / 2.0 } / a0;
        let middle = if high { -2.0 * side } else { 2.0 * side };
        Self::new([side, middle, side], [-2.0 * cos / a0, (1.0 - alpha) / a0])
    }

    fn run(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}

/// The ear's weighting, at 48 kHz (ITU-R BS.1770).
fn ear() -> [Biquad; 2] {
    [
        Biquad::new([1.535_124_9, -2.691_696_2, 1.198_392_8], [-1.690_659_3, 0.732_480_8]),
        Biquad::new([1.0, -2.0, 1.0], [-1.990_047_5, 0.990_072_2]),
    ]
}

fn decibels(power: f32) -> f32 {
    10.0 * power.max(1e-12).log10()
}

struct Measure {
    /// Loudness as the ear hears it, in LUFS (without the gate).
    loudness: f32,
    /// The same through small speakers, which play nothing under 200 Hz.
    small: f32,
    /// The loudest tenth of a second, and the largest rise from the half
    /// second before it.
    rise: f32,
    peak: f32,
    /// Share of the power under 120 Hz, up to 500, 2000, 6000, and over.
    bands: [f32; 5],
    /// The largest jump over 14 kHz, where nothing should be: a click.
    click: f32,
    /// The most the limiter turned it down.
    limited: f32,
    cost: f32,
}

/// Measures a situation, the layers `keep` takes playing alone.
fn measure(chapter: &Chapter, seed: u64, keep: impl Fn(Layer) -> bool) -> Measure {
    let mut music = Music::new(seed, RATE);
    for layer in Layer::ALL {
        music.set_layer(layer, if keep(layer) { 1.0 } else { 0.0 });
    }
    let calm = Chapter { seconds: 8.0, level: chapter.level, scene: chapter.scene, ..QUIET };
    Story::new(&calm).play(&mut music, RATE, |_, _| {});
    let mut samples = Vec::new();
    let all = Chapter { seconds: SETTLES + MEASURED, ..chapter.clone() };
    let mut limited = 1.0f32;
    let start = Instant::now();
    Story::new(&all).play(&mut music, RATE, |music, f| {
        samples.push(f);
        limited = limited.min(music.limited());
    });
    let cost = start.elapsed().as_secs_f32() / all.seconds;
    assert!(samples.iter().flatten().all(|v| v.is_finite()), "not a number");

    let mut weighed = Vec::with_capacity(samples.len());
    let mut ears = [ear(), ear()];
    let mut small_ears = [ear(), ear()].map(|[a, b]| [Biquad::pass(true, 200.0), Biquad::pass(true, 200.0), a, b]);
    let mut small = 0.0f64;
    let cuts = [120.0, 500.0, 2000.0, 6000.0];
    let mut splits = cuts.map(|c| [Biquad::pass(true, c), Biquad::pass(true, c)]);
    let mut lows = cuts.map(|c| [Biquad::pass(false, c), Biquad::pass(false, c)]);
    let mut clicks = [Biquad::pass(true, 14_000.0); 3];
    let (mut bands, mut click, mut peak) = ([0.0f32; 5], 0.0f32, 0.0f32);
    let settled = (SETTLES * RATE as f32) as usize;
    for (n, frame) in samples.iter().enumerate() {
        let power: f32 = (0..2).map(|s| ears[s].iter_mut().fold(frame[s], |v, f| f.run(v)).powi(2)).sum();
        weighed.push(power);
        let through: f32 = (0..2).map(|s| small_ears[s].iter_mut().fold(frame[s], |v, f| f.run(v)).powi(2)).sum();
        let mono = (frame[0] + frame[1]) / 2.0;
        let mut rest = mono;
        let mut parts = [0.0; 5];
        for k in 0..4 {
            parts[k] = lows[k].iter_mut().fold(rest, |v, f| f.run(v));
            rest = splits[k].iter_mut().fold(rest, |v, f| f.run(v));
        }
        parts[4] = rest;
        let high = clicks.iter_mut().fold(mono, |v, f| f.run(v)).abs();
        peak = peak.max(frame[0].abs()).max(frame[1].abs());
        if n > settled {
            parts.iter().enumerate().for_each(|(k, p)| bands[k] += p * p);
            click = click.max(high);
            small += f64::from(through);
        }
    }
    let mean = |s: &[f32]| s.iter().sum::<f32>() / s.len() as f32;
    let tenth = RATE as usize / 10;
    let tenths: Vec<f32> = weighed.chunks_exact(4 * tenth).map(mean).map(decibels).collect();
    let rise = tenths.windows(2).map(|w| w[1] - w[0]).fold(0.0, f32::max);
    let total: f32 = bands.iter().sum();
    Measure {
        loudness: decibels(mean(&weighed[settled..])) - 0.691,
        small: decibels((small / (samples.len() - settled) as f64) as f32) - 0.691,
        rise,
        peak,
        bands: bands.map(|b| 100.0 * b / total.max(1e-12)),
        click,
        limited,
        cost,
    }
}

/// Each situation, on its own.
fn situations() -> Vec<Chapter> {
    use Color::*;
    let enemies = |title, p| Chapter { title, enemies: (p, p), ..QUIET };
    let boss =
        |title, state, near| Chapter { title, boss: Some((1, Fight::Still(state))), near: (near, near), ..QUIET };
    let strikes = Chapter {
        title: "boss, striking",
        boss: Some((1, Fight::Strikes)),
        near: (1.0, 1.0),
        wear: (0.5, 0.5),
        ..QUIET
    };
    vec![
        Chapter { title: "menu", scene: Scene::Menu, level: 0, ..QUIET },
        Chapter { title: "calm", ..QUIET },
        Chapter { title: "blue", fires: &[Blue], ..QUIET },
        Chapter { title: "green", fires: &[Green], ..QUIET },
        Chapter { title: "red", fires: &[Red], ..QUIET },
        Chapter { title: "violet", fires: &[Violet], ..QUIET },
        enemies("enemies 0.1", 0.1),
        enemies("enemies 0.3", 0.3),
        enemies("enemies 0.5", 0.5),
        enemies("enemies 0.7", 0.7),
        enemies("enemies 1.0", 1.0),
        boss("boss asleep, near", BossState::Asleep, 1.0),
        boss("boss fighting", BossState::Fighting, 1.0),
        strikes.clone(),
        boss("boss stunned", BossState::Stunned, 1.0),
        Chapter { title: "enemies and green", enemies: (1.0, 1.0), fires: &[Green], ..QUIET },
        Chapter { title: "boss and blue", fires: &[Blue], ..strikes.clone() },
        Chapter { title: "all at once", enemies: (1.0, 1.0), fires: &Color::ALL, hull: 0.1, ..strikes },
        Chapter { title: "lost", scene: Scene::Lost, ..QUIET },
        Chapter { title: "paused", scene: Scene::Paused, ..QUIET },
    ]
}

pub fn run(seed: u64) {
    println!(
        "{:<20}{:>7}{:>7}{:>7}{:>7}{:>9}{:>9}{:>8}   <120  <500   <2k   <6k   >6k (% of power)",
        "", "LUFS", "small", "peak", "rise", "click dB", "limiter", "cost %"
    );
    let situations = situations();
    for chapter in &situations {
        let m = measure(chapter, seed, |_| true);
        // The rattle is noise, up there on purpose: clicks without it.
        let quiet = measure(chapter, seed, |l| l != Layer::Enemies);
        let title = chapter.title;
        let bands: String = m.bands.iter().map(|b| format!("{b:6.1}")).collect();
        println!(
            "{title:<20}{:>7.1}{:>7.1}{:>7.2}{:>7.1}{:>9.1}{:>9.2}{:>8.2}  {bands}",
            m.loudness,
            m.small,
            m.peak,
            m.rise,
            2.0 * decibels(quiet.click),
            m.limited,
            100.0 * m.cost
        );
    }

    println!("\nEach layer alone, LUFS:");
    let names: String = Layer::ALL.iter().map(|l| format!("{:>10}", format!("{l:?}").to_lowercase())).collect();
    println!("{:<20}{names}", "");
    for chapter in &situations {
        let loudness = |l| measure(chapter, seed, |other| other == l).loudness;
        let alone: String = Layer::ALL
            .iter()
            .map(|&l| loudness(l))
            .map(|v| if v < -60.0 { format!("{:>10}", "-") } else { format!("{v:>10.1}") })
            .collect();
        println!("{:<20}{alone}", chapter.title);
    }
}
