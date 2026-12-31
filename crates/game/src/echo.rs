// SPDX-License-Identifier: GPL-3.0-or-later
//! Echo, the creature the player steers: two heads on one tail, a voice and
//! its echo. The small blue mouth is the left cannon, the big red one the
//! right cannon; the beads of its tail are the hull points left (five at
//! most: the overlay counts those of the Konami code). Drawn from
//! art/player/echo as flat shapes, painted alike by the window and by the
//! `snapshot` tool.

use sim::arena::{Arena, Unit};
use sim::tuning::{PLAYER_HULL, UNIT_SPEED};

use crate::colors::shot_color;
use crate::hud::{BARREL, OUTLINE, PLAYER};
use crate::shapes::{Part, Shape};

/// A point: in cells of the drawing (right, back: Echo faces up), or in map
/// cells.
type Point = (f32, f32);

/// Map cells per cell of the drawing: its heads stay clear of the walls in
/// the middle of the narrowest passages. (Along a wall they overlap it: the
/// body that walls stop is smaller than the drawing.)
const SCALE: f32 = 0.8;
/// Width of the dark outline, in cells of the drawing.
const OUTLINE_WIDTH: f32 = 0.45;

const BEAD_OUTLINE: f32 = 0.35;

/// The beads of the tail, from the body: how far back, and radius. The
/// first one shows past the body.
const TAIL: [(f32, f32); 5] = [(4.9, 1.35), (6.1, 1.15), (7.2, 1.0), (8.1, 0.85), (8.9, 0.7)];
/// The lips while the cannon reloads: they light up when it is ready.
const LIPS_AT_REST: [u8; 4] = [130, 130, 142, 255];
/// How far the last bead sways, in cells: at rest, and as the tail trails
/// behind a move sideways at full speed.
const SWAY: f32 = 0.7;
const TRAIL: f32 = 2.6;
const FIN: [Point; 5] = [(3.2, 2.9), (1.5, 2.8), (1.6, 0.6), (4.2, 1.5), (5.0, 3.0)];
/// Half of the body, front to back; the other half mirrors it.
const BODY: [Point; 6] = [(0.0, -0.5), (1.6, -1.6), (3.0, -0.6), (2.5, 1.2), (1.7, 3.2), (0.0, 3.9)];

/// A head: its outline, where its mouth is and its eyes are.
struct Head {
    outline: [Point; 10],
    mouth: Point,
    mouth_size: f32,
    eyes: [Point; 2],
    eye_size: f32,
}

const HEADS: [Head; 2] = [
    Head {
        outline: [
            (-4.1, -4.1),
            (-2.9, -4.5),
            (-1.9, -3.7),
            (-1.0, -2.5),
            (-0.9, -0.9),
            (-2.1, 0.3),
            (-3.8, 0.4),
            (-4.9, -0.7),
            (-5.2, -2.2),
            (-5.1, -3.5),
        ],
        mouth: (-3.8, -3.8),
        mouth_size: 0.85,
        eyes: [(-3.6, -0.9), (-2.0, -1.6)],
        eye_size: 0.5,
    },
    Head {
        outline: [
            (4.1, -5.3),
            (5.4, -4.6),
            (5.7, -2.9),
            (5.4, -1.1),
            (4.1, 0.4),
            (2.0, 0.4),
            (0.4, -1.0),
            (0.4, -2.9),
            (1.4, -4.5),
            (2.6, -5.6),
        ],
        mouth: (3.7, -4.6),
        mouth_size: 1.05,
        eyes: [(1.75, -1.9), (3.75, -1.2)],
        eye_size: 0.62,
    },
];
/// The colored part of a head: from this share of its length, the eyes'
/// side, to its mouth.
const MUZZLE_FROM: f32 = 0.42;
/// A head sings, eyes closed and mouth wide, while more than this is left
/// of its cannon's reload.
const SINGING: f32 = 0.55;

/// The body of a dead Echo: only its two mouths keep their color.
const GONE: [u8; 4] = [70, 70, 80, 255];

