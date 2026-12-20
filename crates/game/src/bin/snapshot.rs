// SPDX-License-Identifier: GPL-3.0-or-later
//! Headless snapshot of the game: plays a short scripted scenario without
//! opening a window, then writes the map as a PNG and prints the state the
//! HUD would show. Lets reviewers (human or agent) check what the game shows.
//!
//! cargo run --release --bin snapshot -- OUT.png [options]
//!
//!   --ticks N           ticks to simulate (default 300; 180 ticks = 1 s)
//!   --wavelength L      wavelength of the shots, in cells (default 16)
//!   --fire-at T[,T...]  ticks at which the trigger is pressed (default 0);
//!                       a press during a reload is lost, as in the game
//!   --no-fire           do not fire at all
//!   --move DX,DY        hold this movement direction the whole time
//!   --scale S           pixels per cell in the PNG, 1 to 8 (default 3)

#[path = "../colors.rs"]
mod colors;

use std::process::ExitCode;

use macroquad::texture::Image;
use sim::arena::{Arena, Input, MAP_HEIGHT, MAP_WIDTH, MAX_SHOT_WAVELENGTH, PLAYER_RADIUS};
use sim::{MIN_WAVELENGTH, SPEED};

/// Same rate as the game, to report frequencies in Hz.
const RATE: f32 = 180.0;
const MAX_SCALE: usize = 8;
const PLAYER: [u8; 4] = [255, 255, 255, 255];
const RELOAD: [u8; 4] = [255, 230, 50, 255];
const USAGE: &str = "usage: snapshot OUT.png [--ticks N] [--wavelength L] [--fire-at T[,T...]] [--no-fire] \
                     [--move DX,DY] [--scale S]";

struct Options {
    out: String,
    ticks: u64,
    wavelength: f32,
    fire_at: Vec<u64>,
    move_dir: (f32, f32),
    scale: usize,
}

fn parse(args: &[String]) -> Result<Options, String> {
    let mut opts =
        Options { out: String::new(), ticks: 300, wavelength: 16.0, fire_at: vec![0], move_dir: (0.0, 0.0), scale: 3 };
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        let mut value = |name: &str| it.next().cloned().ok_or(format!("{name} needs a value"));
        let bad = |name: &str| format!("bad value for {name}");
        match arg.as_str() {
            "--ticks" => opts.ticks = value("--ticks")?.parse().map_err(|_| bad("--ticks"))?,
            "--wavelength" => opts.wavelength = value("--wavelength")?.parse().map_err(|_| bad("--wavelength"))?,
            "--scale" => opts.scale = value("--scale")?.parse().map_err(|_| bad("--scale"))?,
            "--no-fire" => opts.fire_at.clear(),
            "--fire-at" => {
                let list = value("--fire-at")?;
                opts.fire_at =
                    list.split(',').map(|t| t.parse().map_err(|_| bad("--fire-at"))).collect::<Result<_, _>>()?;
            }
            "--move" => {
                let v = value("--move")?;
                let (dx, dy) = v.split_once(',').ok_or(bad("--move"))?;
                opts.move_dir = (dx.parse().map_err(|_| bad("--move"))?, dy.parse().map_err(|_| bad("--move"))?);
            }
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
    if !opts.move_dir.0.is_finite() || !opts.move_dir.1.is_finite() {
        return Err("--move needs two numbers".into());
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
}

fn render(arena: &Arena, s: usize) -> Canvas {
    let (w, h) = (MAP_WIDTH * s, MAP_HEIGHT * s);
    let mut canvas = Canvas { w, h, pixels: vec![[0; 4]; w * h] };
    for cy in 0..MAP_HEIGHT {
        for cx in 0..MAP_WIDTH {
            let c = colors::cell_color(arena.value(cx, cy), arena.is_wall(cx, cy));
            for dy in 0..s {
                for dx in 0..s {
                    canvas.put((cx * s + dx) as i64, (cy * s + dy) as i64, c);
                }
            }
        }
    }
    // The player's cross, as in the game: it fills the player's body.
    let p = arena.player();
    let (px, py) = (p.x * s as f32, p.y * s as f32);
    let arm = PLAYER_RADIUS * s as f32;
    let thickness = (s as i64 / 2).max(1);
    for d in -(arm as i64)..=arm as i64 {
        for t in 0..thickness {
            canvas.put(px as i64 + d + t, py as i64 + d, PLAYER);
            canvas.put(px as i64 + d + t, py as i64 - d, PLAYER);
        }
    }
    // Reload arc, clockwise from the top, as in the game.
    let reload = arena.reload_left();
    if reload > 0.0 {
        let radius = arm * 1.6;
        let points = (radius * std::f32::consts::TAU * reload).ceil() as usize * 2;
        for k in 0..=points {
            let angle = -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * reload * k as f32 / points.max(1) as f32;
            canvas.put((px + radius * angle.cos()) as i64, (py + radius * angle.sin()) as i64, RELOAD);
        }
    }
    canvas
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opts = match parse(&args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("snapshot: {e}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };

    // The game clamps the wavelength; report what is actually fired.
    let wavelength = opts.wavelength.clamp(MIN_WAVELENGTH, MAX_SHOT_WAVELENGTH);
    let mut arena = Arena::new();
    let mut shots = 0;
    for tick in 0..opts.ticks {
        let pressed = opts.fire_at.contains(&tick);
        let fired = pressed && arena.ready();
        shots += fired as u32;
        arena.step(Input { move_dir: opts.move_dir, fire: pressed.then_some(wavelength) });
    }

    let canvas = render(&arena, opts.scale);
    let mut image = Image::gen_image_color(canvas.w as u16, canvas.h as u16, macroquad::color::BLACK);
    // export_png flips rows (it expects GPU order), so hand it bottom-up rows.
    for (y, row) in canvas.pixels.chunks(canvas.w).enumerate() {
        let start = (canvas.h - 1 - y) * canvas.w;
        image.get_image_data_mut()[start..start + canvas.w].copy_from_slice(row);
    }
    image.export_png(&opts.out);

    let field = arena.field();
    let p = arena.player();
    let peak = (0..MAP_HEIGHT)
        .flat_map(|y| (0..MAP_WIDTH).map(move |x| (x, y)))
        .fold(0.0f32, |m, (x, y)| m.max(arena.value(x, y).abs()));
    println!("wrote {} ({}x{})", opts.out, canvas.w, canvas.h);
    println!(
        "tick {}  player ({:.1}, {:.1})  wavelength {:.0} cells ({:.1} Hz)",
        field.tick(),
        p.x,
        p.y,
        wavelength,
        RATE * SPEED / wavelength
    );
    println!(
        "shots fired {shots} of {} presses  {}  bursts in flight {}",
        opts.fire_at.iter().filter(|&&t| t < opts.ticks).count(),
        if arena.ready() {
            "ready to fire".to_owned()
        } else {
            format!("reloading ({:.0}% left)", 100.0 * arena.reload_left())
        },
        field.bursts().count()
    );
    println!("peak |u| on the map {peak:.3}  field energy {:.3}", field.energy());
    ExitCode::SUCCESS
}
