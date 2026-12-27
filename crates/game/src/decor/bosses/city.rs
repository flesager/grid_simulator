// SPDX-License-Identifier: GPL-3.0-or-later
//! What is drawn of the bosses of the City under the Sand besides themselves.

use crate::shapes::{Part, Shape, arc, stroke};
use sim::arena::Arena;

const MOUND: [u8; 4] = [116, 104, 86, 255];
const SHADE: [u8; 4] = [70, 62, 52, 255];
const CREST: [u8; 4] = [192, 177, 150, 255];

/// The ground that swells over who digs its way, and what it leaves behind.
pub(super) fn mound(arena: &Arena) -> Vec<Part> {
    let Some(((x, y), _)) = arena.digs_at() else { return Vec::new() };
    let now = arena.tick() as f32;
    let disc = |at: (f32, f32), radius: f32, color| Part { shape: Shape::Disc(at, radius), color };
    let mut parts = vec![disc((x + 2.0, y + 3.0), 23.0, SHADE), disc((x, y), 21.0, MOUND)];
    // It cracks open as it goes.
    for k in 0..7 {
        let a = 0.9 * k as f32 + 0.3 * (0.05 * now + k as f32).sin();
        let (sin, cos) = a.sin_cos();
        let (from, to) = (4.0 + 3.0 * (0.11 * now + 2.0 * k as f32).sin(), 15.0 + 3.0 * (0.07 * now + k as f32).cos());
        parts.push(stroke((x + from * cos, y + from * sin), (x + to * cos, y + to * sin), 0.7, SHADE));
    }
    // Grains thrown aside.
    for k in 0..14 {
        let share = (0.02 * now + 0.37 * k as f32).fract();
        let (sin, cos) = (2.39 * k as f32).sin_cos();
        let far = 18.0 + 14.0 * share;
        parts.push(disc((x + far * cos, y + far * sin), 1.4 * (1.0 - share) + 0.3, CREST));
    }
    parts
}

/// Pale sand under each oasis, there or not; and the shade of what is there, and of what it throws.
pub(super) fn sand_and_shade(arena: &Arena) -> Vec<Part> {
    const PALE: [u8; 3] = [150, 138, 116];
    const DARK: [u8; 4] = [16, 13, 20, 235];
    /// How far a shade falls, to the right and down.
    const FALLS: f32 = 7.0;
    let mut parts = Vec::new();
    let shows = arena.how_much_it_shows();
    for (x, y) in arena.where_they_are() {
        for (radius, alpha) in [(62.0, 46.0), (54.0, 60.0), (46.0, 80.0)] {
            let [r, g, b] = PALE;
            let color = [r, g, b, (alpha * shows) as u8];
            parts.push(Part { shape: Shape::Disc((x, y + 4.0), radius), color });
        }
    }
    let [r, g, b, a] = DARK;
    for s in arena.structures().iter().filter(|s| s.is_of_a_boss() && !s.is_broken() && !arena.is_a_mirage(s)) {
        let (x, y) = s.position();
        let color = [r, g, b, (a as f32 * shows) as u8];
        for &(row, from, to) in s.shape().spans() {
            let (x0, x1) = ((x + from) as f32 + FALLS, (x + to) as f32 + FALLS);
            let y0 = (y + row) as f32 + FALLS;
            let shape = Shape::Fan(vec![(x0, y0), (x1, y0), (x1, y0 + 1.0), (x0, y0 + 1.0)]);
            parts.push(Part { shape, color });
        }
    }
    for p in arena.projectiles().iter().filter(|p| !p.is_air()) {
        parts.push(Part { shape: Shape::Disc((p.at.0 + 4.0, p.at.1 + 4.0), p.radius() + 0.8), color: DARK });
    }
    parts
}

