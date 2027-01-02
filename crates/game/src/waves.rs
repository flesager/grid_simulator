// SPDX-License-Identifier: GPL-3.0-or-later
//! How the waves look: shock fronts, white hot, with a tail of their color behind, that tears as the fight
//! gets fast (see `soundtrack::Soundtrack::tension`).
//!
//! The processor only says what passes in each cell (see `row`); the graphics card draws it for each pixel of
//! the screen (`waves.glsl`). `Sheet::color` is the same drawing, line for line, for the pictures made without
//! a screen.

use crate::colors::{Palette, WavePainter, ZERO, palette};
use std::sync::atomic::{AtomicBool, Ordering};

use sim::SPEED;
use sim::arena::{Arena, Passing};

/// What draws the waves on the graphics card, and what it must be told (see there).
pub const VERTEX: &str = "#version 100
attribute vec3 position;
attribute vec2 texcoord;
varying vec2 uv;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    uv = texcoord;
}";
pub const FRAGMENT: &str = include_str!("waves.glsl");

/// A wave this high is as strong as it can look.
const FULL: f32 = 0.22;
/// How bright the halo is, in calm waves and in torn ones.
const HALO: (f32, f32) = (0.55, 1.3);

/// Whether they shine and tear (a setting): what weighs on a small graphics card.
static EFFECTS: AtomicBool = AtomicBool::new(true);

/// Has them shine and tear from now on, or not.
pub fn set_effects(on: bool) {
    EFFECTS.store(on, Ordering::Relaxed);
}

/// How the waves are drawn now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// How torn they are, from 0 to 1, how bright their halo is, and how thick their white front.
    pub torn: f32,
    pub halo: f32,
    pub front: f32,
}

impl Look {
    /// That of a fight this tense, from 0 to 1; without effects, only the fronts and their tails.
    pub fn of(tension: f32) -> Self {
        let look = if EFFECTS.load(Ordering::Relaxed) {
            Self::shining(tension)
        } else {
            Self { torn: 0.0, halo: 0.0, front: 1.0 }
        };
        // Paler, the colors of the other palette need more room next to white.
        Self { front: if palette() == Palette::ColorBlind { 0.6 } else { 1.0 }, ..look }
    }

    fn shining(tension: f32) -> Self {
        let torn = smooth(0.12, 0.9, tension);
        Self { torn, halo: HALO.0 + (HALO.1 - HALO.0) * torn, front: 1.0 }
    }
}

/// Says what passes in the map cells of row `y` from column `left` on. The first half of `pixels` has where
/// each is in its wave (cosine and sine), how strong that is, and whether there is a wave at all, which is not so in a wall;
/// the second half its color, and the same.
pub fn row(painter: &WavePainter, arena: &Arena, y: usize, left: usize, pixels: &mut [[u8; 4]]) {
    let wide = pixels.len() / 2;
    let (shapes, colors) = pixels.split_at_mut(wide);
    shapes.fill([0; 4]);
    colors.fill([0; 4]);
    arena.waves_in_row(y, (left, left + wide), |x, wave| {
        shapes[x - left] = shape(wave);
        let [r, g, b] = painter.vivid(wave.wavelength);
        colors[x - left] = [r, g, b, 255];
    });
}

fn shape(Passing { value, speed, height, wavelength }: Passing) -> [u8; 4] {
    // What rises is before its crest. Of a steady wave, this turns as evenly as it passes.
    let (x, y) = (value, -speed * wavelength / (std::f32::consts::TAU * SPEED));
    let far = x.hypot(y).max(height).max(1e-6);
    let signed = |v: f32| (128.5 + 127.0 * v / far) as u8;
    [signed(x), signed(y), (255.5 * (height / FULL).min(1.0).sqrt()) as u8, 255]
}

/// What `row` said of a part of the map.
pub struct Sheet<'a> {
    /// Rows of both halves.
    pub pixels: &'a [[u8; 4]],
    /// How many cells it is wide and high.
    pub cells: (usize, usize),
    /// The map cell of its top left corner.
    pub corner: (usize, usize),
}

type Two = [f32; 2];

