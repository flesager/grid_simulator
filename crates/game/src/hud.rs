// SPDX-License-Identifier: GPL-3.0-or-later
//! The look of what is drawn over the map (the ship, its aim trace, arrows
//! to targets) and the HUD's wording, shared by the game window and the
//! `snapshot` tool.

use sim::arena::{Arena, Cannon, UNIT_RADIUS, Unit};
use sim::footprint::Footprint;
use sim::structure::{Exchanger, Structure, outward};

/// The aim trace: a light dashed line from the ship's nose along its aim,
/// fading out. Its length, dashes and gaps in cells, and its opacity at
/// the nose.
const TRACE_LENGTH: f32 = 90.0;
const TRACE_DASH: f32 = 4.5;
const TRACE_GAP: f32 = 4.5;
const TRACE_ALPHA: f32 = 0.5;
/// Its opacity at its far end: still seen over bright waves.
const TRACE_MIN_ALPHA: f32 = 0.2;
/// The aim trace's color: white.
pub const TRACE: [u8; 4] = [255, 255, 255, 255];
/// The player's ship: its hull, near-white.
pub const PLAYER: [u8; 4] = [235, 235, 240, 255];
/// A cannon's barrel while it reloads: dark, filling up with its color.
pub const BARREL: [u8; 4] = [40, 40, 50, 255];
/// Dark outline under the aim trace and around the ship and arrows, at
/// this opacity: readable over any wave.
pub const OUTLINE: [u8; 4] = [0, 0, 0, 255];
pub const OUTLINE_ALPHA: f32 = 0.7;

/// A shielded enemy's ring while its shield is up: its color, and its
/// radius as a share of the enemy's size.
pub const SHIELD: [u8; 4] = [240, 240, 255, 255];
pub const SHIELD_RADIUS: f32 = 0.85;
/// The dark core of a generator, its side in cells.
pub const GENERATOR_CORE: f32 = 9.0;

/// Half-length of the arrow on an exchanger, and thickness of the band along
/// its face, as shares of its thickness.
const EXCHANGER_ARROW: f32 = 0.22;
const EXCHANGER_BAND: f32 = 0.35;

/// Dark outline around structures.
pub const STRUCTURE_OUTLINE: [u8; 4] = [20, 20, 28, 255];
/// Strength bar over breakable structures: what is left, light on dark,
/// so breakable ones stand apart from scenery at a glance. Height and gap
/// above the structure, in cells.
pub const STRENGTH_BAR: [u8; 4] = [235, 235, 240, 255];
pub const STRENGTH_BAR_BACK: [u8; 4] = [20, 20, 28, 255];
pub const STRENGTH_BAR_HEIGHT: f32 = 2.25;
pub const STRENGTH_BAR_GAP: f32 = 2.25;

/// A structure as drawn, in map cells: what every renderer paints.
pub struct StructureLook<'a> {
    /// Its shape (its rows for the body, its outline in
    /// `STRUCTURE_OUTLINE`), drawn with its box starting at `origin`.
    pub shape: &'a Footprint,
    /// Where its shape's box is drawn: shaken while hit.
    pub origin: (f32, f32),
    /// Fill color (see `colors::structure_color`); the outline is
    /// `STRUCTURE_OUTLINE`.
    pub fill: [u8; 4],
    /// For a breakable structure, its strength bar (left, top, width,
    /// height) and the share of it still filled.
    pub bar: Option<((f32, f32, f32, f32), f32)>,
    /// For an exchanger, its face and its arrow; `fill` is then the color
    /// it sends out.
    pub exchanger: Option<ExchangerLook>,
    /// For a generator, its dark core (left, top, width, height), in
    /// `BARREL`.
    pub core: Option<(f32, f32, f32, f32)>,
    /// For a shielded enemy whose shield is up, the ring around it: its
    /// center and radius, in `SHIELD`.
    pub ring: Option<((f32, f32), f32)>,
}

/// What an exchanger shows over its body.
pub struct ExchangerLook {
    /// A band along the side it works on (left, top, width, height).
    pub band: (f32, f32, f32, f32),
    /// The color it takes in there.
    pub band_color: [u8; 4],
    /// An arrow in the rest of its body, pointing out of that side: its
    /// corners.
    pub arrow: [(f32, f32); 3],
    /// Its color: dark at rest, lighting up as the exchanger charges.
    pub arrow_color: [u8; 4],
}

