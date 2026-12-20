// SPDX-License-Identifier: GPL-3.0-or-later
//! Frontend: owns the window and the main loop, and switches between the
//! two modes with Tab: the game (`arena`) and the wave playground.

mod arena;
mod panel;
mod playground;
mod view;

use arena::ArenaView;
use macroquad::prelude::*;
use playground::PlaygroundView;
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

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = ArenaView::new();
    let mut playground = PlaygroundView::new();
    let mut in_game = true;
    loop {
        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        if is_key_pressed(KeyCode::Tab) {
            in_game = !in_game;
        }
        clear_background(BACKGROUND);
        if in_game {
            game.frame();
        } else {
            playground.frame();
        }
        next_frame().await;
    }
}