impl Sheet<'_> {
    /// What the graphics card shows at a point of it, in cells from its corner.
    pub fn color(&self, p: (f32, f32), look: Look) -> [u8; 4] {
        let p = [p.0, p.1];
        let m = [p[0] + self.corner.0 as f32, p[1] + self.corner.1 as f32];
        let mut light = ZERO.map(|c| c / 255.0);
        let wave = self.wave(p);
        let power = strength(wave);
        if power > 0.0 {
            let color = self.hue(p);
            let phase = wave[1].atan2(wave[0] + 1e-5);
            let edge = smooth(-1.33, -1.22, phase);
            let thick = 0.55 * look.front * (0.35 + 0.65 * smooth(0.3, 1.0, power));
            let mut white = edge * (1.0 - smooth(-1.22 + thick, -1.0 + 1.5 * thick, phase)) * smooth(0.25, 0.7, power);
            let mut tail = edge * (1.0 - smooth(-0.3, 1.9, phase));
            if look.torn > 0.0 {
                let streak = streaks(m, self.heading(p, [wave[0], wave[1]]));
                let end = mix(1.9, -0.2 + 3.2 * streak, look.torn);
                let flames = edge * (1.0 - smooth(end - 1.0, end, phase)) * (0.25 + 1.1 * streak);
                tail = mix(tail, flames, look.torn * smooth(-0.9, 0.1, phase));
                let threads = smooth(0.72, 0.95, streak) * smooth(0.4, 1.0, look.torn);
                white = white.max(threads * edge * (1.0 - smooth(-0.6, 0.9, phase)) * smooth(0.4, 0.8, power));
            }
            light = [0, 1, 2].map(|k| mix(light[k], color[k], (power * tail).min(1.0)));
            let white = white.min(1.0);
            let cold = (1.6 * color[2] / color[0].max(0.01)).clamp(0.0, 1.0);
            let heat = [white, white.powf(1.3), white.powf(mix(2.6, 1.0, cold))];
            light = [0, 1, 2].map(|k| mix(light[k], 1.0, heat[k]));
        }
        if look.halo > 0.0 {
            let glow = self.glow(p);
            light = [0, 1, 2].map(|k| light[k] + look.halo * glow[k]);
        }
        let [r, g, b] = light.map(|c| (255.0 * c.clamp(0.0, 1.0)).round() as u8);
        [r, g, b, 255]
    }

    /// A point of one of its halves, between the middles of four cells, as a texture is read.
    fn read(&self, half: usize, p: Two) -> [f32; 4] {
        let (w, h) = self.cells;
        let (x, y) = (p[0].clamp(0.5, w as f32 - 0.5) - 0.5, p[1].clamp(0.5, h as f32 - 0.5) - 0.5);
        let (i, j, fx, fy) = (x as usize, y as usize, x.fract(), y.fract());
        let at = |i: usize, j: usize| self.pixels[j.min(h - 1) * 2 * w + half * w + i.min(w - 1)];
        let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
        [0, 1, 2, 3].map(|k| {
            let [a, b, c, d] = [a, b, c, d].map(|t| t[k] as f32 / 255.0);
            mix(mix(a, b, fx), mix(c, d, fx), fy)
        })
    }

    fn hue(&self, p: Two) -> [f32; 3] {
        let [r, g, b, a] = self.read(1, p);
        [r, g, b].map(|c| c / a.max(0.004))
    }

    fn wave(&self, p: Two) -> [f32; 3] {
        let weights = p.map(|v| {
            let f = (v - 0.5) - (v - 0.5).floor();
            let (i, g) = ((v - 0.5).floor(), 1.0 - f);
            let (w0, w3) = (g * g * g / 6.0, f * f * f / 6.0);
            let (w1, w2) = (2.0 / 3.0 - 0.5 * f * f * (2.0 - f), 2.0 / 3.0 - 0.5 * g * g * (2.0 - g));
            let (a, b) = (w0 + w1, w2 + w3);
            [(a, i - 0.5 + w1 / a), (b, i + 1.5 + w3 / b)]
        });
        let mut s = [0.0; 4];
        for (by, y) in weights[1] {
            for (bx, x) in weights[0] {
                let read = self.read(0, [x, y]);
                s = [0, 1, 2, 3].map(|k| s[k] + bx * by * read[k]);
            }
        }
        let open = s[3].max(0.25);
        [turned(s[0], s[3]) / open, turned(s[1], s[3]) / open, s[2] * smooth(0.12, 0.3, s[3]) / open]
    }

    fn turn(&self, p: Two) -> Two {
        let s = self.read(0, p);
        [turned(s[0], s[3]), turned(s[1], s[3])]
    }

    fn heading(&self, p: Two, here: Two) -> Two {
        let [x, y] = p;
        let ahead = |to: Two, from: Two| {
            let (to, from) = (self.turn(to), self.turn(from));
            here[0] * (to[1] - from[1]) - here[1] * (to[0] - from[0])
        };
        let way = [ahead([x + 1.5, y], [x - 1.5, y]), ahead([x, y + 1.5], [x, y - 1.5])];
        let long = way[0].hypot(way[1]).max(0.001);
        way.map(|v| v / long)
    }

    fn heat(&self, p: Two) -> f32 {
        let s = self.read(0, p);
        let (x, y) = (turned(s[0], s[3]), turned(s[1], s[3]));
        1.5 * s[2] * s[2] * (x * 0.95 + y * 0.31).max(0.0) * (x * 0.62 - y * 0.78).max(0.0)
    }

    fn glow(&self, p: Two) -> [f32; 3] {
        let mut sum = [0.0; 3];
        for k in 0..12 {
            let (turn, far) = (2.39996 * k as f32, 0.8 + 1.5 * (k as f32 + 0.5).sqrt());
            let q = [p[0] + far * turn.cos(), p[1] + far * turn.sin()];
            let heat = self.heat(q);
            if heat > 0.0 {
                let hue = self.hue(q);
                sum = [0, 1, 2].map(|k| sum[k] + heat * hue[k] / 12.0);
            }
        }
        sum
    }
}

