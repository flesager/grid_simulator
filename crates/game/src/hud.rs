// SPDX-License-Identifier: GPL-3.0-or-later
//! The look of what is drawn over the map (the ship, its aim trace, arrows
//! to targets) and the HUD's wording, shared by the game window and the
//! `snapshot` tool.

use crate::echo::{Part, Shape};
use sim::arena::{Arena, Cannon, Projectile, Strike, UNIT_RADIUS, Zone};
use sim::boss::{Boss, Role, Warning};
use sim::footprint::{Footprint, Side};
use sim::structure::{Exchanger, Structure, outward};
use sim::tuning::SHOT_LEVELS;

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
/// Half-diagonal of the diamond on a trigger, as a share of its smaller
/// side.
const TRIGGER_DIAMOND: f32 = 0.34;
/// The light edge of a door around its dark band, as a share of its
/// thickness.
const DOOR_EDGE: f32 = 0.2;
/// Least dark space between two of its lights, in cells.
const LIGHT_GAP: f32 = 1.0;

/// A checkpoint's color: near-white, like the player.
pub const CHECKPOINT: [u8; 4] = PLAYER;

/// The rings of a checkpoint on the ground: radius (cells) and opacity.
/// Faint until it is passed, then two of them, bright.
pub fn checkpoint_rings(passed: bool) -> Vec<(f32, f32)> {
    if passed { vec![(12.0, 0.8), (7.0, 0.5)] } else { vec![(12.0, 0.3)] }
}

/// Dark outline around structures.
pub const STRUCTURE_OUTLINE: [u8; 4] = [20, 20, 28, 255];
/// The share of its strength gone from which a part of a boss has a bar: echoes
/// do next to nothing.
const SHOWS_HURT: f32 = 0.02;
/// Strength bar over breakable structures: what is left, light on dark,
/// so breakable ones stand apart from scenery at a glance. Height and gap
/// above the structure, in cells.
pub const STRENGTH_BAR: [u8; 4] = [235, 235, 240, 255];
pub const STRENGTH_BAR_BACK: [u8; 4] = [20, 20, 28, 255];
pub const STRENGTH_BAR_HEIGHT: f32 = 2.25;
pub const STRENGTH_BAR_GAP: f32 = 2.25;
/// Dark edge around it, in cells: over the white armor of a boss too.
pub const STRENGTH_BAR_EDGE: f32 = 0.75;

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
    /// For a breakable structure, its strength bar.
    pub bar: Option<StrengthBar>,
    /// For a part of a boss, its dark details, their box starting there, in
    /// `BARREL`.
    pub marks: Option<(&'a Footprint, (f32, f32))>,
    /// For an exchanger, its face and its arrow; `fill` is then the color
    /// it sends out.
    pub exchanger: Option<ExchangerLook>,
    /// For a trigger, the diamond on it: its four corners, in turn, and its
    /// color, dark at rest, lighting up as the trigger charges.
    pub diamond: Option<(Diamond, [u8; 4])>,
    /// For a door, the dark band along its middle...
    pub band: Option<(f32, f32, f32, f32)>,
    /// ...and on it, a light for each trigger still to set off, in its color.
    pub lights: Vec<Light>,
    /// For a generator, its dark core (left, top, width, height), in
    /// `BARREL`.
    pub core: Option<(f32, f32, f32, f32)>,
    /// For a shielded enemy whose shield is up, the ring around it: its
    /// center and radius, in `SHIELD`.
    pub ring: Option<((f32, f32), f32)>,
}

/// A light on a door: its square (left, top, width, height) and its color.
pub type Light = ((f32, f32, f32, f32), [u8; 4]);

/// The corners of a diamond, in turn.
pub type Diamond = [(f32, f32); 4];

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

