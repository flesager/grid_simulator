// SPDX-License-Identifier: GPL-3.0-or-later
//! Frontend: owns the window and the main loop; the game itself is drawn
//! and driven by `arena`.

mod arena;
mod controls;
mod view;

use arena::ArenaView;
use std::process::ExitCode;

use macroquad::prelude::*;
use sim::map::Map;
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

const USAGE: &str = "usage: game [MAP_FILE]   (a map drawn as text, see maps/first.map; default: that map)";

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
    let map = match game::load_map(path) {
        Ok(map) => map,
        Err(e) => {
            eprintln!("game: {e}");
            return ExitCode::FAILURE;
        }
    };
    macroquad::Window::from_config(window_conf(), play(map));
    ExitCode::SUCCESS
}

async fn play(map: Map) {
    let mut game = ArenaView::new(map);
    loop {
        clear_background(BACKGROUND);
        if !game.frame() {
            break;
        }
        next_frame().await;
    }
}