/// How Echo looks at `tick`, first part first. Dead (no hull left), its body
/// fades and its two voices are left.
pub fn look(p: &Unit, tick: u64) -> Vec<Part> {
    let mut parts = Vec::new();
    let gone = p.hull() == 0;
    let skin = if gone { GONE } else { PLAYER };
    let t = tick as f32 / 180.0;
    // One point left: it trembles.
    let shiver = if p.hull() == 1 { 0.25 * (t * 60.0).sin() } else { 0.0 };
    let place = |(x, y): Point| p.along(-y * SCALE, -(x + shiver) * SCALE);
    let mut add = |shape: Shape, color| parts.push(Part { shape, color });
    let disc = |at: Point, r: f32| Shape::Disc(place(at), r * SCALE);
    let fan = |points: &[Point]| Shape::Fan(points.iter().copied().map(place).collect());

    // The tail: a bead per hull point, swaying, trailing behind the move.
    let (vx, vy) = p.velocity();
    let (ax, ay) = p.aim();
    let to_the_right = (vy * ax - vx * ay) / UNIT_SPEED;
    let beads = beads(p.hull()).iter().enumerate().map(|(k, &(back, r))| {
        let far = (k + 1) as f32 / TAIL.len() as f32;
        let sway = SWAY * (t * 7.0 - 2.5 * far).sin();
        ((far * far * (sway - TRAIL * to_the_right), back), r)
    });
    let beads: Vec<(Point, f32)> = beads.collect();
    let body: Vec<Point> = BODY.into_iter().chain(BODY.into_iter().rev().map(mirrored)).collect();
    let fins = [FIN, FIN.map(mirrored)];

    // The dark outline of all, then the shapes over it.
    for &(at, r) in &beads {
        add(disc(at, r + OUTLINE_WIDTH), OUTLINE);
    }
    for shape in fins.iter().map(|f| &f[..]).chain([&body[..]]).chain(HEADS.iter().map(|h| &h.outline[..])) {
        add(fan(&grown(shape, OUTLINE_WIDTH)), OUTLINE);
    }
    // Each bead on the one before, with its own outline: they are counted.
    for &(at, r) in &beads {
        add(disc(at, r + BEAD_OUTLINE), OUTLINE);
        add(disc(at, r), PLAYER);
    }
    for fin in &fins {
        add(fan(fin), skin);
    }
    add(fan(&body), skin);
    for (head, cannon) in HEADS.iter().zip(p.cannons()) {
        let left = cannon.reload_left(tick);
        let singing = gone || left > SINGING;
        add(fan(&grown(&head.outline, OUTLINE_WIDTH * 0.6)), OUTLINE);
        add(fan(&head.outline), skin);
        // The muzzle, dark, filled with its color as the cannon reloads.
        let muzzle = |upto: f32| slice(&head.outline, head.mouth, MUZZLE_FROM, MUZZLE_FROM + upto);
        add(fan(&muzzle(1.0)), BARREL);
        if left < 1.0 {
            add(fan(&muzzle((1.0 - left) * (1.0 - MUZZLE_FROM) + 0.02)), shot_color(cannon.wavelength()));
        }
        let mouth = head.mouth_size * if singing { 1.35 } else { 1.0 };
        add(disc(head.mouth, mouth + 0.6), OUTLINE);
        add(disc(head.mouth, mouth + 0.35), if left > 0.0 { LIPS_AT_REST } else { PLAYER });
        add(disc(head.mouth, mouth), BARREL);
        for (x, y) in head.eyes {
            if singing {
                let (w, h) = (head.eye_size * 1.2, head.eye_size * 0.4);
                add(fan(&[(x - w, y - h), (x + w, y - h), (x + w, y + h), (x - w, y + h)]), BARREL);
            } else {
                add(disc((x, y), head.eye_size), BARREL);
            }
        }
    }
    parts
}

/// One of the two voices, alone: its front up, in cells of the map.
struct Half {
    head: [Point; 10],
    mouth: (Point, f32),
    eyes: ([Point; 2], f32),
    fin: [Point; 4],
    /// Its right side.
    body: [Point; 4],
    /// How far back each bead is, and how large.
    tail: [(f32, f32); 3],
    /// How far behind its mouth its color goes.
    colored: f32,
}

const BEADS_OF_A_HALF: usize = 3;
const HALVES: [Half; 2] = [
    Half {
        head: [
            (-0.17, -4.80),
            (1.02, -4.72),
            (1.61, -3.67),
            (1.97, -2.31),
            (1.49, -0.88),
            (0.03, -0.26),
            (-1.49, -0.77),
            (-2.06, -2.11),
            (-1.80, -3.53),
            (-1.25, -4.62),
        ],
        mouth: ((0.0, -4.43), 0.85),
        eyes: ([(-0.86, -1.83), (0.78, -1.88)], 0.5),
        fin: [(1.0, 0.4), (3.5, 1.9), (3.3, 3.0), (1.0, 2.4)],
        body: [(0.0, -0.8), (1.5, 0.2), (1.3, 2.2), (0.0, 3.1)],
        tail: [(3.6, 1.05), (4.8, 0.8), (5.7, 0.6)],
        colored: 2.3,
    },
    Half {
        head: [
            (0.15, -6.48),
            (1.60, -6.22),
            (2.41, -4.69),
            (2.68, -2.89),
            (1.91, -1.06),
            (-0.09, -0.41),
            (-2.04, -1.25),
            (-2.63, -3.06),
            (-2.17, -4.89),
            (-1.37, -6.30),
        ],
        mouth: ((0.0, -5.69), 1.05),
        eyes: ([(-1.04, -2.52), (1.08, -2.47)], 0.62),
        fin: [(1.4, 0.0), (4.5, 1.9), (4.2, 3.4), (1.3, 2.6)],
        body: [(0.0, -1.2), (2.0, 0.0), (1.7, 2.6), (0.0, 3.6)],
        tail: [(4.2, 1.3), (5.6, 1.0), (6.7, 0.75)],
        colored: 2.9,
    },
];