/// A cosine or a sine as `shape` wrote it, where so much is open.
fn turned(v: f32, open: f32) -> f32 {
    (v - open * 128.0 / 255.0) * 255.0 / 127.0
}

fn strength(wave: [f32; 3]) -> f32 {
    wave[2].min(1.0) * smooth(0.22, 0.5, wave[2]) * smooth(0.2, 0.55, wave[0].hypot(wave[1]))
}

fn hash([x, y]: Two) -> f32 {
    let q = [x, y, x].map(|v| (v * 0.1031).rem_euclid(1.0));
    let more = q[0] * (q[1] + 33.33) + q[1] * (q[2] + 33.33) + q[2] * (q[0] + 33.33);
    let q = q.map(|v| v + more);
    ((q[0] + q[1]) * q[2]).rem_euclid(1.0)
}

fn noise(p: Two) -> f32 {
    let [x, y] = p.map(f32::floor);
    let [fx, fy] = [p[0] - x, p[1] - y].map(|f| f * f * (3.0 - 2.0 * f));
    let row = |y: f32| mix(hash([x, y]), hash([x + 1.0, y]), fx);
    mix(row(y), row(y + 1.0), fy)
}

fn streaks(m: Two, way: Two) -> f32 {
    let at = |k: i32| [0, 1].map(|i| (m[i] + (2.2 * k as f32 - 6.6) * way[i]) / 2.4);
    smooth(0.34, 0.66, (0..7).map(|k| noise(at(k))).sum::<f32>() / 7.0)
}

fn mix(a: f32, b: f32, by: f32) -> f32 {
    a + (b - a) * by
}

