// SPDX-License-Identifier: GPL-3.0-or-later
//! Frontend: owns the window and the main loop; the game itself is drawn
//! and driven by `arena`.

mod arena;
mod controls;
mod menu;
mod view;

use arena::ArenaView;
use std::process::ExitCode;

use controls::Controls;
use game::MapSource;
use game::colors;
use game::settings::Settings;
use macroquad::prelude::*;
use menu::{KeysScreen, Menu, MenuChoice, SettingsExit, SettingsScreen};
use view::BACKGROUND;

/// The window, as the settings want it.
fn window_conf(settings: &Settings) -> Conf {
    let (w, h) = settings.resolution;
    Conf {
        window_title: "Grid simulator".to_owned(),
        window_width: w as i32,
        window_height: h as i32,
        fullscreen: settings.fullscreen,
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
    let settings = Settings::load();
    colors::set_palette(settings.palette);
    macroquad::Window::from_config(window_conf(&settings), play(source, settings));
    ExitCode::SUCCESS
}

/// What the window shows.
enum Screen {
    Menu,
    Settings,
    Keys,
    Game,
}

/// The welcome menu first; then games, the settings, back to the menu with
/// Esc (the game waits, paused), until the player quits.
async fn play(source: MapSource, mut settings: Settings) {
    let (mut menu, mut settings_screen, mut keys_screen) =
        (Menu::default(), SettingsScreen::default(), KeysScreen::default());
    let mut controls = Controls::default();
    let mut screen = Screen::Menu;
    let mut game: Option<ArenaView> = None;
    let mut best_wave = 0;
    loop {
        clear_background(BACKGROUND);
        match screen {
            Screen::Menu => {
                let input = controls.read_menu();
                let can_continue = game.as_ref().is_some_and(|g| !g.is_over());
                match menu.frame(&input, can_continue, best_wave, &settings.keys) {
                    Some(MenuChoice::Play) => {
                        // A new map each time, after the last game's.
                        let source = game.as_ref().map_or_else(|| source.clone(), ArenaView::next_source);
                        game = Some(ArenaView::new(source, best_wave, &settings.keys));
                        screen = Screen::Game;
                    }
                    Some(MenuChoice::Continue) => {
                        if let Some(g) = game.as_mut() {
                            g.resume_from_menu(&settings.keys);
                        }
                        screen = Screen::Game;
                    }
                    Some(MenuChoice::Settings) => screen = Screen::Settings,
                    Some(MenuChoice::Quit) => break,
                    None => {}
                }
            }
            Screen::Settings => {
                let input = controls.read_menu();
                match settings_screen.frame(&input, &mut settings) {
                    Some(SettingsExit::Back) => {
                        menu.open();
                        controls.open_menu();
                        screen = Screen::Menu;
                    }
                    Some(SettingsExit::Keys) => {
                        controls.open_menu();
                        screen = Screen::Keys;
                    }
                    None => {}
                }
            }
            Screen::Keys => {
                let input = controls.read_menu();
                if keys_screen.frame(&input, &mut settings) {
                    controls.open_menu();
                    screen = Screen::Settings;
                }
            }
            Screen::Game => {
                let g = game.as_mut().expect("a game under way");
                if !g.frame() {
                    g.pause_for_menu();
                    best_wave = best_wave.max(g.best_wave());
                    menu.open();
                    controls.open_menu();
                    screen = Screen::Menu;
                }
            }
        }
        next_frame().await;
    }
}
