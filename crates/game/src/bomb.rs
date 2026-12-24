// SPDX-License-Identifier: GPL-3.0-or-later
//! How the player's bomb looks: electricity of all the colors that crawls out
//! of it, round the rock, brighter and brighter; then a white flash, rings that run
//! out of it, and the colors washing over the screen one after the other, all of it
//! shaking. Shared by the window and the `snapshot` tool.

use sim::arena::Arena;
use sim::tuning::{BOMB_REACH, SHOT_LEVELS, VIOLET};

use crate::colors::shot_color;
use crate::shapes::{Part, Shape, arc, line};

/// The ticks an arc keeps its shape before it jumps to another.
const FLICKER: u64 = 5;
/// How far a jump takes the middle of a piece off its way, in cells.
const JUMP: f32 = 2.4;
/// The width of an arc, in cells: a single one, and how much more for each that
/// shares its way.
const THIN: f32 = 0.6;
const THICK: f32 = 0.4;
/// The widest its glow gets: wider than its pieces are long, they would show.
const GLOW: f32 = 7.0;
/// The share of the discharge the white flash lasts; the colors share the rest.
const FLASH: f32 = 0.24;
/// How opaque the flash and the washes are at their brightest.
const FLASH_ALPHA: f32 = 1.0;
const WASH_ALPHA: f32 = 0.72;
/// How opaque its glimmers get as it grows.
const GLIMMER_ALPHA: f32 = 0.3;
/// How far the view shakes, in cells: just before it goes off, and as it does.
const TREMBLES: f32 = 1.2;
const SHAKES: f32 = 6.0;
/// How many rings run out of it, and how far, in cells: as far as it strikes.
const RINGS: usize = 4;
const RINGS_REACH: f32 = BOMB_REACH;

const WHITE: [u8; 4] = [255, 255, 255, 255];

/// Its four colors: blue, green, red, violet.
fn hue(color: usize) -> [u8; 4] {
    let [blue, green, red] = SHOT_LEVELS;
    shot_color([blue, green, red, VIOLET][color % 4])
}

fn with_alpha([r, g, b, _]: [u8; 4], alpha: f32) -> [u8; 4] {
    [r, g, b, (alpha.clamp(0.0, 1.0) * 255.0) as u8]
}

/// A number from -1 to 1 that looks drawn at random, always the same for the
/// same two.
fn noise(a: u64, b: u64) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ b.wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    h = (h ^ (h >> 29)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    ((h ^ (h >> 32)) & 0xFFFF) as f32 / 32_767.5 - 1.0
}

/// The arcs of the bomb under way, first part first: a glow, the color, a white
/// core that grows as they do. Nothing when there is none.
pub fn look(arena: &Arena) -> Vec<Part> {
    let Some(bomb) = arena.bomb() else { return Vec::new() };
    let tick = arena.tick();
    let grown = bomb.growth(tick);
    // All ablaze, then fading.
    let discharge = bomb.discharge(tick);
    let power = discharge.map_or(0.25 + 0.75 * grown, |d| 3.2 * (1.0 - d));
    let shown = |far: f32| far <= grown || discharge.is_some();
    let jump = tick / FLICKER;
    let (mut glows, mut colors, mut cores) = (Vec::new(), Vec::new(), Vec::new());
    for (k, arc) in bomb.arcs().iter().enumerate().filter(|(_, a)| shown(a.far)) {
        let k = k as u64;
        // Some go out for an instant.
        if noise(k, jump ^ 0x55) > 0.55 + 0.4 * power {
            continue;
        }
        let ((ax, ay), (bx, by)) = (arc.from, arc.to);
        let middle = ((ax + bx) / 2.0 + JUMP * noise(3 * k, jump), (ay + by) / 2.0 + JUMP * noise(3 * k + 1, jump));
        let wide = (THIN + THICK * (arc.weight as f32).sqrt()) * (0.6 + power);
        let color = hue(arc.color + if discharge.is_some() { jump as usize } else { 0 });
        for (from, to) in [(arc.from, middle), (middle, arc.to)] {
            glows.push(line(from, to, (4.5 * wide).min(GLOW), with_alpha(color, 0.16 * power)));
            colors.push(line(from, to, wide, with_alpha(color, 0.5 + 0.5 * power)));
            cores.push(line(from, to, 0.4 * wide, with_alpha(WHITE, 0.3 + 0.7 * power)));
        }
        // Sparks where it is getting to.
        if discharge.is_none() && grown - arc.far < 0.05 {
            cores.push(Part { shape: Shape::Disc(arc.to, 0.7 + 0.8 * power), color: WHITE });
        }
    }
    // Once it goes off, rings that run out of it, one of each color.
    for k in 0..RINGS {
        let Some(gone) = discharge.map(|d| (d - 0.1 * k as f32) / 0.6).filter(|g| (0.0..1.0).contains(g)) else {
            continue;
        };
        let (radius, left) = (RINGS_REACH * gone.sqrt(), 1.0 - gone);
        let all = (0.0, std::f32::consts::TAU);
        arc(bomb.at(), radius, all, 1.0 + 6.0 * left, with_alpha(hue(k), 0.7 * left), &mut colors);
        arc(bomb.at(), radius, all, 0.5 + 1.8 * left, with_alpha(WHITE, left), &mut cores);
    }
    // The bomb itself, until it goes off.
    if discharge.is_none() {
        let r = 3.0 + 2.5 * grown + 0.6 * noise(7, jump);
        cores.push(Part { shape: Shape::Disc(bomb.at(), r + 1.2), color: hue(jump as usize) });
        cores.push(Part { shape: Shape::Disc(bomb.at(), r), color: WHITE });
    }
    glows.into_iter().chain(colors).chain(cores).collect()
}