/// The links of the tails of glass, thinner to the end; and the crack that runs up them.
pub(super) fn glass_tails(arena: &Arena) -> Vec<Part> {
    const GLASS: [u8; 4] = [46, 50, 60, 255];
    const EDGE: [u8; 4] = [222, 236, 236, 255];
    const CRACK: [u8; 4] = [255, 255, 255, 255];
    let mut parts = Vec::new();
    for tail in arena.glass_tails() {
        let count = tail.links.len();
        // The end first: each link lies on the one behind it.
        for (k, &((x, y), angle)) in tail.links.iter().enumerate().rev() {
            let wide = 6.0 - 2.2 * k as f32 / count as f32;
            let (sin, cos) = angle.sin_cos();
            let on = |a: f32, b: f32| (x + a * cos - b * sin, y + a * sin + b * cos);
            let link = |by: f32| {
                let (l, w) = (7.0 + by, wide + by);
                vec![on(-l, -0.6 * w), on(-0.6 * l, -w), on(0.6 * l, -w), on(l, -0.6 * w), on(l, 0.6 * w)]
                    .into_iter()
                    .chain([on(0.6 * l, w), on(-0.6 * l, w), on(-l, 0.6 * w)])
                    .collect::<Vec<_>>()
            };
            parts.push(Part { shape: Shape::Fan(link(0.9)), color: EDGE });
            parts.push(Part { shape: Shape::Fan(link(0.0)), color: GLASS });
            parts.push(stroke(on(-3.5, -0.5 * wide), on(3.5, -0.5 * wide), 0.5, EDGE));
            if k + tail.cracked >= count {
                for (a, b) in [((-6.0, 0.2), (-2.0, -0.4)), ((-2.0, -0.4), (1.5, 0.5)), ((1.5, 0.5), (6.0, -0.2))] {
                    parts.push(stroke(on(a.0, a.1 * wide), on(b.0, b.1 * wide), 0.8, CRACK));
                }
            }
        }
    }
    parts
}

/// Its ball: sand with its grains, that roll with it, or glass that shines while it is hot.
pub(super) fn ball(arena: &Arena) -> Vec<Part> {
    let Some((at, radius, glass)) = arena.ball() else { return Vec::new() };
    let disc = |at: (f32, f32), radius: f32, color| Part { shape: Shape::Disc(at, radius), color };
    let mut parts = Vec::new();
    if let Some(glows) = glass {
        let mix = |hot: f32, cold: f32| (cold + (hot - cold) * glows) as u8;
        let rim = [mix(255.0, 214.0), mix(214.0, 232.0), mix(170.0, 232.0), 255];
        parts.push(disc(at, radius, rim));
        parts.push(disc(at, radius - 1.2 - 1.6 * glows, [mix(120.0, 52.0), mix(84.0, 66.0), mix(62.0, 74.0), 255]));
        let on = |a: f32, b: f32| (at.0 + a * radius, at.1 + b * radius);
        parts.push(stroke(on(-0.55, 0.05), on(-0.15, -0.55), 0.9, [240, 250, 250, 210]));
        parts.push(stroke(on(-0.32, 0.12), on(-0.02, -0.32), 0.5, [240, 250, 250, 160]));
        return parts;
    }
    parts.extend([disc(at, radius, CREST), disc(at, radius - 1.0, MOUND)]);
    let turned = 0.03 * (at.0 + at.1);
    for k in 0..(radius as usize) {
        let far = (radius - 2.5) * (0.377 * (k * k) as f32 + 0.21 * k as f32).fract().sqrt();
        let (sin, cos) = (2.4 * k as f32 + turned).sin_cos();
        let color = if k % 3 == 0 { CREST } else { SHADE };
        parts.push(disc((at.0 + far * cos, at.1 + far * sin), 0.8, color));
    }
    parts
}

/// The links of a tail with a sting; and the heap that sting is stuck in, or the glass it became.
pub(super) fn stinger(arena: &Arena) -> Vec<Part> {
    const DARK: [u8; 4] = [38, 38, 48, 255];
    const EDGE: [u8; 4] = [226, 228, 236, 255];
    let mut parts = Vec::new();
    if let Some(points) = arena.tail_with_a_sting() {
        for pair in points.windows(2) {
            let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
            let far = (x1 - x0).hypot(y1 - y0).max(0.1);
            let (ux, uy) = ((x1 - x0) / far, (y1 - y0) / far);
            let (from, to) = ((x0 + 9.0 * ux, y0 + 9.0 * uy), (x1 - 9.0 * ux, y1 - 9.0 * uy));
            if far > 19.0 {
                parts.push(stroke(from, to, 6.4, EDGE));
                parts.push(stroke(from, to, 5.2, DARK));
                let aside = |p: (f32, f32), by: f32| (p.0 - by * uy, p.1 + by * ux);
                parts.push(stroke(aside(from, 2.2), aside(to, 2.2), 0.5, EDGE));
                parts.push(stroke(aside(from, -2.2), aside(to, -2.2), 0.5, EDGE));
            }
        }
    }
    parts
}

