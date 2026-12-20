// SPDX-License-Identifier: GPL-3.0-or-later
//! Frontend: owns the window and the main loop; the game itself is drawn
//! and driven by `arena`.

mod arena;
mod view;

use arena::ArenaView;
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

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = ArenaView::new();
    while !is_key_pressed(KeyCode::Escape) {
        clear_background(BACKGROUND);
        game.frame();
        next_frame().await;
    }
}