/// How a structure of the arena looks now, or `None` once it broke.
/// Its strength bar spans its box's width, above it; a part of a boss, in the
/// middle of a crowded drawing, has one once hurt.
pub fn structure_look<'a>(arena: &Arena, s: &'a Structure) -> Option<StructureLook<'a>> {
    if s.is_broken() {
        return None;
    }
    let (x0, y0, x1, _) = s.bounds();
    let warns = is_about_to_strike(arena, s);
    let rest = resting(arena, s);
    let (dx, dy) = match rest {
        Some(rest) => rest.moved,
        None if warns => warning_shake(arena.tick()),
        None => structure_shake(s, arena.tick()),
    };
    let origin = (x0 as f32 + dx, y0 as f32 + dy);
    let bar = (s.is_breakable() && !s.is_aloft() && (!s.is_of_a_boss() || s.damage() > SHOWS_HURT)).then(|| {
        let top = origin.1 - STRENGTH_BAR_GAP - STRENGTH_BAR_HEIGHT;
        // White would be lost on the white of a boss: in the color of its part.
        let color = if s.is_of_a_boss() { crate::colors::structure_color(s) } else { STRENGTH_BAR };
        StrengthBar {
            at: (origin.0, top, (x1 - x0) as f32, STRENGTH_BAR_HEIGHT),
            filled: 1.0 - s.damage(),
            color,
            edged: false,
        }
    });
    let (w, h) = s.shape().size();
    let center = (origin.0 + w as f32 / 2.0, origin.1 + h as f32 / 2.0);
    let core = s.spawner().map(|_| {
        let side = GENERATOR_CORE;
        (center.0 - side / 2.0, center.1 - side / 2.0, side, side)
    });
    let ring = s.is_shielded().then_some((center, SHIELD_RADIUS * w.max(h) as f32));
    let exchanger = s.exchange().map(|e| exchanger_look(s, e, origin));
    let diamond = s.as_trigger().map(|_| {
        let r = TRIGGER_DIAMOND * w.min(h) as f32;
        let (x, y) = center;
        ([(x, y - r), (x + r, y), (x, y + r), (x - r, y)], lit(if s.is_on() { 1.0 } else { s.charge() }))
    });
    let (band, lights) = s.door_lock().map(|lock| door_look(s, &waited_for(arena, lock))).unzip();
    let lights = lights.unwrap_or_default();
    let marks = s.marks().map(|(shape, (x, y))| (shape, (origin.0 + x as f32, origin.1 + y as f32)));
    let marks = marks.filter(|_| !s.is_aloft());
    let blinks = warns && (arena.tick() / WARNING_BLINK).is_multiple_of(2);
    let fill = match crate::colors::structure_color(s) {
        [r, g, b, a] if let Some(rest) = rest => rest.lit([r, g, b, a]),
        // Its shadow.
        _ if s.is_aloft() => SHADOW,
        _ if blinks => WARNING,
        // Out of reach behind its armor: dull until it opens.
        color if is_shut_in(arena, s) => dull(color),
        // Red all over: red does nothing to it any more.
        [r, g, b, a] if is_used_to_it(arena, s) => [r, g / 2, b / 2, a],
        // About to harden: paler.
        [r, g, b, a] if is_cooling(arena, s) => [r / 2 + 110, g / 2 + 110, b / 2 + 110, a],
        color => color,
    };
    Some(StructureLook { shape: s.shape(), origin, fill, bar, marks, exchanger, diamond, band, lights, core, ring })
}

/// From a barrel's dark color to the ship's light one: how close something
/// is to going off, 0 to 1.
fn lit(share: f32) -> [u8; 4] {
    [0, 1, 2, 3].map(|k| (BARREL[k] as f32 + (PLAYER[k] as f32 - BARREL[k] as f32) * share) as u8)
}

/// The colors of the triggers a lock still waits for.
fn waited_for(arena: &Arena, lock: usize) -> Vec<f32> {
    arena.lock(lock).filter(|&(_, on)| !on).map(|(color, _)| color).collect()
}

/// A door's dark band, and its lights: one per color waited for, spread
/// along it.
fn door_look(s: &Structure, waited_for: &[f32]) -> ((f32, f32, f32, f32), Vec<Light>) {
    let (x0, y0, x1, y1) = s.bounds();
    let (x, y, w, h) = (x0 as f32, y0 as f32, (x1 - x0) as f32, (y1 - y0) as f32);
    let (long, thick) = (w.max(h), w.min(h));
    let edge = DOOR_EDGE * thick;
    let inner = thick - 2.0 * edge;
    // Apart from one another on a narrow door too: they are counted.
    let room = (long - 2.0 * edge) / waited_for.len().max(1) as f32;
    let side = inner.min(room - LIGHT_GAP);
    let light = |(k, &color): (usize, &f32)| {
        let at = edge + room * (k as f32 + 0.5) - side / 2.0;
        let across = (thick - side) / 2.0;
        let (lx, ly) = if w > h { (x + at, y + across) } else { (x + across, y + at) };
        ((lx, ly, side, side), crate::colors::shot_color(color))
    };
    ((x + edge, y + edge, w - 2.0 * edge, h - 2.0 * edge), waited_for.iter().enumerate().map(light).collect())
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
    ExchangerLook {
        band,
        band_color: crate::colors::shot_color(e.input),
        arrow: [at(1.0, 0.0), at(-1.0, 1.6), at(-1.0, -1.6)],
        arrow_color: lit(s.charge()),
    }
}

