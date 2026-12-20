// SPDX-License-Identifier: GPL-3.0-or-later
//! Headless snapshot of the game: plays a short scripted scenario without
//! opening a window, then writes the map as a PNG and prints the state.
//! Lets reviewers (human or agent) check what the game shows.
//!
//! cargo run --release --bin snapshot -- OUT.png [options]
//!
//!   --ticks N        ticks to simulate (default 300; 180 ticks = 1 s)
//!   --wavelength L   wavelength of the shot, in cells (default 16)
//!   --no-fire        do not fire
//!   --move DX,DY     hold this movement direction the whole time
//!   --scale S        pixels per cell in the PNG (default 3)

#[path = "../colors.rs"]
mod colors;

use std::process::ExitCode;

use macroquad::texture::Image;
use sim::arena::{Arena, Input};

const GRID_W: usize = 320;
const GRID_H: usize = 200;
const PLAYER: [u8; 4] = [255, 255, 255, 255];

struct Options {
    out: String,
    ticks: u64,
    wavelength: f32,
    fire: bool,
    move_dir: (f32, f32),
    scale: usize,
}

fn parse(args: &[String]) -> Result<Options, String> {
    let mut opts =
        Options { out: String::new(), ticks: 300, wavelength: 16.0, fire: true, move_dir: (0.0, 0.0), scale: 3 };
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        let mut value = |name: &str| it.next().cloned().ok_or(format!("{name} needs a value"));
        let bad = |name: &str| format!("bad value for {name}");
        match arg.as_str() {
            "--ticks" => opts.ticks = value("--ticks")?.parse().map_err(|_| bad("--ticks"))?,
            "--wavelength" => opts.wavelength = value("--wavelength")?.parse().map_err(|_| bad("--wavelength"))?,
            "--scale" => opts.scale = value("--scale")?.parse().map_err(|_| bad("--scale"))?,
            "--no-fire" => opts.fire = false,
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
    if opts.scale == 0 {
        return Err("--scale must be at least 1".into());
    }
    Ok(opts)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opts = match parse(&args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("snapshot: {e}\nusage: snapshot OUT.png [--ticks N] [--wavelength L] [--no-fire] [--move DX,DY] [--scale S]");
            return ExitCode::FAILURE;
        }
    };

    let mut arena = Arena::new(GRID_W, GRID_H);
    for tick in 0..opts.ticks {
        let fire = (opts.fire && tick == 0).then_some(opts.wavelength);
        arena.step(Input { move_dir: opts.move_dir, fire });
    }

    let s = opts.scale;
    let (w, h) = (GRID_W * s, GRID_H * s);
    let mut image = Image::gen_image_color(w as u16, h as u16, macroquad::color::BLACK);
    // export_png flips rows (it expects GPU order), so write rows bottom-up.
    let mut put = |x: usize, y: usize, c: [u8; 4]| {
        if x < w && y < h {
            image.get_image_data_mut()[(h - 1 - y) * w + x] = c;
        }
    };
    let field = arena.field();
    for (i, (&v, &wall)) in field.values().iter().zip(field.walls()).enumerate() {
        let (cx, cy) = (i % GRID_W, i / GRID_W);
        let c = colors::cell_color(v, wall);
        for dy in 0..s {
            for dx in 0..s {
                put(cx * s + dx, cy * s + dy, c);
            }
        }
    }
    // The player's cross, as in the game: arms 2.5 cells long.
    let p = arena.player();
    let (px, py) = ((p.x * s as f32) as i64, (p.y * s as f32) as i64);
    let arm = (2.5 * s as f32) as i64;
    for d in -arm..=arm {
        for t in 0..(s as i64 / 2).max(1) {
            for (x, y) in [(px + d + t, py + d), (px + d + t, py - d)] {
                if x >= 0 && y >= 0 {
                    put(x as usize, y as usize, PLAYER);
                }
            }
        }
    }
    image.export_png(&opts.out);

    let peak = field.values().iter().fold(0.0f32, |m, v| m.max(v.abs()));
    println!("wrote {} ({w}x{h})", opts.out);
    println!("tick {}  player ({:.1}, {:.1})  ready {}", field.tick(), p.x, p.y, arena.ready());
    println!("bursts in flight {}  peak |u| {peak:.3}  energy {:.3}", field.bursts().count(), field.energy());
    ExitCode::SUCCESS
}
