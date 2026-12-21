// SPDX-License-Identifier: GPL-3.0-or-later
//! Headless snapshot of the game: plays a short scripted scenario without
//! opening a window, then writes the map as a PNG and prints the state the
//! HUD would show. Lets reviewers (human or agent) check what the game shows.
//!
//! cargo run --release --bin snapshot -- OUT.png [options]
//!
//!   --ticks N           ticks to simulate (default 300; 180 ticks = 1 s)
//!   --wavelength L      wavelength of the shots, in cells (default 24, the
//!                       middle level)
//!   --fire-at SHOT[,SHOT...]  when the trigger is pressed (default 0). A
//!                       shot is T (tick), T:L (and its wavelength) or
//!                       T:L:DX:DY (and its aim, kept afterwards);
//!                       a press during a reload is lost, as in the game
//!   --no-fire           do not fire at all
//!   --move DX,DY        hold this movement direction the whole time
//!   --aim DX,DY         aim in this direction (default 1,0: to the right)
//!   --scale S           pixels per cell in the PNG, 1 to 8 (default 3)
//!   --view              only the player's view (one screen following the
//!                       player), as in the game; default: the whole map
//!   --map FILE          play this map, drawn as text (see `sim::map_text`);
//!                       default: the game's map, maps/first.map

use std::process::ExitCode;

use game::hud::{AIM_ALPHA, AIM_LENGTH, OUTLINE, OUTLINE_ALPHA, PLAYER, RELOAD, RELOAD_RADIUS, shot_summary};
use game::{colors, hud};
use macroquad::texture::Image;
use sim::arena::{Arena, Input, UNIT_RADIUS};
use sim::footprint::Side;
use sim::structure::Kind;
use sim::tuning::SHOT_LEVELS;
use sim::weapon::shot_wavelength;

const MAX_SCALE: usize = 8;
const USAGE: &str = "usage: snapshot OUT.png [--ticks N] [--wavelength L] [--fire-at T[:L[:DX:DY]],...] [--no-fire] \
                     [--move DX,DY] [--aim DX,DY] [--scale S] [--view] [--map FILE]";

struct Options {
    out: String,
    ticks: u64,
    wavelength: f32,
    fire_at: Vec<Shot>,
    move_dir: (f32, f32),
    aim: (f32, f32),
    scale: usize,
    /// Only the player's view, not the whole map.
    view: bool,
    /// A map file drawn as text, instead of the game's map.
    map: Option<String>,
}

/// A scripted press of the trigger.
#[derive(Clone, Copy)]
struct Shot {
    tick: u64,
    /// Overrides `--wavelength` for this shot.
    wavelength: Option<f32>,
    /// Aim from this shot on.
    aim: Option<(f32, f32)>,
}