/// The shadow of a boss that is off the ground.
const SHADOW: [u8; 4] = [62, 58, 88, 255];

/// A part of a boss about to strike: it blinks in this color, every that
/// many ticks, and shakes by that many cells.
const WARNING: [u8; 4] = [255, 245, 170, 255];
const WARNING_BLINK: u64 = 14;
const WARNING_SHAKE: f32 = 1.5;

/// Whether this structure is the part that shows what the boss is about to do.
fn is_about_to_strike(arena: &Arena, s: &Structure) -> bool {
    let is = |i: usize| std::ptr::eq(&arena.structures()[i], s);
    let Some(boss) = arena.boss() else { return false };
    // A dark limb stays dark: it is not what to aim at.
    let shows = |i: usize| !arena.structures()[i].is_broken() && !arena.is_dark(i);
    match boss.warning_part() {
        None => false,
        Some(Warning::Part(part)) => is(part),
        Some(Warning::Outermost) if is_plate_up(arena, boss) => boss.parts(Role::Plate).any(is),
        Some(Warning::Outermost) => boss.parts(Role::Core).any(is),
        Some(Warning::Everything) => s.is_of_a_boss() && boss.every_part().any(|i| is(i) && !boss.is_beside(i)),
        Some(Warning::Limbs) if boss.parts(Role::Limb).any(shows) => boss.parts(Role::Limb).any(|i| is(i) && shows(i)),
        Some(Warning::Limbs) => boss.parts(Role::Armor).any(|i| is(i) && !boss.is_beside(i)),
    }
}

fn is_plate_up(arena: &Arena, boss: &Boss) -> bool {
    boss.parts(Role::Plate).any(|i| !arena.structures()[i].is_broken())
}

/// The scales over Ammout: half the length of their beam, how high over her
/// box, the size of their pans, in cells, and how far they lean, in degrees,
/// when a limb starts to heal.
const BEAM: f32 = 26.0;
const BEAM_OVER: f32 = 20.0;
const PAN: f32 = 4.5;
const LEAN: f32 = 18.0;
/// The sparks turning over a stunned boss: how many, and how far from its
/// middle, in cells.
const SPARKS: usize = 5;
const SPARKS_AWAY: f32 = 22.0;

/// What shows over a boss, first part first: the scales of Ammout, the pan of
/// the limb more hurt the lower, blinking while it heals; sparks when it is
/// stunned.
/// `view`: the part of the map shown (left, top, right, bottom), which the
/// scales never leave.
pub fn boss_signs(arena: &Arena, view: (f32, f32, f32, f32)) -> Vec<Part> {
    let Some(boss) = arena.boss().filter(|b| b.is_awake()) else { return Vec::new() };
    let boxes = boss.every_part().map(|i| &arena.structures()[i]).filter(|s| !s.is_broken()).map(Structure::bounds);
    let Some((x0, y0, x1, y1)) = boxes.reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))) else {
        return Vec::new();
    };
    let (x, y) = ((x0 + x1) as f32 / 2.0, (y0 + y1) as f32 / 2.0);
    let mut signs = Vec::new();
    let t = arena.tick() as f32;
    if boss.is_stunned() {
        for k in 0..SPARKS {
            let angle = t * 0.03 + k as f32 * std::f32::consts::TAU / SPARKS as f32;
            let at = (x + SPARKS_AWAY * angle.cos(), y + SPARKS_AWAY * angle.sin());
            signs.push(Part { shape: Shape::Disc(at, 3.2), color: OUTLINE });
            signs.push(Part { shape: Shape::Disc(at, 2.2), color: WARNING });
        }
    }
    signs.extend(wind_streaks(arena));
    signs.extend(wind_lanes(arena));
    signs.extend(lamp_halos(arena));
    signs.extend(rails(arena));
    signs.extend(stumps(arena));
    signs.extend(arena.strikes().iter().flat_map(|s| strike_look(s, arena.tick())));
    if let Some(lean) = arena.scales() {
        let within = |v: f32, (low, high): (f32, f32), edge: f32| v.max(low + edge).min(high - edge);
        let pivot =
            (within(x, (view.0, view.2), BEAM + 2.0 * PAN), within(y0 as f32 - BEAM_OVER, (view.1, view.3), BEAM_OVER));
        let (sin, cos) = (lean.clamp(-1.4, 1.4) * LEAN).to_radians().sin_cos();
        let end = |side: f32| (pivot.0 + side * BEAM * cos, pivot.1 + side * BEAM * sin);
        let beam = |half: f32| {
            let (nx, ny) = (-sin * half, cos * half);
            let ((ax, ay), (bx, by)) = (end(-1.0), end(1.0));
            Shape::Fan(vec![(ax + nx, ay + ny), (bx + nx, by + ny), (bx - nx, by - ny), (ax - nx, ay - ny)])
        };
        signs.push(Part { shape: beam(1.6), color: OUTLINE });
        signs.push(Part { shape: beam(0.8), color: PLAYER });
        signs.push(Part { shape: Shape::Disc(pivot, 2.0), color: PLAYER });
        for (side, level) in [(-1.0, SHOT_LEVELS[1]), (1.0, SHOT_LEVELS[2])] {
            let heals = arena.limb_heals() && lean * side > 1.0 && (arena.tick() / WARNING_BLINK).is_multiple_of(2);
            let color = if heals { PLAYER } else { crate::colors::shot_color(level) };
            signs.push(Part { shape: Shape::Disc(end(side), PAN + 0.8), color: OUTLINE });
            signs.push(Part { shape: Shape::Disc(end(side), PAN), color });
        }
    }
    signs
}