/// The light it throws over the whole view, if any: glimmers as it grows, a
/// white flash as it goes off, then each color in turn.
pub fn glare(arena: &Arena) -> Option<[u8; 4]> {
    let bomb = arena.bomb()?;
    let tick = arena.tick();
    let Some(discharge) = bomb.discharge(tick) else {
        let grown = bomb.growth(tick);
        return Some(with_alpha(hue((tick / 24) as usize), GLIMMER_ALPHA * grown * grown));
    };
    if discharge < FLASH {
        return Some(with_alpha(WHITE, FLASH_ALPHA * (1.0 - 0.6 * discharge / FLASH)));
    }
    // Four washes, each fading as the next one comes.
    let along = (discharge - FLASH) / (1.0 - FLASH) * 4.0;
    let (color, left) = (along as usize, 1.0 - along.fract());
    (discharge < 1.0).then(|| with_alpha(hue(color), WASH_ALPHA * left * (1.0 - 0.6 * discharge)))
}

/// How far it shakes the view now, in cells: it trembles as it grows, and jolts as it
/// goes off.
pub fn shake(arena: &Arena) -> (f32, f32) {
    let Some(bomb) = arena.bomb() else { return (0.0, 0.0) };
    let tick = arena.tick();
    let far = match bomb.discharge(tick) {
        None => TREMBLES * bomb.growth(tick).powi(3),
        Some(d) => SHAKES * (1.0 - d) * (1.0 - d),
    };
    // From one side to the other every few ticks, smoothly.
    let t = tick as f32;
    (far * (t * 0.55).sin(), far * (t * 0.43 + 1.0).sin())
}

/// What shows a bomb left, in the overlay: discs around a center, first one
/// first (radius, as a share of its size, and color).
pub fn icon(number: usize) -> [(f32, [u8; 4]); 3] {
    [(1.0, [10, 10, 16, 255]), (0.82, hue(number)), (0.42, WHITE)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::arena::Input;
    use sim::tuning::{BOMB_BURNS, BOMB_GROWS};

    #[test]
    fn it_grows_flashes_washes_in_four_colors_then_is_gone() {
        let mut a = Arena::with_layout((240.0, 150.0), &[]);
        assert!(look(&a).is_empty() && glare(&a).is_none());
        a.step(Input { bomb: true, ..Input::default() });
        let (mut sizes, mut washes, mut brightest) = (Vec::new(), std::collections::BTreeSet::new(), 0);
        let mut jolt = 0.0;
        for t in 0..BOMB_GROWS + BOMB_BURNS + 2 {
            if t % 40 == 0 && t < BOMB_GROWS {
                sizes.push(look(&a).len());
            }
            if let (Some([r, g, b, alpha]), Some(true)) = (glare(&a), a.bomb().map(|b| b.discharge(a.tick()).is_some()))
            {
                brightest = brightest.max(alpha);
                washes.insert([r, g, b]);
            }
            let (x, y) = shake(&a);
            jolt = f32::max(jolt, x.hypot(y));
            a.step(Input::default());
        }
        assert!(sizes.is_sorted() && sizes[0] < sizes[3], "{sizes:?}");
        assert_eq!(washes.len(), 5, "white and the four colors: {washes:?}");
        assert!(brightest > 200);
        assert!(jolt > 3.0, "the view shakes: {jolt}");
        assert!(look(&a).is_empty() && glare(&a).is_none() && shake(&a) == (0.0, 0.0), "nothing is left of it");
    }
}