/// One voice by itself, there, aiming that way; so much of its reload is left, so many beads.
fn half(h: &Half, (at, aim): (Point, Point), left: f32, color: [u8; 4], beads: usize) -> Vec<Part> {
    let place = |(x, y): Point| (at.0 - y * aim.0 - x * aim.1, at.1 - y * aim.1 + x * aim.0);
    let fan = |points: &[Point]| Shape::Fan(points.iter().copied().map(place).collect());
    let mirrored = |(x, y): Point| (-x, y);
    let body: Vec<Point> = h.body.into_iter().chain(h.body.into_iter().rev().map(mirrored)).collect();
    let fins = [h.fin, h.fin.map(mirrored)];
    let mut parts = Vec::new();
    let mut add = |shape: Shape, color| parts.push(Part { shape, color });
    let tail = &h.tail[..beads.min(h.tail.len())];
    for &(back, r) in tail {
        add(Shape::Disc(place((0.0, back)), r + 0.4), OUTLINE);
    }
    for shape in fins.iter().map(|f| &f[..]).chain([&body[..], &h.head[..]]) {
        add(fan(&grown(shape, 0.4)), OUTLINE);
    }
    for &(back, r) in tail {
        add(Shape::Disc(place((0.0, back)), r), PLAYER);
    }
    fins.iter().for_each(|f| add(fan(f), PLAYER));
    add(fan(&body), PLAYER);
    add(fan(&h.head), PLAYER);
    // Its color, from its mouth back, as it is ready again.
    let end = h.mouth.0.1 + h.colored;
    let muzzle: Vec<Point> = h.head.iter().map(|&(x, y)| (x, y.min(end))).collect();
    let singing = left > SINGING;
    add(fan(&muzzle), if singing { BARREL } else { color });
    let wide = h.mouth.1 * if singing { 1.35 } else { 1.0 };
    add(Shape::Disc(place(h.mouth.0), wide + 0.3), OUTLINE);
    add(Shape::Disc(place(h.mouth.0), wide), BARREL);
    for (x, y) in h.eyes.0 {
        let e = h.eyes.1;
        if singing {
            add(fan(&[(x - e, y - 0.2), (x + e, y - 0.2), (x + e, y + 0.2), (x - e, y + 0.2)]), BARREL);
        } else {
            add(Shape::Disc(place((x, y)), e), BARREL);
        }
    }
    parts
}

/// Echo as it is on the map: a mouth whose voice was taken is dark, its lips shut, its eyes too.
pub fn of(arena: &Arena) -> Vec<Part> {
    let p = arena.player();
    if let Some((at, aim)) = arena.other_half() {
        let left = p.cannons().iter().map(|c| c.reload_left(arena.tick())).collect::<Vec<_>>();
        let mut parts = half(&HALVES[1], (at, aim), left[1], shot_color(p.cannons()[1].wavelength()), BEADS_OF_A_HALF);
        // Only the small one can be hurt: its beads are the points that are left.
        let beads = (p.hull() as usize).min(BEADS_OF_A_HALF);
        parts.extend(half(&HALVES[0], ((p.x, p.y), p.aim()), left[0], shot_color(p.cannons()[0].wavelength()), beads));
        return parts;
    }
    let mut parts = look(p, arena.tick());
    let place = |(x, y): Point| p.along(-y * SCALE, -x * SCALE);
    let fan = |points: &[Point]| Shape::Fan(points.iter().copied().map(place).collect());
    for (_, head) in HEADS.iter().enumerate().filter(|(k, _)| arena.is_silent(*k)) {
        let muzzle = slice(&head.outline, head.mouth, MUZZLE_FROM, 1.0);
        parts.push(Part { shape: fan(&muzzle), color: BARREL });
        for (at, r, color) in [(head.mouth, 0.7, OUTLINE), (head.mouth, 0.35, LIPS_AT_REST)] {
            parts.push(Part { shape: Shape::Disc(place(at), (0.6 * head.mouth_size + r) * SCALE), color });
        }
        for (x, y) in head.eyes {
            let (w, h) = (head.eye_size * 1.2, head.eye_size * 0.4);
            parts.push(Part { shape: Shape::Disc(place((x, y)), head.eye_size * SCALE), color: PLAYER });
            parts.push(Part {
                shape: fan(&[(x - w, y - h), (x + w, y - h), (x + w, y + h), (x - w, y + h)]),
                color: BARREL,
            });
        }
    }
    parts
}