/// The wind of the Eagle's wings: so many streaks, so long, in cells, that go so
/// far a tick, and their color.
const STREAKS: usize = 26;
const STREAK_LONG: f32 = 16.0;
const STREAK_SPEED: f32 = 1.6;
const STREAK_COLOR: [u8; 4] = [200, 215, 235, 110];

/// Streaks running with the wind of the Eagle, where it blows.
fn wind_streaks(arena: &Arena) -> Vec<Part> {
    let Some(((x0, y0, x1, y1), side)) = arena.wind() else { return Vec::new() };
    let (wide, long) = if matches!(side, Side::Top | Side::Bottom) {
        ((x1 - x0) as f32, (y1 - y0) as f32)
    } else {
        ((y1 - y0) as f32, (x1 - x0) as f32)
    };
    let streak = |k: usize| {
        // Spread evenly without looking so: steps of the golden ratio.
        let (across, start) = ((k as f32 * 0.618_034).fract() * wide, (k as f32 * 0.381_966 * 3.7).fract() * long);
        let head = (start + arena.tick() as f32 * STREAK_SPEED) % long.max(1.0);
        let tail = (head - STREAK_LONG).max(0.0);
        // From the wings on, whatever way they face.
        let place = |across: f32, along: f32| match side {
            Side::Top => (x0 as f32 + across, y1 as f32 - along),
            Side::Bottom => (x0 as f32 + across, y0 as f32 + along),
            Side::Left => (x1 as f32 - along, y0 as f32 + across),
            Side::Right => (x0 as f32 + along, y0 as f32 + across),
        };
        let corners = [(across, tail), (across + 0.8, tail), (across + 0.8, head), (across, head)];
        Part { shape: Shape::Fan(corners.map(|(a, b)| place(a, b)).into()), color: STREAK_COLOR }
    };
    (0..STREAKS).map(streak).collect()
}

/// Over each stump laid bare, a dial that empties until it grows back; it blinks at the
/// end.
fn stumps(arena: &Arena) -> Vec<Part> {
    const DIAL: f32 = 9.0;
    const SLICES: usize = 36;
    let cores = arena.boss().into_iter().flat_map(|b| b.parts(Role::Core));
    let bare = cores.filter_map(|i| Some((arena.structures()[i].center(), arena.stump_left(i)?)));
    bare.flat_map(|((x, y), left)| {
        let slices = (left.clamp(0.0, 1.0) * SLICES as f32).ceil() as usize;
        let edge = |k: usize| {
            let angle = std::f32::consts::TAU * k as f32 / SLICES as f32 - std::f32::consts::FRAC_PI_2;
            (x + DIAL * angle.cos(), y + DIAL * angle.sin())
        };
        let dial = std::iter::once((x, y)).chain((0..=slices).map(edge)).collect();
        let blinks = left < 0.34 && (arena.tick() / WARNING_BLINK).is_multiple_of(2);
        [
            // All of it: what is left is thin by then.
            Part { shape: Shape::Disc((x, y), DIAL + 1.6), color: if blinks { WARNING } else { OUTLINE } },
            Part { shape: Shape::Fan(dial), color: PLAYER },
        ]
    })
    .collect()
}

