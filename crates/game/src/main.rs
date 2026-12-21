// SPDX-License-Identifier: GPL-3.0-or-later
//! Frontend: owns the window and the main loop; the game itself is drawn
//! and driven by `arena`.

mod arena;
mod controls;
mod view;

use arena::ArenaView;
use std::process::ExitCode;

use game::MapSource;
use macroquad::prelude::*;
use view::{BACKGROUND, HUD_HEIGHT};

fn window_conf() -> Conf {
    Conf {
        window_title: "Grid simulator".to_owned(),
        window_width: 1280,
        window_height: 800 + HUD_HEIGHT as i32,
        high_dpi: true,
        ..Default::default()
    }
}

const USAGE: &str =
    "usage: game [MAP_FILE]   (a map drawn as text, see maps/first.map; default: a new random map each game)";

/// Reads the map before opening the window, so that a bad file is
/// reported in the terminal, not by a flashing window.
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let path = match &args[..] {
        [] => None,
        [flag] if flag == "--help" || flag == "-h" => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        [path] => Some(path.as_str()),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    let source = match path {
        None => MapSource::random(),
        Some(path) => match game::load_map(Some(path)) {
            Ok(map) => MapSource::fixed(map),
            Err(e) => {
                eprintln!("game: {e}");
                return ExitCode::FAILURE;
            }
        },
    };
    macroquad::Window::from_config(window_conf(), play(source));
    ExitCode::SUCCESS
}

async fn play(source: MapSource) {
    let mut game = ArenaView::new(source);
    loop {
        clear_background(BACKGROUND);
        if !game.frame() {
            break;
        }
        next_frame().await;
    }
}
