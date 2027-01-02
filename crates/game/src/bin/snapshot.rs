// SPDX-License-Identifier: GPL-3.0-or-later
//! Headless snapshot of the game: plays a short scripted scenario without
//! opening a window, then writes the map as a PNG and prints the state the
//! HUD would show. Lets reviewers (human or agent) check what the game shows.
//!
//! cargo run --release --bin snapshot -- OUT.png [options]
//!
//!   --ticks N           ticks to simulate (default 300; 180 ticks = 1 s)
//!   --fire-at SHOT[,SHOT...]  when triggers are pressed (default, without
//!                       --hold: both cannons at tick 0). A shot is T
//!                       (tick: both cannons), T:C (C = left, right or
//!                       both) or T:C:DX:DY (and its aim, kept
//!                       afterwards); shots at the same tick add up; a
//!                       press on a reloading cannon is lost, as in the game
//!   --hold C            hold C's triggers (left, right or both) the whole
//!                       time: continuous fire
//!   --no-fire           do not press any trigger (not with --fire-at or
//!                       --hold)
//!   --move DX,DY        hold this movement direction the whole time
//!   --aim DX,DY         aim in this direction (default 1,0: to the right)
//!   --scale S           pixels per cell in the PNG, 1 to 8 (default 3)
//!   --view              only the player's view (one screen following the
//!                       player), as in the game; default: the whole map
//!   --map FILE          play this map, drawn as text (see `sim::map_text`);
//!                       default: the game's map, maps/first.map
//!   --path SEED:LEVEL   play the adventure's LEVEL (1 to 100) drawn from SEED
//!   --boss              with --path: start in front of the level's boss
//!   --land SEED:LAND    play the survival mode on the field of LAND (1 to 10) drawn from SEED, all
//!                       of its bosses beaten; with --boss, from the medal of one that is back
//!   --wave N            with --land: from this wave on
//!   --worn NAME,...     with --boss: without these parts of it, a second after it wakes
//!   --room N            with --path: start in the Nth room of the way, from 0
//!   --color-blind       the color-blind palette
//!   --tension T         draw the waves as in a fight this tense, 0 to 1 (default: as it is)
//!   --no-effects        without the halo and the tearing of the waves, as the setting does
//!   --outlines          the outline of the rock by night, as the setting shows it
//!   --bomb T            drop a bomb at tick T
//!   --act T,T...        press the action key at these ticks
//!   --generate SEED     play the game the window plays with seed SEED
//!                       (shown on its game-over screen): that random map,
//!                       in the same waves of enemies
//!   --waves SEED        play in waves of enemies drawn from SEED (on
//!                       another map, or other waves on a random one)

use std::process::ExitCode;

use game::echo;
use game::night::{self, Night};
use game::play::Play;
use game::returns::{Returns, faded};
use game::shapes::{Part, Shape};
use game::soundtrack::Soundtrack;
use game::{MapSource, bomb, colors, hud, waves};
use macroquad::texture::Image;
use sim::adventure::{Adventure, LEVELS};
use sim::arena::{Arena, Input};
use sim::footprint::Side;
use sim::structure::Kind;
use sim::structure::Structure;
use sim::survival::LANDS;

/// Largest image made, in pixels: a 24 by 24 screens map at one pixel per
/// cell fits.
const MAX_PIXELS: usize = 100_000_000;

const MAX_SCALE: usize = 8;
const USAGE: &str = "usage: snapshot OUT.png [--ticks N] [--fire-at T[:C[:DX:DY]],...] [--hold C] [--no-fire] \
                     [--move DX,DY] [--aim DX,DY] [--scale S] [--view] [--map FILE] [--generate SEED] [--path SEED:LEVEL [--boss [--worn NAME,...] | --room N]] [--land SEED:LAND [--wave N] [--boss]] [--color-blind] [--outlines] [--tension T] [--no-effects] [--waves SEED] [--bomb T] [--act T,T...]   (C: left, right or both)";