/// The late one: Echo hollow, its outline alone, that a blow makes faint. Whole is who one is,
/// hollow is who is late.
pub fn hollow(p: &Unit, is_out: bool) -> Vec<Part> {
    let place = |(x, y): Point| p.along(-y * SCALE, -x * SCALE);
    let disc = |at: Point, r: f32| Shape::Disc(place(at), r * SCALE);
    let fan = |points: &[Point]| Shape::Fan(points.iter().copied().map(place).collect());
    let body: Vec<Point> = BODY.into_iter().chain(BODY.into_iter().rev().map(mirrored)).collect();
    let fins = [FIN, FIN.map(mirrored)];
    let shapes = || fins.iter().map(|f| &f[..]).chain([&body[..]]).chain(HEADS.iter().map(|h| &h.outline[..]));
    let [r, g, b, _] = PLAYER;
    // The line of all of it, then what is inside, dark: one outline, not one for each part.
    let mut parts = Vec::new();
    for (more, color) in [(HOLLOW + 0.4, OUTLINE), (HOLLOW, [r, g, b, 255]), (0.0, INSIDE)] {
        let color = if is_out && more == HOLLOW { [r / 3, g / 3, b / 3, 255] } else { color };
        parts.extend(TAIL.iter().map(|&(back, r)| Part { shape: disc((0.0, back), r + more), color }));
        parts.extend(shapes().map(|s| Part { shape: fan(&grown(s, more)), color }));
    }
    parts
}

/// How thick the line of the late one is, in cells of the drawing, and what is inside.
const HOLLOW: f32 = 0.95;
const INSIDE: [u8; 4] = [14, 14, 22, 255];

/// The beads of the tail for this many hull points.
fn beads(hull: u32) -> &'static [(f32, f32)] {
    &TAIL[..hull.min(PLAYER_HULL) as usize]
}

fn mirrored((x, y): Point) -> Point {
    (-x, y)
}

fn middle(shape: &[Point]) -> Point {
    let n = shape.len() as f32;
    let sum = shape.iter().fold((0.0, 0.0), |s, p| (s.0 + p.0, s.1 + p.1));
    (sum.0 / n, sum.1 / n)
}

/// A shape `by` cells larger all around: each corner pushed away from its
/// middle.
fn grown(shape: &[Point], by: f32) -> Vec<Point> {
    let (cx, cy) = middle(shape);
    let push = |&(x, y): &Point| {
        let far = (x - cx).hypot(y - cy).max(1e-3);
        (cx + (x - cx) * (1.0 + by / far), cy + (y - cy) * (1.0 + by / far))
    };
    shape.iter().map(push).collect()
}

/// The part of a head between two shares of its length, 0 at the nape and 1
/// at the mouth.
fn slice(outline: &[Point], mouth: Point, from: f32, to: f32) -> Vec<Point> {
    // Along the axis from the head's middle to its mouth.
    let (cx, cy) = middle(outline);
    let (dx, dy) = (mouth.0 - cx, mouth.1 - cy);
    let along = |p: Point| (p.0 - cx) * dx + (p.1 - cy) * dy;
    let (low, high) = outline.iter().fold((f32::MAX, f32::MIN), |(l, h), &p| (l.min(along(p)), h.max(along(p))));
    let at = |share: f32| low + (high - low) * share;
    let kept = cut(outline, |p| along(p) - at(from));
    cut(&kept, |p| at(to) - along(p))
}