pub(super) fn heap_round_the_sting(arena: &Arena) -> Vec<Part> {
    let Some(((x, y), took, glass)) = arena.heap_round_the_sting() else { return Vec::new() };
    let disc = |at: (f32, f32), radius: f32, color| Part { shape: Shape::Disc(at, radius), color };
    if glass {
        return vec![
            disc((x, y), 21.0, [255, 226, 190, 255]),
            disc((x, y), 18.6, [66, 78, 86, 255]),
            stroke((x - 11.0, y + 4.0), (x - 3.0, y - 9.0), 0.9, [240, 250, 250, 220]),
            stroke((x - 5.0, y + 6.0), (x + 2.0, y - 5.0), 0.5, [240, 250, 250, 170]),
        ];
    }
    let mut parts = vec![disc((x, y), 21.0, CREST), disc((x, y), 19.8, MOUND)];
    for k in 0..26 {
        let far = 18.0 * (0.377 * (k * k) as f32 + 0.21 * k as f32).fract().sqrt();
        let (sin, cos) = (2.4 * k as f32).sin_cos();
        parts.push(disc((x + far * cos, y + far * sin), 0.8, if k % 3 == 0 { CREST } else { SHADE }));
    }
    parts.push(disc((x, y), 19.8, [255, 200, 150, (170.0 * took) as u8]));
    parts
}

/// The whirl: three torn arms of sand, each at its own pace; thin once it is spent.
pub(super) fn whirl_of_sand(arena: &Arena) -> Vec<Part> {
    let Some(whirl) = arena.whirl_of_sand() else { return Vec::new() };
    let (x, y) = whirl.at;
    let now = arena.tick() as f32;
    let (reach, wide, alpha) = if whirl.thin { (34.0, 4.0, 150) } else { (50.0, 9.5, 235) };
    let mut parts = Vec::new();
    for (k, pace) in [1.0, 0.85, 1.2].into_iter().enumerate() {
        let turned = 0.021 * pace * now + 2.1 * k as f32;
        let point = |share: f32, aside: f32| {
            let far = 7.0 + (reach - 7.0) * share;
            let (sin, cos) = (turned - 2.6 * share).sin_cos();
            (x + (far + aside) * cos, y + (far + aside) * sin)
        };
        const STEPS: usize = 14;
        for n in 0..STEPS {
            let (a, b) = (n as f32 / STEPS as f32, (n + 1) as f32 / STEPS as f32);
            // Wider in its middle, ragged outside.
            let half = |s: f32| wide * (1.0 - (2.0 * s - 0.9).powi(2)).max(0.16);
            let torn = |s: f32, n: usize| half(s) * if n.is_multiple_of(2) { 1.35 } else { 0.8 };
            let quad = |by: f32| {
                vec![
                    point(a, -half(a) - by),
                    point(b, -half(b) - by),
                    point(b, torn(b, n + 1) + by),
                    point(a, torn(a, n) + by),
                ]
            };
            let ([r, g, b0, _], [r2, g2, b2, _]) = (CREST, MOUND);
            // It reddens as it takes the heat in.
            let hot = |v: u8, to: f32| (v as f32 + (to - v as f32) * 0.7 * whirl.heat) as u8;
            parts.push(Part { shape: Shape::Fan(quad(0.9)), color: [r, g, b0, alpha] });
            parts.push(Part {
                shape: Shape::Fan(quad(0.0)),
                color: [hot(r2, 255.0), hot(g2, 150.0), hot(b2, 90.0), alpha],
            });
            if n % 3 == 1 {
                parts.push(stroke(point(a, 0.0), point(b, 0.0), 0.5, SHADE));
            }
        }
    }
    parts
}