/// The rails ahead of a train, on their sleepers: brighter near it.
fn rails(arena: &Arena) -> Vec<Part> {
    const PIECE: usize = 6;
    const APART: f32 = 7.0;
    let points = arena.rails_ahead();
    let pieces = points.iter().step_by(PIECE).zip(points.iter().skip(PIECE).step_by(PIECE)).enumerate();
    let far = points.len().max(1) as f32;
    pieces
        .flat_map(|(k, (&from, &to))| {
            let light = (200.0 * (1.0 - (k * PIECE) as f32 / far) + 50.0) as u8;
            let color = [WARNING[0], WARNING[1], WARNING[2], light];
            let long = (to.0 - from.0).hypot(to.1 - from.1) + 0.5;
            let bar = |across: f32| along_a_lane(from, to, (0.0, long, across - 0.6, across + 0.6), color);
            let sleeper = along_a_lane(from, to, (0.0, 1.4, -APART - 3.0, APART + 3.0), color);
            [bar(-APART), bar(APART), sleeper]
        })
        .collect()
}

/// The light round the lamps of a boss's room that are lit: wider and fainter discs,
/// that breathe.
fn lamp_halos(arena: &Arena) -> Vec<Part> {
    let breath = 1.5 * (arena.tick() as f32 * 0.05).sin();
    let lit = arena.lamps().into_iter().map(|i| &arena.structures()[i]).filter(|s| s.is_on());
    lit.flat_map(|s| {
        // Whiter than the waves of its color, that are all round.
        let [r, g, b] = crate::colors::structure_color(s)[..3] else { unreachable!("three colors") };
        let [r, g, b] = [r, g, b].map(|c| c / 2 + 127);
        [(36.0, 50), (26.0, 70), (17.0, 110)]
            .map(|(radius, light)| Part { shape: Shape::Disc(s.center(), radius + breath), color: [r, g, b, light] })
    })
    .collect()
}

/// The strength bar of a structure: where (left, top, width, height), the share of it
/// still filled, and its color.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StrengthBar {
    pub at: (f32, f32, f32, f32),
    pub filled: f32,
    pub color: [u8; 4],
    /// Whether waves can hurt it now, for the bar of a boss: edged then, not told by
    /// its color alone.
    pub edged: bool,
}

/// Where the bar of a boss goes, as shares of the view: left, top, width and height;
/// and between two parts of it.
pub const BOSS_BAR: (f32, f32, f32, f32) = (0.27, 0.955, 0.46, 0.014);
const BOSS_BAR_GAP: f32 = 0.002;

/// The strength of a boss that fights, in `BOSS_BAR`: a bar for each part to break,
/// longer for a stronger one, dull while no wave can hurt it, off the ground included.
/// Where they are is in shares of the view.
pub fn boss_bar(arena: &Arena) -> Option<Vec<StrengthBar>> {
    // Up to so many times the weakest only, for all of them to be seen: a longer bar is
    // a stronger part, not in proportion. And so much of the whole for the core: the end
    // of a fight is long, however weak it is.
    const MOST: f32 = 3.0;
    const CORE: f32 = 0.25;
    let boss = arena.boss().filter(|b| b.is_awake() && arena.in_the_lair())?;
    let of = |role: Role| -> Vec<&Structure> {
        let mut parts: Vec<&Structure> = boss.parts(role).map(|i| &arena.structures()[i]).collect();
        // A neck cut is gone from the bar: another may come, or not.
        parts.retain(|s| !(boss.has_necks() && role == Role::Limb && s.is_broken()));
        // Those of one color side by side, but where there is an order to them.
        if !boss.is_chain() {
            parts.sort_by(|a, b| a.color().unwrap_or(0.0).total_cmp(&b.color().unwrap_or(0.0)));
        }
        parts
    };
    let (limbs, cores) = (of(Role::Limb), of(Role::Core));
    let strength = |s: &Structure| s.strength().unwrap_or(1.0);
    let weakest = limbs.iter().chain(&cores).map(|s| strength(s)).fold(f32::MAX, f32::min);
    let long = |s: &Structure| (strength(s) / weakest).min(MOST);
    let sum = |parts: &[&Structure]| parts.iter().map(|s| long(s)).sum::<f32>();
    let (for_limbs, for_cores) = (sum(&limbs), sum(&cores));
    let core = if limbs.is_empty() { 1.0 } else { (for_cores / (for_limbs + for_cores)).max(CORE) };
    let shares = limbs.iter().map(|s| (*s, (1.0 - core) * long(s) / for_limbs));
    let shares = shares.chain(cores.iter().map(|s| (*s, core * long(s) / for_cores)));
    let (mut from, top, width, height) = BOSS_BAR;
    let bar = |(s, share): (&Structure, f32)| {
        let at = (from, top, share * width - BOSS_BAR_GAP, height);
        from += share * width;
        let color = crate::colors::structure_color(s);
        let open = !is_shut_in(arena, s) && !s.is_aloft() && !s.is_broken();
        let filled = if s.is_broken() { 0.0 } else { 1.0 - s.damage() };
        StrengthBar { at, filled, color: if open { color } else { dull(color) }, edged: open }
    };
    Some(shares.map(bar).collect())
}