struct Options {
    out: String,
    ticks: u64,
    fire_at: Vec<Shot>,
    /// Triggers held the whole time (left, right).
    hold: [bool; 2],
    move_dir: (f32, f32),
    aim: (f32, f32),
    scale: usize,
    /// How tense the fight looks, if not as it is.
    tension: Option<f32>,
    /// Only the player's view, not the whole map.
    view: bool,
    /// A map file drawn as text, instead of the game's map.
    map: Option<String>,
    /// A random map from this seed, instead of the game's map.
    generate: Option<u64>,
    path: Option<(u64, u32)>,
    land: Option<(u64, u32)>,
    wave: u32,
    boss: bool,
    worn: Vec<String>,
    /// The room of the path to start in.
    room: Option<usize>,
    /// The tick a bomb is dropped at.
    bomb: Option<u64>,
    /// The ticks the action key is pressed at.
    act: Vec<u64>,
    /// Play in waves of enemies drawn from this seed.
    waves: Option<u64>,
}

/// A scripted press of triggers.
#[derive(Clone, Copy)]
struct Shot {
    tick: u64,
    /// The cannons' triggers pressed (left, right).
    cannons: [bool; 2],
    /// Aim from this shot on.
    aim: Option<(f32, f32)>,
}

/// Parses "left", "right" or "both" into the triggers they press.
fn cannons(v: &str) -> Option<[bool; 2]> {
    match v.trim() {
        "left" => Some([true, false]),
        "right" => Some([false, true]),
        "both" => Some([true, true]),
        _ => None,
    }
}

/// Parses "T", "T:C" or "T:C:DX:DY".
fn shot(v: &str) -> Option<Shot> {
    let parts: Vec<&str> = v.split(':').collect();
    let number = |s: &str| s.trim().parse::<f32>().ok().filter(|x| x.is_finite());
    let tick = parts.first()?.trim().parse().ok()?;
    let which = match parts.get(1) {
        Some(c) => cannons(c)?,
        None => [true, true],
    };
    let aim = match parts.len() {
        1 | 2 => None,
        4 => Some((number(parts[2])?, number(parts[3])?)).filter(|&(x, y)| x != 0.0 || y != 0.0),
        _ => return None,
    };
    if parts.len() == 4 && aim.is_none() {
        return None;
    }
    Some(Shot { tick, cannons: which, aim })
}

/// Parses "DX,DY" into two finite numbers.
fn pair(v: &str) -> Option<(f32, f32)> {
    let (a, b) = v.split_once(',')?;
    let (a, b): (f32, f32) = (a.trim().parse().ok()?, b.trim().parse().ok()?);
    (a.is_finite() && b.is_finite()).then_some((a, b))
}