/// The light that goes brown as a wall of wind gathers, the way it will go, the gap in it; then the
/// wall itself.
pub(super) fn gust(arena: &Arena) -> Vec<Part> {
    let (Some(gust), Some((x0, y0, x1, y1))) = (arena.wall_of_wind(), arena.room_of_the_boss()) else {
        return Vec::new();
    };
    let (x0, y0, x1, y1) = (x0 as f32, y0 as f32, x1 as f32, y1 as f32);
    let now = arena.tick() as f32;
    let (middle, half) = (gust.gap.0, gust.gap.1 / 2.0);
    let rect =
        |a: f32, b: f32, c: f32, d: f32, color| Part { shape: Shape::Fan(vec![(a, b), (c, b), (c, d), (a, d)]), color };
    let bands = [(y0, middle - half), (middle + half, y1)];
    let mut parts = Vec::new();
    match gust.front {
        None => {
            // All but the gap goes brown, and runs that way.
            for (top, bottom) in bands {
                parts.push(rect(x0, top, x1, bottom, [150, 104, 52, (70.0 * gust.gathers) as u8]));
                let rows = ((bottom - top) / 9.0) as usize;
                for k in 0..rows {
                    let y = top + 9.0 * (k as f32 + 0.5);
                    let share = (0.004 * now * (1.0 + 0.3 * (k % 3) as f32) + 0.37 * k as f32).fract();
                    let share = if gust.way > 0.0 { share } else { 1.0 - share };
                    let x = x0 + (x1 - x0 - 26.0) * share;
                    let color = [230, 200, 150, (60.0 + 120.0 * gust.gathers) as u8];
                    parts.push(stroke((x, y), (x + 26.0, y), 0.6, color));
                }
            }
            for y in [middle - half, middle + half] {
                parts.push(stroke((x0, y), (x1, y), 0.7, [255, 240, 200, (200.0 * gust.gathers) as u8]));
            }
        }
        Some(front) => {
            for (top, bottom) in bands {
                for (back, alpha) in [(0.0, 235), (14.0, 150), (28.0, 80), (42.0, 40)] {
                    let (a, b) = (front - gust.way * back, front - gust.way * (back + 14.0));
                    let (a, b) = (a.min(b).clamp(x0, x1), a.max(b).clamp(x0, x1));
                    let [r, g, b0, _] = MOUND;
                    parts.push(rect(a, top, b, bottom, [r + 30, g + 26, b0 + 14, alpha]));
                }
                let rows = ((bottom - top) / 6.0) as usize;
                for k in 0..rows {
                    let y = top + 6.0 * (k as f32 + 0.5);
                    let back = 50.0 * (0.03 * now + 0.37 * k as f32).fract();
                    let x = (front - gust.way * back).clamp(x0, x1);
                    let to = (x - gust.way * 12.0).clamp(x0, x1);
                    parts.push(stroke((x, y), (to, y), 0.6, CREST));
                }
            }
        }
    }
    parts
}

/// The glow of the bells, the crack that runs in them, the sand that fills one.
pub(super) fn bells(arena: &Arena) -> Vec<Part> {
    let mut parts = Vec::new();
    for bell in arena.bells() {
        let (x, y) = bell.at;
        if bell.fills > 0.0 {
            // From the bottom up.
            let inside = bell.radius - 5.0;
            for k in 0..(2.0 * inside * bell.fills) as usize {
                let dy = inside - k as f32;
                let half = (inside * inside - dy * dy).max(0.0).sqrt();
                parts.push(stroke((x - half, y + dy), (x + half, y + dy), 0.55, [MOUND[0], MOUND[1], MOUND[2], 190]));
            }
        }
        if bell.glows > 0.02 {
            let a = (60.0 + 190.0 * bell.glows) as u8;
            arc(
                (x, y),
                bell.radius + 0.8,
                (0.0, std::f32::consts::TAU),
                0.5 + 1.4 * bell.glows,
                [255, 214, 170, a],
                &mut parts,
            );
        }
        for k in 0..(9.0 * bell.cracks) as usize {
            let (sin, cos) = (2.4 * k as f32).sin_cos();
            let (from, to) = (bell.radius - 6.0, bell.radius + 1.0);
            parts.push(stroke(
                (x + from * cos, y + from * sin),
                (x + to * cos, y + to * sin),
                0.7,
                [255, 255, 255, 230],
            ));
        }
    }
    parts
}