/// The color of what no wave can hurt for now.
fn dull([r, g, b, a]: [u8; 4]) -> [u8; 4] {
    [r / 5 * 2, g / 5 * 2, b / 5 * 2, a]
}

/// Streaks running with the winds of a boss's room, each in its lane.
fn wind_lanes(arena: &Arena) -> Vec<Part> {
    let tick = arena.tick();
    let blowing = arena.winds().iter().filter(|w| (w.from..w.until).contains(&tick));
    let lanes = blowing.filter_map(|w| match w.zone {
        Zone::Lane { from, to, half } => Some((from, to, half)),
        Zone::Disc { .. } | Zone::Ring { .. } => None,
    });
    lanes
        .flat_map(|(from, to, half)| {
            let long = (to.0 - from.0).hypot(to.1 - from.1);
            (0..STREAKS).map(move |k| {
                let across = (k as f32 * 0.618_034).fract() * 2.0 * half - half;
                let start = (k as f32 * 0.381_966 * 3.7).fract() * long;
                let head = (start + tick as f32 * STREAK_SPEED) % long.max(1.0);
                let tail = (head - STREAK_LONG).max(0.0);
                along_a_lane(from, to, (tail, head, across, across + 0.8), STREAK_COLOR)
            })
        })
        .collect()
}

/// How thick the edge of a place about to be struck is, in cells, and of how
/// many pieces it is drawn.
const STRIKE_EDGE: f32 = 1.4;
const STRIKE_PIECES: usize = 32;

/// A zone struck: its edge, and a light that fills it as it is about to; then a
/// flash that fades.
fn strike_look(strike: &Strike, tick: u64) -> Vec<Part> {
    let [r, g, b, _] = WARNING;
    let progress = strike.progress(tick);
    if progress >= 1.0 {
        let left = (2.0 - progress).clamp(0.0, 1.0);
        return zone_filled(&strike.zone, 1.0, [255, 255, 255, (230.0 * left) as u8]);
    }
    let mut parts = zone_filled(&strike.zone, progress, [r, g, b, (30.0 + 70.0 * progress) as u8]);
    match strike.zone {
        Zone::Disc { at, radius } => parts.extend(band(at, radius - STRIKE_EDGE, radius, WARNING)),
        Zone::Ring { at, inner, outer } => {
            parts.extend(band(at, inner, inner + STRIKE_EDGE, WARNING));
            parts.extend(band(at, outer - STRIKE_EDGE, outer, WARNING));
        }
        Zone::Lane { from, to, half } => {
            let long = (to.0 - from.0).hypot(to.1 - from.1);
            let e = STRIKE_EDGE;
            let sides = [(0.0, long, -half, e - half), (0.0, long, half - e, half)];
            let ends = [(0.0, e, -half, half), (long - e, long, -half, half)];
            parts.extend(sides.into_iter().chain(ends).map(|b| along_a_lane(from, to, b, WARNING)));
        }
    }
    parts
}

/// A zone filled by this share: a disc from its middle, a ring from its inner
/// edge, a lane from its middle line.
fn zone_filled(zone: &Zone, share: f32, color: [u8; 4]) -> Vec<Part> {
    match *zone {
        Zone::Disc { at, radius } => vec![Part { shape: Shape::Disc(at, radius * share), color }],
        Zone::Ring { at, inner, outer } => band(at, inner, inner + (outer - inner) * share, color).collect(),
        Zone::Lane { from, to, half } => {
            let long = (to.0 - from.0).hypot(to.1 - from.1);
            vec![along_a_lane(from, to, (0.0, long, -half * share, half * share), color)]
        }
    }
}

/// What is between two circles, in pieces.
fn band(at: (f32, f32), inner: f32, outer: f32, color: [u8; 4]) -> impl Iterator<Item = Part> {
    let place = move |k: usize, radius: f32| {
        let angle = k as f32 * std::f32::consts::TAU / STRIKE_PIECES as f32;
        (at.0 + radius * angle.cos(), at.1 + radius * angle.sin())
    };
    (0..STRIKE_PIECES).map(move |k| {
        let corners = vec![place(k, inner), place(k, outer), place(k + 1, outer), place(k + 1, inner)];
        Part { shape: Shape::Fan(corners), color }
    })
}