/// Parses "T", "T:L" or "T:L:DX:DY".
fn shot(v: &str) -> Option<Shot> {
    let parts: Vec<&str> = v.split(':').collect();
    let number = |s: &str| s.trim().parse::<f32>().ok().filter(|x| x.is_finite());
    let tick = parts.first()?.trim().parse().ok()?;
    let wavelength = match parts.get(1) {
        Some(l) => Some(number(l).filter(|&l| l > 0.0)?),
        None => None,
    };
    let aim = match parts.len() {
        1 | 2 => None,
        4 => Some((number(parts[2])?, number(parts[3])?)).filter(|&(x, y)| x != 0.0 || y != 0.0),
        _ => return None,
    };
    if parts.len() == 4 && aim.is_none() {
        return None;
    }
    Some(Shot { tick, wavelength, aim })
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
        wavelength: SHOT_LEVELS[1],
        fire_at: vec![Shot { tick: 0, wavelength: None, aim: None }],
        move_dir: (0.0, 0.0),
        aim: (1.0, 0.0),
        scale: 3,
        view: false,
        map: None,
    };
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        let mut value = |name: &str| it.next().cloned().ok_or(format!("{name} needs a value"));
        let bad = |name: &str| format!("bad value for {name}");
        match arg.as_str() {
            "--ticks" => opts.ticks = value("--ticks")?.parse().map_err(|_| bad("--ticks"))?,
            "--wavelength" => opts.wavelength = value("--wavelength")?.parse().map_err(|_| bad("--wavelength"))?,
            "--scale" => opts.scale = value("--scale")?.parse().map_err(|_| bad("--scale"))?,
            "--view" => opts.view = true,
            "--map" => opts.map = Some(value("--map")?),
            "--no-fire" => opts.fire_at.clear(),
            "--fire-at" => {
                let list = value("--fire-at")?;
                opts.fire_at = list.split(',').map(|t| shot(t).ok_or(bad("--fire-at"))).collect::<Result<_, _>>()?;
                opts.fire_at.sort_by_key(|s| s.tick);
                opts.fire_at.dedup_by_key(|s| s.tick);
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
    if !(1..=MAX_SCALE).contains(&opts.scale) {
        return Err(format!("--scale must be between 1 and {MAX_SCALE}"));
    }
    if !opts.wavelength.is_finite() || opts.wavelength <= 0.0 {
        return Err("--wavelength must be a positive number".into());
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
    for st in arena.structures().iter().filter(|st| st.is_breakable() && !st.is_broken()) {
        let Some(arrow) = hud::target_arrow(corner, size, (p.x, p.y), st.bounds()) else { continue };
        let corners = arrow.corners().map(|(x, y)| ((x - corner.0) * s as f32, (y - corner.1) * s as f32));
        // Inside the triangle: on the same side of its three edges.
        let edge = |a: (f32, f32), b: (f32, f32), p: (f32, f32)| (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
        let color = colors::structure_color(st);
        let (xs, ys) = (corners.map(|c| c.0), corners.map(|c| c.1));
        let (left, right) = (xs.iter().cloned().fold(f32::MAX, f32::min), xs.iter().cloned().fold(f32::MIN, f32::max));
        let (top, bottom) = (ys.iter().cloned().fold(f32::MAX, f32::min), ys.iter().cloned().fold(f32::MIN, f32::max));
        for y in top.floor() as i64..=bottom.ceil() as i64 {
            for x in left.floor() as i64..=right.ceil() as i64 {
                let p = (x as f32 + 0.5, y as f32 + 0.5);
                let sides =
                    [edge(corners[0], corners[1], p), edge(corners[1], corners[2], p), edge(corners[2], corners[0], p)];
                if sides.iter().all(|&v| v >= 0.0) || sides.iter().all(|&v| v <= 0.0) {
                    canvas.put(x, y, color);
                }
            }
        }
    }
}

/// Draws the part of the map that starts at map cell `origin` and is
/// `size` cells large, `s` pixels per cell.
fn render(arena: &Arena, s: usize, wavelength: f32, origin: (usize, usize), size: (usize, usize)) -> Canvas {
    let (w, h) = (size.0 * s, size.1 * s);
    let mut canvas = Canvas { w, h, pixels: vec![[0; 4]; w * h] };
    // Map cells (continuous) to canvas pixels.
    let px = |x: f32| ((x - origin.0 as f32) * s as f32) as i64;
    let py = |y: f32| ((y - origin.1 as f32) * s as f32) as i64;
    for vy in 0..size.1 {
        for vx in 0..size.0 {
            let (cx, cy) = (vx + origin.0, vy + origin.1);
            let c = colors::cell_color(arena.value(cx, cy), arena.local_wavelength(cx, cy), arena.is_wall(cx, cy));
            for dy in 0..s {
                for dx in 0..s {
                    canvas.put((vx * s + dx) as i64, (vy * s + dy) as i64, c);
                }
            }
        }
    }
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
    for st in arena.structures() {
        let Some(look) = hud::structure_look(st, arena.tick()) else { continue };
        let (ox, oy) = look.origin;
        for &(y, x0, x1) in look.shape.spans() {
            let row = (ox + x0 as f32, oy + y as f32, (x1 - x0) as f32, 1.0);
            fill_rect(&mut canvas, row, &|_, _, _, _| look.fill);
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
        if let Some((bar, filled)) = look.bar {
            fill_rect(&mut canvas, bar, &|x, _, w, _| {
                if (x as f32) < w as f32 * filled { hud::STRENGTH_BAR } else { hud::STRENGTH_BAR_BACK }
            });
        }
    }
    // The player's cross, as in the game: it fills the player's body.
    let p = arena.player();
    let (cross_x, cross_y) = (px(p.x), py(p.y));
    let arm = UNIT_RADIUS * s as f32;
    let thickness = (s as i64 / 2).max(1);
    for d in -(arm as i64)..=arm as i64 {
        for t in 0..thickness {
            canvas.put(cross_x + d + t, cross_y + d, PLAYER);
            canvas.put(cross_x + d + t, cross_y - d, PLAYER);
        }
    }
    // Aim guide: the edges of the beam, as in the game.
    // Each pixel is blended once, however many samples land on it.
    let mut guide = std::collections::BTreeSet::new();
    let segments = arena
        .beam_guide(arena.player().aim(), wavelength, AIM_LENGTH)
        .map(|edge| edge.windows(2).map(|pair| (pair[0], pair[1])).collect::<Vec<_>>());
    for ((x0, y0), (x1, y1)) in segments.into_iter().flatten() {
        let steps = ((x1 - x0).hypot(y1 - y0) * s as f32 * 2.0).ceil().max(1.0) as usize;
        for k in 0..=steps {
            let t = k as f32 / steps as f32;
            let (x, y) = (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t);
            guide.insert((px(x), py(y)));
        }
    }
    // A dark outline first, then the line itself.
    let outline: std::collections::BTreeSet<(i64, i64)> =
        guide.iter().flat_map(|&(x, y)| [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]).collect();
    for &(x, y) in outline.difference(&guide) {
        canvas.blend(x, y, OUTLINE, OUTLINE_ALPHA);
    }
    for (x, y) in guide {
        canvas.blend(x, y, hud::aim_color(wavelength), AIM_ALPHA);
    }
    // Reload arc, clockwise from the top, as in the game.
    let reload = arena.player().reload_left(arena.tick());
    if reload > 0.0 {
        let radius = arm * RELOAD_RADIUS;
        let points = (radius * std::f32::consts::TAU * reload).ceil() as usize * 2;
        for k in 0..=points {
            let angle = -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * reload * k as f32 / points.max(1) as f32;
            let ax = cross_x + (radius * angle.cos()) as i64;
            let ay = cross_y + (radius * angle.sin()) as i64;
            // A dark outline around the arc, then the arc itself.
            for (ox, oy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                canvas.blend(ax + ox, ay + oy, OUTLINE, OUTLINE_ALPHA);
            }
            canvas.put(ax, ay, RELOAD);
        }
    }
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

    // The game clamps the wavelength; report what is actually fired.
    let mut wavelength = shot_wavelength(opts.wavelength);
    let map = match game::load_map(opts.map.as_deref()) {
        Ok(map) => map,
        Err(e) => {
            eprintln!("snapshot: {e}");
            return ExitCode::FAILURE;
        }
    };
    let mut arena = Arena::from_map(&map);
    let mut shots = 0;
    let mut aim = opts.aim;
    for tick in 0..opts.ticks {
        let pressed = opts.fire_at.iter().find(|s| s.tick == tick);
        if let Some(a) = pressed.and_then(|s| s.aim) {
            aim = a;
        }
        let fire = pressed.map(|s| s.wavelength.unwrap_or(wavelength));
        let events = arena.step(Input { move_dir: opts.move_dir, fire, aim });
        if let Some(shot) = events.fired {
            shots += 1;
            // Like the game, show the wavelength last fired.
            wavelength = shot.wavelength;
        }
    }

    let map = (arena.width(), arena.height());
    let (origin, size) = if opts.view {
        let p = arena.player();
        sim::map::view(map, (p.x, p.y))
    } else {
        ((0, 0), map)
    };
    let mut canvas = render(&arena, opts.scale, wavelength, origin, size);
    if opts.view {
        draw_target_arrows(&mut canvas, &arena, opts.scale, origin, size);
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
    let ready = p.ready(arena.tick());
    let peak = (0..arena.height())
        .flat_map(|y| (0..arena.width()).map(move |x| (x, y)))
        .fold(0.0f32, |m, (x, y)| m.max(arena.value(x, y).abs()));
    println!("wrote {} ({}x{})", opts.out, canvas.w, canvas.h);
    println!(
        "tick {}  player ({:.1}, {:.1})  aim ({:.2}, {:.2})  {}",
        arena.tick(),
        p.x,
        p.y,
        p.aim().0,
        p.aim().1,
        shot_summary(wavelength)
    );
    println!(
        "shots fired {shots} of {} presses  {}  bursts in flight {}",
        opts.fire_at.iter().filter(|s| s.tick < opts.ticks).count(),
        if ready {
            "ready to fire".to_owned()
        } else {
            format!("reloading ({:.0}% left)", 100.0 * p.reload_left(arena.tick()))
        },
        field.bursts().count()
    );
    println!("peak |u| on the map {peak:.3}  field energy {:.3}", field.energy());
    let states: Vec<String> = arena
        .structures()
        .iter()
        .enumerate()
        .map(|(i, st)| match st.kind() {
            Kind::Scenery => format!("#{i} scenery"),
            Kind::Breakable { color, .. } if st.is_broken() => format!("#{i} λ{color:.0} broken"),
            Kind::Breakable { color, .. } => format!("#{i} λ{color:.0} {:.0}%", 100.0 * st.damage()),
        })
        .collect();
    let (left, total) = arena.targets_left();
    println!("targets {left}/{total}  structures: {}", states.join("  "));
    ExitCode::SUCCESS
}