fn parse(args: &[String]) -> Result<Options, String> {
    let mut opts = Options {
        out: String::new(),
        ticks: 300,
        fire_at: Vec::new(),
        hold: [false; 2],
        move_dir: (0.0, 0.0),
        aim: (1.0, 0.0),
        scale: 3,
        tension: None,
        view: false,
        map: None,
        generate: None,
        path: None,
        land: None,
        wave: 1,
        boss: false,
        worn: Vec::new(),
        room: None,
        bomb: None,
        act: Vec::new(),
        waves: None,
    };
    let (mut fire_at, mut no_fire) = (None, false);
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        let mut value = |name: &str| it.next().cloned().ok_or(format!("{name} needs a value"));
        let bad = |name: &str| format!("bad value for {name}");
        match arg.as_str() {
            "--ticks" => opts.ticks = value("--ticks")?.parse().map_err(|_| bad("--ticks"))?,
            "--hold" => opts.hold = cannons(&value("--hold")?).ok_or(bad("--hold"))?,
            "--scale" => opts.scale = value("--scale")?.parse().map_err(|_| bad("--scale"))?,
            "--view" => opts.view = true,
            "--tension" => {
                let tension = value("--tension")?.parse().ok().filter(|t| (0.0..=1.0).contains(t));
                opts.tension = Some(tension.ok_or(bad("--tension"))?);
            }
            "--no-effects" => waves::set_effects(false),
            "--map" => opts.map = Some(value("--map")?),
            "--boss" => opts.boss = true,
            "--worn" => opts.worn = value("--worn")?.split(',').map(str::to_owned).collect(),
            "--room" => opts.room = Some(value("--room")?.parse().map_err(|_| bad("--room"))?),
            "--color-blind" => colors::set_palette(colors::Palette::ColorBlind),
            "--outlines" => night::set_outlines(true),
            "--act" => {
                let list = value("--act")?;
                opts.act = list.split(',').map(|t| t.parse().map_err(|_| bad("--act"))).collect::<Result<_, _>>()?;
            }
            "--bomb" => opts.bomb = Some(value("--bomb")?.parse().map_err(|_| "--bomb takes a tick".to_owned())?),
            "--path" => {
                let v = value("--path")?;
                let (seed, level) = v.split_once(':').ok_or_else(|| bad("--path"))?;
                let level = level.parse().ok().filter(|l| (1..=LEVELS).contains(l)).ok_or_else(|| bad("--path"))?;
                opts.path = Some((seed.parse().map_err(|_| bad("--path"))?, level));
            }
            "--land" => {
                let v = value("--land")?;
                let (seed, land) = v.split_once(':').ok_or_else(|| bad("--land"))?;
                let land = land.parse().ok().filter(|land| (1..=LANDS).contains(land)).ok_or_else(|| bad("--land"))?;
                opts.land = Some((seed.parse().map_err(|_| bad("--land"))?, land));
            }
            "--wave" => opts.wave = value("--wave")?.parse().map_err(|_| bad("--wave"))?,
            "--generate" => opts.generate = Some(value("--generate")?.parse().map_err(|_| bad("--generate"))?),
            "--waves" => opts.waves = Some(value("--waves")?.parse().map_err(|_| bad("--waves"))?),
            "--no-fire" => no_fire = true,
            "--fire-at" => {
                let list = value("--fire-at")?;
                let shots: Vec<Shot> =
                    list.split(',').map(|t| shot(t).ok_or(bad("--fire-at"))).collect::<Result<_, _>>()?;
                fire_at = Some(shots);
            }
            "--move" => opts.move_dir = pair(&value("--move")?).ok_or(bad("--move"))?,
            "--aim" => opts.aim = pair(&value("--aim")?).filter(|&(x, y)| x != 0.0 || y != 0.0).ok_or(bad("--aim"))?,
            other if other.starts_with("--") => return Err(format!("unknown option {other}")),
            path if opts.out.is_empty() => opts.out = path.to_owned(),
            extra => return Err(format!("unexpected argument {extra}")),
        }
    }
    if opts.out.is_empty() {
        return Err("missing output path".into());
    }
    let held = opts.hold.contains(&true);
    if no_fire && (held || fire_at.is_some()) {
        return Err("--no-fire goes with neither --fire-at nor --hold".into());
    }
    // Without a script, one shot of both cannons at the start, unless a
    // trigger is held or no fire is asked for.
    let default = (!no_fire && !held).then_some(Shot { tick: 0, cannons: [true, true], aim: None });
    opts.fire_at = fire_at.unwrap_or_else(|| default.into_iter().collect());
    if !(1..=MAX_SCALE).contains(&opts.scale) {
        return Err(format!("--scale must be between 1 and {MAX_SCALE}"));
    }
    Ok(opts)
}

/// RGBA image, top row first.
struct Canvas {
    w: usize,
    h: usize,
    pixels: Vec<[u8; 4]>,
}

impl Canvas {
    fn put(&mut self, x: i64, y: i64, c: [u8; 4]) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.pixels[y as usize * self.w + x as usize] = c;
        }
    }

    /// Draws `c` over the pixel at `alpha` opacity.
    fn blend(&mut self, x: i64, y: i64, c: [u8; 4], alpha: f32) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            let px = &mut self.pixels[y as usize * self.w + x as usize];
            for k in 0..3 {
                px[k] = (px[k] as f32 * (1.0 - alpha) + c[k] as f32 * alpha) as u8;
            }
        }
    }
}

/// Arrows toward targets out of view, as in the game (see
/// `hud::target_arrow`): filled triangles in the target's color.
fn draw_target_arrows(canvas: &mut Canvas, arena: &Arena, s: usize, origin: (usize, usize), size: (usize, usize)) {
    let corner = (origin.0 as f32, origin.1 as f32);
    let p = arena.player();
    for st in arena.structures().iter().filter(|st| hud::is_shown_the_way_to(arena, st)) {
        let Some(arrow) = hud::target_arrow(corner, size, (p.x, p.y), st.bounds()) else { continue };
        let corners = arrow.corners().map(|(x, y)| ((x - corner.0) * s as f32, (y - corner.1) * s as f32));
        fill_triangle(canvas, corners, colors::structure_color(st));
    }
}