/// A box of a lane: from and to so far along it, then across it.
fn along_a_lane(from: (f32, f32), to: (f32, f32), (a0, a1, b0, b1): (f32, f32, f32, f32), color: [u8; 4]) -> Part {
    let long = (to.0 - from.0).hypot(to.1 - from.1).max(1.0);
    let (ux, uy) = ((to.0 - from.0) / long, (to.1 - from.1) / long);
    let place = |(a, b): (f32, f32)| (from.0 + a * ux - b * uy, from.1 + a * uy + b * ux);
    Part { shape: Shape::Fan([(a0, b0), (a1, b0), (a1, b1), (a0, b1)].map(place).into()), color }
}

/// How a projectile looks: discs, first one first (radius in cells, color).
pub fn projectile_look(p: &Projectile, tick: u64) -> [(f32, [u8; 4]); 3] {
    let (r, color) = (p.radius(), crate::colors::shot_color(p.color));
    if p.is_waiting() {
        // A ring, hollow: no harm yet.
        return [(r + 1.2, OUTLINE), (r, color), (0.6 * r, OUTLINE)];
    }
    // It throbs, to be seen among waves of its color.
    let throb = 0.5 * (tick as f32 * 0.12).sin();
    [(r + 1.2, OUTLINE), (r, color), (0.5 * r + throb, PLAYER)]
}

/// Whether this is the white of a boss that got used to what frightened it.
fn is_used_to_it(arena: &Arena, s: &Structure) -> bool {
    let boss = arena.boss().filter(|b| s.is_of_a_boss() && s.color().is_none() && b.is_used_to_it(arena.tick()));
    boss.is_some()
}

/// Whether this structure is about to harden.
fn is_cooling(arena: &Arena, s: &Structure) -> bool {
    arena.structures().iter().position(|o| std::ptr::eq(o, s)).is_some_and(|i| arena.is_cooling(i))
}

/// Whether this structure is a part of a boss drawn dark: its core out of reach,
/// or what is not lit.
fn is_shut_in(arena: &Arena, s: &Structure) -> bool {
    let Some(i) = arena.structures().iter().position(|o| std::ptr::eq(o, s)) else { return false };
    arena.is_dark(i) || arena.boss().is_some_and(|b| b.parts(Role::Core).any(|c| c == i) && is_plate_up(arena, b))
}

/// How a part of a boss that does not fight yet looks.
#[derive(Clone, Copy)]
struct Resting {
    /// How much of its color shows, from 0 to 1; above, it is flashing.
    light: f32,
    /// How far it is from its cells.
    moved: (f32, f32),
}

impl Resting {
    fn lit(self, [r, g, b, a]: [u8; 4]) -> [u8; 4] {
        let white = (self.light - 1.0).clamp(0.0, 1.0);
        let shown = |c: u8| {
            let c = c as f32 * self.light.min(1.0);
            (c + (255.0 - c) * white) as u8
        };
        [shown(r), shown(g), shown(b), a]
    }
}

/// How dark a boss asleep is, how much its breath lights it, how far that moves
/// it, in cells, and how long a breath is, in ticks.
const SLEEPS_AT: f32 = 0.26;
const BREATH_LIGHT: f32 = 0.08;
const BREATH_MOVES: f32 = 1.2;
const BREATH: f32 = 520.0;
/// Its parts light up one after the other between these shares of its waking;
/// how long each one's flash lasts, as a share too.
const LIGHTS_UP: (f32, f32) = (0.18, 0.72);
const LIGHTING: f32 = 0.10;

/// A part of a boss asleep, breathing in the dark; or waking, its parts lighting
/// up one after the other.
fn resting(arena: &Arena, s: &Structure) -> Option<Resting> {
    let boss = arena.boss().filter(|_| s.is_of_a_boss())?;
    let breath = (arena.tick() as f32 * std::f32::consts::TAU / BREATH).sin();
    let asleep = Resting { light: SLEEPS_AT + BREATH_LIGHT * breath, moved: (0.0, BREATH_MOVES * breath) };
    if boss.is_asleep() {
        return Some(asleep);
    }
    let waking = boss.waking(arena.tick())?;
    let (from, to) = LIGHTS_UP;
    // Those that are there: some only come later in the fight.
    let there = || boss.every_part().map(|i| &arena.structures()[i]).filter(|s| !s.is_broken());
    let count = there().count().max(1);
    let k = there().position(|o| std::ptr::eq(o, s))?;
    let lights = from + (to - from) * k as f32 / count as f32;
    if waking < lights {
        // Trembling more and more.
        let (x, y) = warning_shake(arena.tick());
        return Some(Resting {
            moved: (0.6 * x * waking, asleep.moved.1 * (1.0 - waking) + 0.6 * y * waking),
            ..asleep
        });
    }
    let since = (waking - lights) / LIGHTING;
    Some(Resting { light: 1.0 + (1.0 - since).max(0.0), moved: (0.0, 0.0) })
}