fn smooth(from: f32, to: f32, v: f32) -> f32 {
    let t = ((v - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A steady wave of this length and height that goes to the right, over 160 by 20 cells.
    fn steady(wavelength: f32, height: f32) -> Vec<[u8; 4]> {
        let turn = std::f32::consts::TAU / wavelength;
        let cell = |x: usize| {
            let phase = turn * x as f32;
            // It is where it will be to the right: cos(k x - w t), and its speed.
            let (value, speed) = (height * phase.cos(), height * turn * SPEED * phase.sin());
            shape(Passing { value, speed, height, wavelength })
        };
        let [r, g, b] = WavePainter::new().vivid(wavelength);
        let row = (0..160).map(cell).chain((0..160).map(|_| [r, g, b, 255])).collect::<Vec<_>>();
        row.repeat(20)
    }

    fn look(pixels: &[[u8; 4]], look: Look) -> Vec<[u8; 4]> {
        let sheet = Sheet { pixels, cells: (160, 20), corner: (100, 100) };
        (0..8 * 140).map(|x| sheet.color((10.0 + x as f32 / 8.0, 10.0), look)).collect()
    }

    fn sum(c: [u8; 4]) -> u32 {
        c[..3].iter().map(|&c| c as u32).sum()
    }

    #[test]
    fn a_wave_has_a_sharp_white_front_and_its_color_behind() {
        for wavelength in [15.0, 36.0, 66.0] {
            let drawn = look(&steady(wavelength, 0.3), Look { torn: 0.0, halo: 0.0, front: 1.0 });
            let white = drawn.iter().rposition(|&c| sum(c) > 600).expect("a white front");
            // Ahead of it, to the right, the ground is there within a tenth of the wave.
            let ahead = white + (0.1 * wavelength * 8.0) as usize;
            assert!(drawn.get(ahead).is_none_or(|&c| sum(c) < 120), "{wavelength}: {:?}", drawn.get(ahead));
            let [r, g, b] = WavePainter::new().vivid(wavelength).map(i32::from);
            let near = |c: &[u8; 4]| (c[0] as i32 - r).abs() + (c[1] as i32 - g).abs() + (c[2] as i32 - b).abs();
            assert!(drawn[..white].iter().map(near).min().unwrap() < 60, "{wavelength}: its color is behind");
        }
    }

    #[test]
    fn tearing_leaves_the_front_as_it_is() {
        let pixels = steady(36.0, 0.3);
        let of = |torn| look(&pixels, Look { torn, halo: 0.0, front: 1.0 });
        let (calm, torn) = (of(0.0), of(1.0));
        let fronts = calm.iter().zip(&torn).filter(|(c, _)| sum(**c) > 690);
        assert!(fronts.clone().count() > 5 && fronts.clone().all(|(c, t)| sum(*t) + 30 > sum(*c)));
        assert!(calm.iter().zip(&torn).any(|(c, t)| sum(*c).abs_diff(sum(*t)) > 100), "the tail tears");
    }

    /// The snapshots, and all the tests here, only know the drawing in Rust.
    #[test]
    fn the_graphics_card_draws_the_same() {
        let sum = FRAGMENT.lines().flat_map(|line| line.trim_end().bytes().chain([b'\n']));
        let print = sum.fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
        assert_eq!(
            print, 0x317c_d7f0_1ad5_83e7,
            "waves.glsl changed: change `Sheet::color` the same way, then this number to {print:#x}"
        );
    }

    #[test]
    fn nothing_shows_where_no_wave_passes() {
        let ground = [[10, 10, 16, 255]];
        for torn in [0.0, 1.0] {
            assert!(
                look(&vec![[0; 4]; 320 * 20], Look { torn, halo: 1.0, front: 1.0 }).iter().all(|c| ground.contains(c))
            );
        }
    }

    #[test]
    fn nothing_from_red_to_violet_is_pink() {
        // A red a little cold is no pink, nor is a dark plum.
        let is_pink = |c: &[u8; 4]| {
            let [r, g, b, _] = c.map(i32::from);
            r > 200 && b > g + 60 && b < r - 20
        };
        for (wavelength, torn) in (60..=96).flat_map(|w| [(w as f32, 0.0), (w as f32, 1.0)]) {
            let drawn = look(&steady(wavelength, 0.3), Look::shining(torn));
            // But for a sliver, half a cell wide, where a front turns white.
            let (pink, lit) =
                (drawn.iter().filter(|c| is_pink(c)).count(), drawn.iter().filter(|c| sum(**c) > 150).count());
            assert!(50 * pink <= lit, "{wavelength}: {pink} of {lit}");
        }
    }

    #[test]
    fn the_halo_does_not_hide_which_way_a_wave_goes() {
        let pixels = steady(36.0, 0.3);
        let of = |torn| look(&pixels, Look::shining(torn));
        for drawn in [of(0.0), of(1.0)] {
            let white = drawn[..8 * 130].iter().rposition(|&c| sum(c) > 600).expect("a white front");
            let (ahead, behind) = (drawn[white + 8 * 4], drawn[white - 8 * 4]);
            assert!(3 * sum(ahead) < 2 * sum(behind), "{ahead:?} ahead, {behind:?} behind");
        }
    }

    #[test]
    fn they_tear_with_the_fight() {
        assert_eq!(Look::shining(0.0).torn, 0.0);
        let of = [0.2, 0.5, 0.8].map(Look::shining);
        assert!(of[0].torn < of[1].torn && of[1].torn < of[2].torn && of[0].halo < of[2].halo);
        assert_eq!(Look::shining(1.0).torn, 1.0);
    }
}