/// The part of a convex shape where `side` is positive.
fn cut(shape: &[Point], side: impl Fn(Point) -> f32) -> Vec<Point> {
    let mut kept = Vec::new();
    for (k, &a) in shape.iter().enumerate() {
        let b = shape[(k + 1) % shape.len()];
        let (sa, sb) = (side(a), side(b));
        if sa >= 0.0 {
            kept.push(a);
        }
        if (sa >= 0.0) != (sb >= 0.0) {
            let t = sa / (sa - sb);
            kept.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::arena::Input;
    use sim::map::Map;

    fn arena() -> Arena {
        Arena::from_map(&Map::one_screen((100.0, 100.0), Vec::new()))
    }

    fn reach(parts: &[Part], p: &Unit) -> f32 {
        let points = parts.iter().flat_map(|part| match &part.shape {
            Shape::Disc((x, y), r) => vec![(x + r, *y), (x - r, *y), (*x, y + r), (*x, y - r)],
            Shape::Fan(points) => points.clone(),
        });
        points.map(|(x, y)| (x - p.x).hypot(y - p.y)).fold(0.0, f32::max)
    }

    #[test]
    fn a_bead_of_the_tail_per_hull_point() {
        for (hull, count) in [(0, 0), (1, 1), (4, 4), (5, 5), (10, 5)] {
            assert_eq!(beads(hull).len(), count, "{hull} points");
        }
        // They are drawn: light discs behind the player, who aims right.
        let a = arena();
        let behind = |part: &&Part| matches!(part.shape, Shape::Disc((x, _), _) if x < a.player().x);
        let drawn = look(a.player(), 0).iter().filter(|p| p.color == PLAYER).filter(behind).count();
        assert_eq!(drawn, PLAYER_HULL as usize);
    }

    #[test]
    fn the_blue_head_is_on_the_left_the_red_one_on_the_right_both_ahead() {
        let mut a = arena();
        for aim in [(0.0, -1.0), (1.0, 0.0), (-0.6, 0.8)] {
            a.step(Input { aim, ..Input::default() });
            let p = a.player();
            for (k, side) in [(0, 1.0), (1, -1.0)] {
                let color = shot_color(p.cannons()[k].wavelength());
                let parts = look(p, a.tick());
                let muzzle = parts.iter().find(|part| part.color == color).expect("a colored muzzle");
                let Shape::Fan(points) = &muzzle.shape else { panic!("a muzzle is a fan") };
                let (x, y) = middle(points);
                let (x, y) = (x - p.x, y - p.y);
                // Left of the aim (dx, dy) is (dy, -dx).
                assert!(x * aim.0 + y * aim.1 > 1.0, "aim {aim:?}: head {k} is not ahead");
                assert!((x * aim.1 - y * aim.0) * side > 1.0, "aim {aim:?}: head {k} is on the wrong side");
            }
        }
    }

    #[test]
    fn a_head_that_fires_closes_its_eyes() {
        // Its eyes are the dark discs but for its mouth; closed, they are
        // lines.
        let open_eyes = |a: &Arena| {
            let eye = |p: &&Part| p.color == BARREL && matches!(p.shape, Shape::Disc(_, r) if r < 0.7 * SCALE);
            look(a.player(), a.tick()).iter().filter(eye).count()
        };
        let mut a = arena();
        assert_eq!(open_eyes(&a), 4);
        a.step(Input { fire: [true, false], ..Input::default() });
        assert_eq!(open_eyes(&a), 2);
        a.step(Input { fire: [false, true], ..Input::default() });
        assert_eq!(open_eyes(&a), 0);
        (0..400).for_each(|_| drop(a.step(Input::default())));
        assert_eq!(open_eyes(&a), 4, "open again once reloaded");
    }

    #[test]
    fn it_stays_small_and_a_mouth_that_fired_loses_its_color() {
        let mut a = arena();
        let whole = look(a.player(), 0);
        assert!(reach(&whole, a.player()) < 9.0, "{}", reach(&whole, a.player()));
        let [blue, red] = [0, 1].map(|k| shot_color(a.player().cannons()[k].wavelength()));
        let colored = |parts: &[Part], c| {
            parts
                .iter()
                .filter(|p| p.color == c)
                .map(|p| if let Shape::Fan(f) = &p.shape { area(f) } else { 0.0 })
                .sum()
        };
        let full: [f32; 2] = [colored(&whole, blue), colored(&whole, red)];
        assert!(full[1] > full[0] && full[0] > 1.0, "{full:?}");
        a.step(Input { fire: [true, false], aim: (0.0, -1.0), ..Input::default() });
        let after = look(a.player(), a.tick());
        assert!(colored(&after, blue) < full[0] / 4.0);
        assert!((colored(&after, red) - full[1]).abs() < 1e-2);
    }

    fn area(shape: &[Point]) -> f32 {
        let next = |k: usize| shape[(k + 1) % shape.len()];
        shape.iter().enumerate().map(|(k, a)| a.0 * next(k).1 - next(k).0 * a.1).sum::<f32>().abs() / 2.0
    }
}