/// Where the view looks while a boss wakes up: from the player toward it, and
/// back; and how far the bars of the introduction are in, from 0 to 1.
pub fn introduction(arena: &Arena) -> Option<((f32, f32), f32)> {
    // Not once the player has left: the view is theirs.
    let boss = arena.boss().filter(|_| arena.in_the_lair())?;
    let waking = boss.waking(arena.tick())?;
    let ease = |t: f32| {
        let t = t.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let shown = ease(waking / 0.2) * ease((1.0 - waking) / 0.15);
    let boxes = boss.every_part().map(|i| &arena.structures()[i]).filter(|s| !s.is_broken()).map(|s| s.bounds());
    let b = boxes.reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)))?;
    let (bx, by) = ((b.0 + b.2) as f32 / 2.0, (b.1 + b.3) as f32 / 2.0);
    let p = arena.player();
    // Not all the way: the player stays in view.
    let share = 0.65 * shown;
    Some(((p.x + (bx - p.x) * share, p.y + (by - p.y) * share), shown))
}

fn warning_shake(tick: u64) -> (f32, f32) {
    let t = tick as f32;
    (WARNING_SHAKE * (t * 0.9).sin(), WARNING_SHAKE * (t * 1.3).cos())
}

/// Whether an arrow leads the player to this structure when it is out of
/// view: a target, but for a boss still asleep.
pub fn is_shown_the_way_to(arena: &Arena, s: &Structure) -> bool {
    let asleep = arena.boss().is_some_and(|b| !b.is_awake());
    s.is_breakable() && !s.is_broken() && !(asleep && s.is_of_a_boss())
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

/// A cannon's state as the snapshot tool says it: its color, and ready or
/// reloading (its mouth shows how far along).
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
    fn a_doors_lights_stay_on_it_and_apart() {
        for (w, h) in [(12, 12), (18, 12), (12, 18), (60, 12), (12, 66)] {
            let door = Structure::door((100, 50, 100 + w, 50 + h), 0);
            for n in 1..=3 {
                let ((x, y, bw, bh), lights) = door_look(&door, &SHOT_LEVELS[..n]);
                assert_eq!(lights.len(), n);
                for (k, ((lx, ly, lw, lh), _)) in lights.iter().enumerate() {
                    assert!(*lw > 1.0 && lx >= &(x - 1e-3) && ly >= &(y - 1e-3), "{w}x{h}, {n}");
                    assert!(lx + lw <= x + bw + 1e-3 && ly + lh <= y + bh + 1e-3, "{w}x{h}, {n}");
                    for ((ox, oy, ..), _) in &lights[k + 1..] {
                        assert!(ox - (lx + lw) > 0.9 || oy - (ly + lh) > 0.9, "{w}x{h}, {n}: lights touch");
                    }
                }
            }
        }
    }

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

    #[test]
    fn the_bar_of_a_boss_has_one_for_each_part_that_empties_with_it() {
        let mut a = sim::adventure::Adventure::new(1, 2);
        a.skip_introduction();
        assert!(boss_bar(a.arena()).is_none(), "asleep");
        assert!(a.go_to_boss());
        a.step(sim::arena::Input::default());
        let bars = boss_bar(a.arena()).expect("it fights");
        // Two claws and a back.
        assert_eq!(bars.len(), 3);
        let (left, _, width, _) = BOSS_BAR;
        assert_eq!(bars[0].at.0, left);
        let ends = |b: &StrengthBar| b.at.0 + b.at.2 + BOSS_BAR_GAP;
        assert!(bars.windows(2).all(|b| (ends(&b[0]) - b[1].at.0).abs() < 1e-4));
        assert!((ends(&bars[2]) - left - width).abs() < 1e-4);
        assert!(bars.iter().all(|b| b.filled == 1.0));
        a.step(sim::arena::Input { bomb: true, ..Default::default() });
        (0..400).for_each(|_| {
            a.step(sim::arena::Input::default());
            a.add_hull(1);
        });
        let filled: f32 = boss_bar(a.arena()).expect("it still fights").iter().map(|b| b.filled).sum();
        assert!(filled < 3.0, "a bomb takes some of it: {filled}");
    }
}