/// How a structure looks at `tick`, or `None` once it broke.
/// Its strength bar spans its box's width, above it.
pub fn structure_look(s: &Structure, tick: u64) -> Option<StructureLook<'_>> {
    if s.is_broken() {
        return None;
    }
    let (x0, y0, x1, _) = s.bounds();
    let (dx, dy) = structure_shake(s, tick);
    let origin = (x0 as f32 + dx, y0 as f32 + dy);
    let bar = s.is_breakable().then(|| {
        let top = origin.1 - STRENGTH_BAR_GAP - STRENGTH_BAR_HEIGHT;
        ((origin.0, top, (x1 - x0) as f32, STRENGTH_BAR_HEIGHT), 1.0 - s.damage())
    });
    let (w, h) = s.shape().size();
    let center = (origin.0 + w as f32 / 2.0, origin.1 + h as f32 / 2.0);
    let core = s.spawner().map(|_| {
        let side = GENERATOR_CORE;
        (center.0 - side / 2.0, center.1 - side / 2.0, side, side)
    });
    let ring = s.is_shielded().then_some((center, SHIELD_RADIUS * w.max(h) as f32));
    let exchanger = s.exchange().map(|e| exchanger_look(s, e, origin));
    let fill = crate::colors::structure_color(s);
    Some(StructureLook { shape: s.shape(), origin, fill, bar, exchanger, core, ring })
}

/// How an exchanger drawn with its box starting at (x, y) looks.
fn exchanger_look(s: &Structure, e: Exchanger, (x, y): (f32, f32)) -> ExchangerLook {
    let (w, h) = (s.shape().size().0 as f32, s.shape().size().1 as f32);
    let (dx, dy) = outward(e.face);
    let (band_w, band_h) =
        (if dx != 0.0 { EXCHANGER_BAND * w } else { w }, if dy != 0.0 { EXCHANGER_BAND * h } else { h });
    let band = (if dx > 0.0 { x + w - band_w } else { x }, if dy > 0.0 { y + h - band_h } else { y }, band_w, band_h);
    // The middle of the rest of its body.
    let back = EXCHANGER_BAND / 2.0;
    let (cx, cy) = (x + w * (0.5 - back * dx), y + h * (0.5 - back * dy));
    // `forward` out of the face, `side` along it.
    let r = EXCHANGER_ARROW * if dx != 0.0 { w } else { h };
    let at = |forward: f32, side: f32| (cx + r * (forward * dx - side * dy), cy + r * (forward * dy + side * dx));
    let blend = |k: usize| BARREL[k] as f32 + (PLAYER[k] as f32 - BARREL[k] as f32) * s.charge();
    ExchangerLook {
        band,
        band_color: crate::colors::shot_color(e.input),
        arrow: [at(1.0, 0.0), at(-1.0, 1.6), at(-1.0, -1.6)],
        arrow_color: [0, 1, 2, 3].map(|k| blend(k) as u8),
    }
}

/// How far a structure under fire shakes, in cells, at full stress.
const SHAKE: f32 = 0.9;

/// Where to draw a structure this tick, relative to its cells: it shakes
/// while it is being hit, the harder the more it absorbs. In cells.
pub fn structure_shake(s: &Structure, tick: u64) -> (f32, f32) {
    let amount = SHAKE * s.stress();
    let t = tick as f32;
    (amount * (t * 1.7).sin(), amount * (t * 2.3).cos())
}

/// The ship as drawn, in map cells: a hull pointing where it aims, and a
/// cannon on each side.
pub struct ShipLook {
    /// The hull: nose, then the two rear corners.
    pub hull: [(f32, f32); 3],
    /// Left, right.
    pub cannons: [CannonLook; 2],
}

/// A cannon as drawn: a barrel along the aim, filled with its color as it
/// reloads (full when ready).
pub struct CannonLook {
    /// The barrel's back end.
    pub from: (f32, f32),
    /// Its front end.
    pub to: (f32, f32),
    /// The color of the waves it fires.
    pub color: [u8; 4],
    /// Share of the barrel filled with its color: 1 when ready.
    pub loaded: f32,
}

/// Width of a barrel, in cells.
pub const BARREL_WIDTH: f32 = 1.2;

/// How the player's ship looks at `tick`.
pub fn ship_look(p: &Unit, tick: u64) -> ShipLook {
    let r = UNIT_RADIUS;
    // The nose reaches past the barrels, so the way it points shows.
    let hull = [p.along(1.9 * r, 0.0), p.along(-r, 1.1 * r), p.along(-r, -1.1 * r)];
    // Each barrel on its cannon's line: where its shots start from.
    let cannons = std::array::from_fn(|k| {
        let cannon = &p.cannons()[k];
        CannonLook {
            from: p.along_cannon(k, -0.5 * r),
            to: p.along_cannon(k, r),
            color: crate::colors::shot_color(cannon.wavelength()),
            loaded: 1.0 - cannon.reload_left(tick),
        }
    });
    ShipLook { hull, cannons }
}