/// Fills a triangle given in canvas pixels.
fn fill_triangle(canvas: &mut Canvas, corners: [(f32, f32); 3], color: [u8; 4]) {
    // Inside the triangle: on the same side of its three edges.
    let edge = |a: (f32, f32), b: (f32, f32), p: (f32, f32)| (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
    let (xs, ys) = (corners.map(|c| c.0), corners.map(|c| c.1));
    let (left, right) = (xs.iter().cloned().fold(f32::MAX, f32::min), xs.iter().cloned().fold(f32::MIN, f32::max));
    let (top, bottom) = (ys.iter().cloned().fold(f32::MAX, f32::min), ys.iter().cloned().fold(f32::MIN, f32::max));
    for y in top.floor() as i64..=bottom.ceil() as i64 {
        for x in left.floor() as i64..=right.ceil() as i64 {
            let p = (x as f32 + 0.5, y as f32 + 0.5);
            let sides =
                [edge(corners[0], corners[1], p), edge(corners[1], corners[2], p), edge(corners[2], corners[0], p)];
            if sides.iter().all(|&v| v >= 0.0) || sides.iter().all(|&v| v <= 0.0) {
                canvas.blend(x, y, color, color[3] as f32 / 255.0);
            }
        }
    }
}

/// Fills a disc given in canvas pixels.
fn fill_disc(canvas: &mut Canvas, (cx, cy): (f32, f32), radius: f32, color: [u8; 4]) {
    for y in (cy - radius).floor() as i64..=(cy + radius).ceil() as i64 {
        for x in (cx - radius).floor() as i64..=(cx + radius).ceil() as i64 {
            if (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy) <= radius {
                canvas.blend(x, y, color, color[3] as f32 / 255.0);
            }
        }
    }
}

/// Draws the part of the map that starts at map cell `origin` and is
/// `size` cells large, `s` pixels per cell.
fn render(
    play: &Play,
    (night, returns, look): (Option<&Night>, &Returns, waves::Look),
    s: usize,
    origin: (usize, usize),
    size: (usize, usize),
) -> Canvas {
    let arena = play.arena();
    let (w, h) = (size.0 * s, size.1 * s);
    let mut canvas = Canvas { w, h, pixels: vec![[0; 4]; w * h] };
    // Map cells (continuous) to canvas pixels.
    let px = |x: f32| ((x - origin.0 as f32) * s as f32) as i64;
    let py = |y: f32| ((y - origin.1 as f32) * s as f32) as i64;
    // The waves, as the graphics card draws them in the game.
    let painter = colors::WavePainter::new();
    let mut cells = vec![[0; 4]; 2 * size.0 * size.1];
    sim::fill_rows(&mut cells, 2 * size.0, |y, row| waves::row(&painter, arena, y + origin.1, origin.0, row));
    let sheet = waves::Sheet { pixels: &cells, cells: size, corner: origin };
    sim::fill_rows(&mut canvas.pixels, w, |y, row| {
        let at = |v: usize| (v as f32 + 0.5) / s as f32;
        row.iter_mut().enumerate().for_each(|(x, pixel)| *pixel = sheet.color((at(x), at(y)), look));
    });
    // Structures over the grid, as in the game (see `hud::structure_look`).
    let fill_rect =
        |canvas: &mut Canvas, (x, y, w, h): (f32, f32, f32, f32), paint: &dyn Fn(i64, i64, i64, i64) -> [u8; 4]| {
            let (left, top, right, bottom) = (px(x), py(y), px(x + w), py(y + h));
            for yy in top..bottom {
                for xx in left..right {
                    canvas.put(xx, yy, paint(xx - left, yy - top, right - left, bottom - top));
                }
            }
        };
    let (left, top) = (origin.0 as f32, origin.1 as f32);
    let view = (left, top, left + size.0 as f32, top + size.1 as f32);
    let to_pixels = |(x, y): (f32, f32)| ((x - origin.0 as f32) * s as f32, (y - origin.1 as f32) * s as f32);
    let paint = |canvas: &mut Canvas, parts: Vec<Part>| {
        for Part { shape, color } in parts {
            match shape {
                Shape::Disc(center, radius) => fill_disc(canvas, to_pixels(center), radius * s as f32, color),
                Shape::Fan(points) => {
                    let points: Vec<_> = points.into_iter().map(to_pixels).collect();
                    for pair in points[1..].windows(2) {
                        fill_triangle(canvas, [points[0], pair[0], pair[1]], color);
                    }
                }
            }
        }
    };
    paint(&mut canvas, game::decor::ground(play, view));
    // The adventure's checkpoints, under them.
    for (at, passed) in play.adventure().into_iter().flat_map(|a| a.checkpoints()) {
        for (radius, alpha) in hud::checkpoint_rings(passed) {
            let points = (radius * s as f32 * std::f32::consts::TAU).ceil() as usize;
            for k in 0..points {
                let angle = std::f32::consts::TAU * k as f32 / points as f32;
                let (x, y) = (px(at.0 + radius * angle.cos()), py(at.1 + radius * angle.sin()));
                canvas.blend(x, y, hud::CHECKPOINT, alpha);
            }
        }
    }
    let mut bars = Vec::new();
    // The rock, in the theme of the level, then the night over it.
    if let Some(rock) = game::decor::Bedrock::of(play).map(|rock| rock.paint(colors::palette())) {
        for j in 0..h {
            for i in 0..w {
                let at = |v: usize, from: usize| from as f32 + (v as f32 + 0.5) / s as f32;
                let (x, y) = (at(i, origin.0), at(j, origin.1));
                if let Some(color) = rock.color(x, y) {
                    canvas.put(i as i64, j as i64, faded(color, returns.color_at((x, y), arena.tick())));
                }
            }
        }
    }
    if let Some(night) = night {
        for (j, i) in (0..h).flat_map(|j| (0..w).map(move |i| (j, i))) {
            // Between the middles of four squares, as the screen smooths them.
            let at = |v: usize, from: usize| (from as f32 + (v as f32 + 0.5) / s as f32) / night::GRAIN as f32 - 0.5;
            let (x, y) = (at(i, origin.0).max(0.0), at(j, origin.1).max(0.0));
            let (kx, ky, fx, fy) = (x as usize, y as usize, x.fract(), y.fract());
            let row = |y: usize| night.veil(arena, (kx, y)) * (1.0 - fx) + night.veil(arena, (kx + 1, y)) * fx;
            canvas.blend(i as i64, j as i64, night::VEIL, row(ky) * (1.0 - fy) + row(ky + 1) * fy);
        }
    }
    let mut draw = |canvas: &mut Canvas, st: &Structure| {
        let Some(look) = hud::structure_look(arena, st) else { return };
        let (ox, oy) = look.origin;
        for &(y, x0, x1) in look.shape.spans() {
            let row = (ox + x0 as f32, oy + y as f32, (x1 - x0) as f32, 1.0);
            fill_rect(canvas, row, &|_, _, _, _| look.fill);
        }
        let at = |(x, y): (f32, f32)| ((x - origin.0 as f32) * s as f32, (y - origin.1 as f32) * s as f32);
        if let Some((shape, (left, top))) = look.marks {
            for &(y, x0, x1) in shape.spans() {
                fill_rect(canvas, (left + x0 as f32, top + y as f32, (x1 - x0) as f32, 1.0), &|_, _, _, _| hud::BARREL);
            }
        }
        if let Some(e) = &look.exchanger {
            fill_rect(canvas, e.band, &|_, _, _, _| e.band_color);
            fill_triangle(canvas, e.arrow.map(at), e.arrow_color);
        }
        if let Some((corners, color)) = look.diamond {
            let [a, b, c, d] = corners.map(at);
            fill_triangle(canvas, [a, b, c], color);
            fill_triangle(canvas, [a, c, d], color);
        }
        // The outline: one pixel inside each side the shape shows.
        for edge in look.shape.outline() {
            let (from, to) =
                ((ox + edge.from.0 as f32, oy + edge.from.1 as f32), (ox + edge.to.0 as f32, oy + edge.to.1 as f32));
            let (x0, y0, x1, y1) = (px(from.0), py(from.1), px(to.0), py(to.1));
            let pixels: Vec<(i64, i64)> = match edge.side {
                Side::Top => (x0..x1).map(|x| (x, y0)).collect(),
                Side::Bottom => (x0..x1).map(|x| (x, y0 - 1)).collect(),
                Side::Left => (y0..y1).map(|y| (x0, y)).collect(),
                Side::Right => (y0..y1).map(|y| (x0 - 1, y)).collect(),
            };
            for (x, y) in pixels {
                canvas.put(x, y, hud::STRUCTURE_OUTLINE);
            }
        }
        // A generator's core and a shield's ring, as in the game.
        if let Some(core) = look.core {
            fill_rect(canvas, core, &|_, _, _, _| hud::BARREL);
        }
        if let Some(((cx, cy), radius)) = look.ring {
            let points = (radius * s as f32 * std::f32::consts::TAU).ceil() as usize * 2;
            for k in 0..points {
                let angle = std::f32::consts::TAU * k as f32 / points as f32;
                canvas.put(px(cx + radius * angle.cos()), py(cy + radius * angle.sin()), hud::SHIELD);
            }
        }
        bars.extend(look.bar);
    };
    // Those of a boss last, over the decor.
    let (of_a_boss, others): (Vec<_>, Vec<_>) = arena.structures().iter().partition(|s| s.is_of_a_boss());
    others.into_iter().filter(|s| !s.is_bedrock()).for_each(|s| draw(&mut canvas, s));
    paint(&mut canvas, game::decor::things(play, view));
    of_a_boss.into_iter().for_each(|s| draw(&mut canvas, s));
    for hud::StrengthBar { at: bar, filled, color, .. } in bars {
        let ((x, y, w, h), edge) = (bar, hud::STRENGTH_BAR_EDGE);
        let around = (x - edge, y - edge, w + 2.0 * edge, h + 2.0 * edge);
        fill_rect(&mut canvas, around, &|_, _, _, _| hud::STRENGTH_BAR_BACK);
        fill_rect(&mut canvas, bar, &|x, _, w, _| {
            if (x as f32) < w as f32 * filled { color } else { hud::STRENGTH_BAR_BACK }
        });
    }
    for p in arena.projectiles() {
        let center = ((p.at.0 - origin.0 as f32) * s as f32, (p.at.1 - origin.1 as f32) * s as f32);
        for (radius, color) in hud::projectile_look(p, arena.tick()) {
            fill_disc(&mut canvas, center, radius * s as f32, color);
        }
    }
    // The aim trace, as in the game.
    for (from, to, alpha) in hud::aim_trace(arena, arena.player().aim()) {
        let steps = ((to.0 - from.0).hypot(to.1 - from.1) * s as f32 * 2.0).ceil().max(1.0) as usize;
        let pixels: std::collections::BTreeSet<(i64, i64)> = (0..=steps)
            .map(|k| k as f32 / steps as f32)
            .map(|t| (px(from.0 + (to.0 - from.0) * t), py(from.1 + (to.1 - from.1) * t)))
            .collect();
        // A dark outline first, then the dash itself.
        let outline: std::collections::BTreeSet<(i64, i64)> =
            pixels.iter().flat_map(|&(x, y)| [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]).collect();
        for &(x, y) in outline.difference(&pixels) {
            canvas.blend(x, y, hud::OUTLINE, hud::OUTLINE_ALPHA * alpha);
        }
        for (x, y) in pixels {
            canvas.blend(x, y, hud::TRACE, alpha);
        }
    }
    // What the player steers, as in the game.
    if let Some(light) = bomb::glare(arena) {
        let (w, h) = (canvas.w as i64, canvas.h as i64);
        for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
            canvas.blend(x, y, light, light[3] as f32 / 255.0);
        }
    }
    paint(&mut canvas, hud::boss_signs(arena, view));
    paint(&mut canvas, game::decor::set_off(arena));
    paint(&mut canvas, bomb::look(arena));
    paint(&mut canvas, game::decor::charge(arena));
    paint(&mut canvas, echo::of(arena));
    // The boss's bar, without its name.
    for hud::StrengthBar { at: (x, y, w, h), filled, color, edged } in hud::boss_bar(arena).into_iter().flatten() {
        let (wide, high) = (size.0 as f32, size.1 as f32);
        let (x, y, w, h) = (left + x * wide, top + y * high, w * wide, h * high);
        if edged {
            fill_rect(&mut canvas, (x - 0.5, y - 0.5, w + 1.0, h + 1.0), &|_, _, _, _| hud::STRENGTH_BAR);
        }
        fill_rect(&mut canvas, (x, y, w, h), &|_, _, _, _| hud::STRENGTH_BAR_BACK);
        fill_rect(&mut canvas, (x, y, w * filled, h), &|_, _, _, _| color);
    }
    paint(&mut canvas, game::decor::signs(arena, view));
    canvas
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let opts = match parse(&args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("snapshot: {e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };

    if [opts.generate.is_some(), opts.path.is_some(), opts.map.is_some()].iter().filter(|&&given| given).count() > 1 {
        eprintln!("snapshot: give only one of --map, --generate and --path");
        return ExitCode::FAILURE;
    }
    let random = opts.generate.map(MapSource::Random);
    let map = match (&random, opts.path) {
        (Some(source), _) => Ok(source.map()),
        (None, Some((seed, level))) => Ok(sim::adventure::path_of(seed, level).map),
        (None, None) => game::load_map(opts.map.as_deref()),
    };
    let map = match map {
        Ok(map) => map,
        Err(e) => {
            eprintln!("snapshot: {e}");
            return ExitCode::FAILURE;
        }
    };
    let waves = opts.waves.or(random.map(|source| source.wave_seed()));
    let field = opts.land.map(|(seed, land)| MapSource::Survival { seed, land, reached: LEVELS + 1 }.start());
    let mut play = match (opts.path, waves) {
        _ if field.is_some() => {
            let mut play = field.expect("a field");
            if let Play::Survival(s) = &mut play {
                s.skip_to(opts.wave);
                if opts.boss {
                    assert!(s.skip_to_the_boss(), "all of them were beaten");
                }
            }
            play
        }
        (Some((seed, level)), None) => {
            let mut a = Adventure::new(seed, level);
            if opts.room.is_some_and(|room| !a.go_to_room(room)) {
                eprintln!("snapshot: no such room at level {level}");
                return ExitCode::FAILURE;
            }
            if opts.boss && !a.go_to_boss() {
                eprintln!("snapshot: no boss at level {level}");
                return ExitCode::FAILURE;
            }
            Play::Adventure(Box::new(a))
        }
        _ => {
            let mut arena = Arena::from_map(&map);
            if let Some(seed) = waves {
                arena.start_waves(seed);
            }
            Play::OpenMap(Box::new(arena))
        }
    };
    let mut shots = [0; 2];
    let mut aim = opts.aim;
    let mut night = Night::of(&play);
    let mut soundtrack = Soundtrack::of(&play);
    for tick in 0..opts.ticks {
        // A second into its fight, once it is up; one after the other: one may come out of another.
        if let (Some(name), Play::Adventure(a)) =
            (tick.checked_sub(800).and_then(|t| opts.worn.get(t as usize)), &mut play)
        {
            a.wear_the_boss(name);
        }
        // Every press at this tick: their triggers add up, the last aim
        // given wins.
        let pressed: Vec<&Shot> = opts.fire_at.iter().filter(|s| s.tick == tick).collect();
        if let Some(a) = pressed.iter().rev().find_map(|s| s.aim) {
            aim = a;
        }
        let fire = [0, 1].map(|k| opts.hold[k] || pressed.iter().any(|s| s.cannons[k]));
        let (events, progress) = play.step(Input {
            move_dir: opts.move_dir,
            fire,
            aim,
            bomb: opts.bomb == Some(tick),
            action: opts.act.contains(&tick),
        });
        for shot in &events.fired {
            shots[shot.cannon] += 1;
        }
        if let Some(night) = &mut night {
            night.watch(play.arena(), (0, 0, play.arena().width(), play.arena().height()));
        }
        soundtrack.tick(&play, &events, &progress);
    }

    let arena = play.arena();
    let map = (arena.width(), arena.height());
    let (origin, size) = if opts.view {
        let p = arena.player();
        sim::map::view(map, (p.x, p.y))
    } else {
        ((0, 0), map)
    };
    // The image's sides are 16-bit numbers, and it takes about 12 bytes of
    // memory per pixel to make.
    let (width, height) = (size.0 * opts.scale, size.1 * opts.scale);
    if width.max(height) > u16::MAX as usize || width * height > MAX_PIXELS {
        eprintln!("snapshot: a {width}x{height} image is too large: use a smaller --scale, or --view");
        return ExitCode::FAILURE;
    }
    let look = waves::Look::of(opts.tension.unwrap_or(soundtrack.tension()));
    let mut canvas = render(&play, (night.as_ref(), soundtrack.returns(), look), opts.scale, origin, size);
    if opts.view {
        draw_target_arrows(&mut canvas, arena, opts.scale, origin, size);
    }
    let mut image = Image::gen_image_color(canvas.w as u16, canvas.h as u16, macroquad::color::BLACK);
    // export_png flips rows (it expects GPU order), so hand it bottom-up rows.
    for (y, row) in canvas.pixels.chunks(canvas.w).enumerate() {
        let start = (canvas.h - 1 - y) * canvas.w;
        image.get_image_data_mut()[start..start + canvas.w].copy_from_slice(row);
    }
    image.export_png(&opts.out);

    let field = arena.field();
    let p = *arena.player();
    let peak = (0..arena.height())
        .flat_map(|y| (0..arena.width()).map(move |x| (x, y)))
        .fold(0.0f32, |m, (x, y)| m.max(arena.value(x, y).abs()));
    println!("wrote {} ({}x{})", opts.out, canvas.w, canvas.h);
    println!("tick {}  player ({:.1}, {:.1})  aim ({:.2}, {:.2})", arena.tick(), p.x, p.y, p.aim().0, p.aim().1);
    let [left, right] = p.cannons().map(|c| hud::cannon_status(&c, arena.tick()));
    println!(
        "shots fired: left cannon {} ({left}), right cannon {} ({right})  bursts in flight {}",
        shots[0],
        shots[1],
        field.bursts().count()
    );
    println!("peak |u| on the map {peak:.3}  field energy {:.3}", field.energy());
    // Scenery is counted; breakable structures are listed one by one.
    let scenery = arena.structures().iter().filter(|st| st.kind() == Kind::Scenery).count();
    let mirrors = arena.structures().iter().filter(|st| st.is_mirror()).count();
    let states: Vec<String> = arena
        .structures()
        .iter()
        .enumerate()
        .filter_map(|(i, st)| {
            if let Some(e) = st.exchange() {
                let charge = 100.0 * st.charge();
                return Some(format!("#{i} exchanger λ{:.0} to λ{:.0}, charge {charge:.0}%", e.input, e.output));
            }
            if let Some(t) = st.as_trigger() {
                let state = if st.is_on() { "on".to_owned() } else { format!("{:.0}%", 100.0 * st.charge()) };
                return Some(format!("#{i} trigger λ{:.0} of lock {} {state}", t.color, t.lock));
            }
            if let Some(lock) = st.door_lock() {
                return Some(format!("#{i} door {lock} {}", if st.is_open() { "open" } else { "closed" }));
            }
            let Kind::Breakable { color, .. } = st.kind() else { return None };
            let what = match (st.spawner(), st.shield()) {
                (Some(_), _) => " generator",
                (_, Some(_)) => " shielded",
                _ if st.is_enemy() => " ship",
                _ => "",
            };
            let state = if st.is_broken() { "broken".to_owned() } else { format!("{:.0}%", 100.0 * st.damage()) };
            Some(format!("#{i}{what} λ{color:.0} {state}"))
        })
        .collect();
    let (left, total) = arena.targets_left();
    let wave = arena.waves().map_or("no waves".to_owned(), |w| format!("wave {}", w.number()));
    if let Some(s) = play.survival() {
        println!("land {}  wave {}  score {}  {:?}", s.land(), s.wave(), s.score(), s.phase());
    }
    println!("{wave}  hull {}{}", p.hull(), if arena.is_over() { "  GAME OVER" } else { "" });
    println!("scenery {scenery} (mirrors {mirrors})  targets {left}/{total}: {}", states.join("  "));
    ExitCode::SUCCESS
}