/// A cannon's state as the snapshot tool says it: its color, and ready or
/// reloading (its barrel shows how far along).
pub fn cannon_status(cannon: &Cannon, tick: u64) -> String {
    let name = crate::colors::color_name(cannon.wavelength()).unwrap_or("shot");
    format!("{name} {}", if cannon.ready(tick) { "ready" } else { "reloading" })
}

/// The hull icons of the overlay: one per hull point the ship has had at
/// most, each true while the point is left.
pub fn hull_slots(hull: u32, most: u32) -> Vec<bool> {
    (0..hull.max(most)).map(|k| k < hull).collect()
}

/// A dash of the aim trace: from, to (map cells), and its opacity.
pub type Dash = ((f32, f32), (f32, f32), f32);

/// The aim trace of the player's ship, aiming along `aim` (any length;
/// (0, 0): its own aim): its dashes, from and to (map cells), each with
/// its opacity, fading out along the way. It stops at the first wall.
pub fn aim_trace(arena: &Arena, aim: (f32, f32)) -> Vec<Dash> {
    let p = arena.player();
    let len = aim.0.hypot(aim.1);
    let (dx, dy) = if len > 1e-6 && len.is_finite() { (aim.0 / len, aim.1 / len) } else { p.aim() };
    let start = 2.0 * UNIT_RADIUS;
    // How far it goes: to the first wall or the map's edge, sampled every
    // half cell.
    let open = |t: f32| {
        let (x, y) = (p.x + t * dx, p.y + t * dy);
        x >= 0.0
            && y >= 0.0
            && (x as usize) < arena.width()
            && (y as usize) < arena.height()
            && !arena.is_wall(x as usize, y as usize)
    };
    let reach =
        (0..=(2.0 * TRACE_LENGTH) as usize).map(|k| k as f32 / 2.0).take_while(|&t| t < start || open(t)).last();
    let end = reach.unwrap_or(0.0).min(TRACE_LENGTH);
    let mut dashes = Vec::new();
    let mut t = start;
    while t < end {
        let to = (t + TRACE_DASH).min(end);
        let fade = 1.0 - (t - start) / (TRACE_LENGTH - start);
        let alpha = TRACE_MIN_ALPHA + (TRACE_ALPHA - TRACE_MIN_ALPHA) * fade;
        dashes.push(((p.x + t * dx, p.y + t * dy), (p.x + to * dx, p.y + to * dy), alpha));
        t = to + TRACE_GAP;
    }
    dashes
}

/// How far inside the view's edge an arrow to a target points from, in
/// cells.
pub const ARROW_INSET: f32 = 9.0;
/// Length of those arrows, in cells; their base is half as wide, so they
/// read as arrows, not as triangles that could point anywhere.
pub const ARROW_LENGTH: f32 = 9.0;
const ARROW_HALF_WIDTH: f32 = ARROW_LENGTH / 4.0;

/// An arrow toward a target out of view, in map cells.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arrow {
    /// Where its tip is: on a frame `ARROW_INSET` inside the view's edge.
    pub tip: (f32, f32),
    /// Which way it points: a unit vector.
    pub dir: (f32, f32),
}

impl Arrow {
    /// Its three corners, tip first.
    pub fn corners(&self) -> [(f32, f32); 3] {
        let ((x, y), (dx, dy)) = (self.tip, self.dir);
        let back = (x - dx * ARROW_LENGTH, y - dy * ARROW_LENGTH);
        let side = (-dy * ARROW_HALF_WIDTH, dx * ARROW_HALF_WIDTH);
        [self.tip, (back.0 + side.0, back.1 + side.1), (back.0 - side.0, back.1 - side.1)]
    }
}

/// The arrow at the view's edge pointing from the player (`from`, map
/// cells) to a target out of view, or `None` if the target's box
/// (`bounds`, map cells) shows, even in part, in the view (its top-left
/// `corner` and `size`, map cells).
pub fn target_arrow(
    corner: (f32, f32),
    size: (usize, usize),
    from: (f32, f32),
    bounds: sim::structure::Rect,
) -> Option<Arrow> {
    let (x0, y0, x1, y1) = bounds;
    let (vx1, vy1) = (corner.0 + size.0 as f32, corner.1 + size.1 as f32);
    let shows = (x0 as f32) < vx1 && corner.0 < x1 as f32 && (y0 as f32) < vy1 && corner.1 < y1 as f32;
    if shows {
        return None;
    }
    // The frame the tips lie on, and the player kept inside it.
    let (left, top) = (corner.0 + ARROW_INSET, corner.1 + ARROW_INSET);
    let (right, bottom) = ((vx1 - ARROW_INSET).max(left), (vy1 - ARROW_INSET).max(top));
    let from = (from.0.clamp(left, right), from.1.clamp(top, bottom));
    let target = ((x0 + x1) as f32 / 2.0, (y0 + y1) as f32 / 2.0);
    let (dx, dy) = (target.0 - from.0, target.1 - from.1);
    let length = dx.hypot(dy);
    if length.is_nan() || length <= 1e-3 {
        return None;
    }
    // Out along the line to the target, as far as the frame.
    let reach = |d: f32, low: f32, high: f32, at: f32| {
        if d > 1e-6 {
            (high - at) / d
        } else if d < -1e-6 {
            (low - at) / d
        } else {
            f32::INFINITY
        }
    };
    let t = reach(dx, left, right, from.0).min(reach(dy, top, bottom, from.1));
    Some(Arrow { tip: (from.0 + t * dx, from.1 + t * dy), dir: (dx / length, dy / length) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::arena::Arena;

    #[test]
    fn arrows_point_from_the_player_to_targets_out_of_view() {
        let (corner, size) = ((100.0, 50.0), (320, 200));
        let player = (260.0, 150.0);
        // In view, even in part: no arrow.
        assert_eq!(target_arrow(corner, size, player, (200, 100, 210, 120)), None);
        assert_eq!(target_arrow(corner, size, player, (410, 100, 430, 120)), None);
        // Straight to the right of the player.
        let a = target_arrow(corner, size, player, (600, 140, 620, 160)).unwrap();
        assert_eq!(a.tip, (420.0 - ARROW_INSET, 150.0));
        assert_eq!(a.dir, (1.0, 0.0));
        // From a player off center, toward a target above them: straight up.
        let a = target_arrow(corner, size, (150.0, 200.0), (145, 0, 155, 10)).unwrap();
        assert_eq!(a.tip, (150.0, 50.0 + ARROW_INSET));
        assert_eq!(a.dir, (0.0, -1.0));
        // Up and to the left: on the frame, pointing that way.
        let a = target_arrow(corner, size, player, (0, 0, 10, 10)).unwrap();
        assert!(a.dir.0 < 0.0 && a.dir.1 < 0.0);
        let on_frame = (a.tip.0 - (100.0 + ARROW_INSET)).abs() < 1e-3 || (a.tip.1 - (50.0 + ARROW_INSET)).abs() < 1e-3;
        assert!(on_frame, "tip at {:?}", a.tip);
    }

    #[test]
    fn the_aim_trace_fades_and_stops_at_walls() {
        let open = Arena::with_layout((40.0, 100.0), &[]);
        let dashes = aim_trace(&open, (1.0, 0.0));
        assert!(dashes[0].0.0 >= 40.0 + 2.0 * UNIT_RADIUS - 1e-3, "starts past the hull");
        assert!(dashes.last().unwrap().1.0 <= 40.0 + TRACE_LENGTH + 1e-3);
        assert!(dashes.windows(2).all(|w| w[1].2 <= w[0].2), "fades");
        assert!(dashes.iter().all(|d| d.2 >= TRACE_MIN_ALPHA - 1e-6));
        // No direction: the ship's own aim (right).
        assert_eq!(aim_trace(&open, (0.0, 0.0)), dashes);
        // A wall 20 cells ahead stops it.
        let walled = Arena::with_layout((40.0, 100.0), &[sim::structure::Structure::scenery((60, 80, 64, 120))]);
        let end = aim_trace(&walled, (1.0, 0.0)).last().unwrap().1.0;
        assert!(end <= 60.0, "goes through the wall to {end}");
    }

    #[test]
    fn lost_hull_points_stay_as_outlines() {
        assert_eq!(hull_slots(3, 5), [true, true, true, false, false]);
        // After the Konami code (10 at most), 7 left.
        assert_eq!(hull_slots(7, 10).iter().filter(|&&left| !left).count(), 3);
        assert_eq!(hull_slots(12, 10).len(), 12);
    }

    #[test]
    fn an_arrow_is_long_and_narrow() {
        let a = Arrow { tip: (10.0, 10.0), dir: (1.0, 0.0) };
        assert_eq!(a.corners(), [(10.0, 10.0), (1.0, 12.25), (1.0, 7.75)]);
    }
}
