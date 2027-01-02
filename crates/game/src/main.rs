// SPDX-License-Identifier: GPL-3.0-or-later
//! Frontend: owns the window and the main loop; the game itself is drawn
//! and driven by `arena`.

mod arena;
mod backdrop;
mod bestiary;
mod controls;
mod intro;
mod lands;
mod menu;
mod pads;
mod page;
mod view;

use arena::ArenaView;
use std::process::ExitCode;

use bestiary::Bestiary;
use controls::{Controls, MenuCommands};
use game::MapSource;
use game::audio::Audio;
use game::colors;
use game::crash;
use game::frame_rate::{FrameRate, Limiter};
use game::lang;
use game::night;
use game::settings::Settings;
use game::waves;
use intro::{Intro, IntroExit};
use lands::{Lands, LandsExit};
use macroquad::prelude::*;
use menu::{Device, KeysScreen, Menu, MenuChoice, SettingsExit, SettingsScreen, WarningChoice, WarningScreen};
use music::{Accent, Scene};
use pads::Pads;
use sim::adventure::{self, LEVELS};
use sim::survival;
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

const USAGE: &str = "usage: game [MAP_FILE | --level LEVEL | --boss LEVEL | --land LAND]
    MAP_FILE      a map drawn as text, that Survival in the menu then plays in plain
                  waves, see maps/first.map
    --level LEVEL straight to this level of the adventure
    --boss LEVEL  straight to its boss
    --land LAND   straight to the survival mode on the field of this land, all of its
                  bosses beaten";

/// Reads the map before opening the window, so that a bad file is
/// reported in the terminal, not by a flashing window.
fn main() -> ExitCode {
    crash::keep();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut tried = None;
    let path = match &args[..] {
        [] => None,
        [flag, level] if flag == "--boss" || flag == "--level" => {
            let level = level.parse().ok().filter(|&l| adventure::boss_of(l).is_some());
            let Some(level) = level else {
                eprintln!("game: no such level\n{USAGE}");
                return ExitCode::FAILURE;
            };
            tried = Some(if flag == "--boss" { Tried::Boss(level) } else { Tried::Level(level) });
            None
        }
        [flag, land] if flag == "--land" => {
            let Some(land) = land.parse().ok().filter(|land| (1..=survival::LANDS).contains(land)) else {
                eprintln!("game: no such land\n{USAGE}");
                return ExitCode::FAILURE;
            };
            tried = Some(Tried::Land(land));
            None
        }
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
        None => None,
        Some(path) => match game::load_map(Some(path)) {
            Ok(map) => Some(MapSource::fixed(map)),
            Err(e) => {
                eprintln!("game: {e}");
                return ExitCode::FAILURE;
            }
        },
    };
    let settings = Settings::load();
    colors::set_palette(settings.palette);
    night::set_outlines(settings.outlines);
    waves::set_effects(settings.wave_effects);
    lang::speak(settings.speaks());
    macroquad::Window::from_config(window_conf(&settings), play(source, settings, tried));
    ExitCode::SUCCESS
}

/// What is tried on its own: a level, from its start or right in front of its boss, or the field of
/// a land.
#[derive(Clone, Copy)]
enum Tried {
    Level(u32),
    Boss(u32),
    Land(u32),
}

/// What the window shows.
enum Screen {
    /// About seizures, first of all.
    Warning,
    Menu,
    /// Before the first level of a new adventure.
    Intro,
    /// After the last level of all.
    Ending,
    Bestiary,
    /// Where to play in the survival mode.
    Lands,
    Settings,
    /// The keys, or the buttons of a pad.
    Keys(Device),
    Game,
}

/// The warning and the welcome menu first; then games (a new adventure after its
/// introduction), the settings, back to the menu with Esc (the game waits, paused),
/// until the player quits. With `tried`, straight to that level once the warning is
/// read.
async fn play(mut source: Option<MapSource>, mut settings: Settings, tried: Option<Tried>) {
    let (mut warning, mut menu, mut settings_screen, mut keys_screen) =
        (WarningScreen::default(), Menu::default(), SettingsScreen::default(), KeysScreen::default());
    let (mut intro, mut bestiary, mut lands) = (Intro::default(), Bestiary::default(), Lands::default());
    let (mut controls, mut pads) = (Controls::default(), Pads::default());
    let mut audio = Audio::default();
    let (mut frame_rate, mut limiter) = (FrameRate::default(), Limiter::default());
    let mut screen = Screen::Warning;
    let mut game: Option<ArenaView> = None;
    // A level tried on its own opens no other.
    let mut counts = tried.is_none();
    loop {
        clear_background(BACKGROUND);
        let pad = pads.frame();
        // What leads into a game is still for the menu.
        let in_a_game = matches!(screen, Screen::Game);
        let (before, mut asked) = (std::mem::discriminant(&screen), None);
        match screen {
            Screen::Warning => match warning.frame(&controls.read_warning(&pad), &mut settings) {
                Some(WarningChoice::Play) => {
                    controls.open_menu();
                    screen = Screen::Menu;
                    if let Some(tried) = tried {
                        let mut g = match tried {
                            Tried::Level(level) | Tried::Boss(level) => {
                                ArenaView::new(MapSource::adventure(level), &settings)
                            }
                            Tried::Land(land) => ArenaView::new(MapSource::survival(land, LEVELS + 1), &settings),
                        };
                        if matches!(tried, Tried::Boss(_)) {
                            g.go_to_boss();
                        }
                        game = Some(g);
                        screen = Screen::Game;
                    }
                }
                Some(WarningChoice::Quit) => break,
                None => {}
            },
            Screen::Menu => {
                let input = controls.read_menu(&pad);
                asked = Some(input);
                let can_continue = game.as_ref().is_some_and(|g| !g.is_over());
                // The saved one, not any: a new one, by mistake, hides nothing.
                let saved = (settings.reached_level, settings.adventure_bombs);
                let plays_it = counts && can_continue && game.as_ref().is_some_and(|g| g.adventure_at() == Some(saved));
                let can_resume = settings.reached_level > 1 && !plays_it;
                match menu.frame(&input, can_continue, can_resume, &settings) {
                    Some(MenuChoice::Adventure) => {
                        intro.open();
                        screen = Screen::Intro;
                    }
                    Some(MenuChoice::Resume) => {
                        counts = true;
                        let level = settings.resumes_at();
                        let mut g = ArenaView::new(MapSource::adventure(level), &settings);
                        g.set_bombs(settings.adventure_bombs);
                        game = Some(g);
                        screen = Screen::Game;
                    }
                    // On the map given, if there is one.
                    Some(MenuChoice::Survival) if source.is_some() => {
                        // Other waves each time.
                        source = source.map(|source| source.next());
                        game = source.clone().map(|source| ArenaView::new(source, &settings));
                        screen = Screen::Game;
                    }
                    Some(MenuChoice::Survival) => {
                        controls.open_menu();
                        screen = Screen::Lands;
                    }
                    Some(MenuChoice::Continue) => {
                        if let Some(g) = game.as_mut() {
                            g.resume_from_menu(&settings);
                        }
                        screen = Screen::Game;
                    }
                    Some(MenuChoice::Bestiary) => {
                        bestiary.open(|level| settings.has_met(level));
                        controls.open_menu();
                        screen = Screen::Bestiary;
                    }
                    Some(MenuChoice::Settings) => screen = Screen::Settings,
                    Some(MenuChoice::Quit) => {
                        eprintln!("game: left from the menu");
                        break;
                    }
                    None => {}
                }
            }
            Screen::Intro => {
                let was = intro.page();
                let exit = intro.frame(&controls.read_pages(&pad));
                asked = Some(turned(was, intro.page()));
                match exit {
                    Some(IntroExit::Told) => {
                        // It saves over the last one once past its first level.
                        counts = true;
                        game = Some(ArenaView::new(MapSource::adventure(1), &settings));
                        screen = Screen::Game;
                    }
                    Some(IntroExit::Back) => {
                        controls.open_menu();
                        screen = Screen::Menu;
                    }
                    None => {}
                }
            }
            Screen::Ending => {
                let was = intro.page();
                let exit = intro.frame(&controls.read_pages(&pad));
                asked = Some(turned(was, intro.page()));
                if exit.is_some() {
                    controls.open_menu();
                    screen = Screen::Menu;
                }
            }
            Screen::Bestiary => {
                let was = bestiary.page();
                let leaves = bestiary.frame(&controls.read_menu(&pad), |level| settings.has_met(level));
                asked = Some(turned(was, bestiary.page()));
                if leaves {
                    controls.open_menu();
                    screen = Screen::Menu;
                }
            }
            Screen::Lands => {
                let input = controls.read_menu(&pad);
                asked = Some(input);
                match lands.frame(&input, &settings) {
                    Some(LandsExit::Play(land)) => {
                        counts = true;
                        let source = MapSource::survival(land, settings.reached_level);
                        game = Some(ArenaView::new(source, &settings));
                        screen = Screen::Game;
                    }
                    Some(LandsExit::Back) => {
                        controls.open_menu();
                        screen = Screen::Menu;
                    }
                    None => {}
                }
            }
            Screen::Settings => {
                let input = controls.read_menu(&pad);
                asked = Some(input);
                match settings_screen.frame(&input, &mut settings) {
                    Some(SettingsExit::Back) => {
                        menu.open();
                        controls.open_menu();
                        screen = Screen::Menu;
                    }
                    Some(SettingsExit::Keys(of)) => {
                        keys_screen.open();
                        controls.open_menu();
                        screen = Screen::Keys(of);
                    }
                    None => {}
                }
            }
            Screen::Keys(of) => {
                let input = controls.read_menu(&pad);
                asked = Some(input);
                if keys_screen.frame(of, &input, &mut settings) {
                    controls.open_menu();
                    screen = Screen::Settings;
                }
            }
            Screen::Game => {
                let g = game.as_mut().expect("a game under way");
                let go_on = g.frame(&settings, &pad);
                if let Some(level) = g.boss_met().filter(|&level| counts && !settings.has_met(level)) {
                    settings.meet(level);
                    menu::save(&settings);
                }
                let saved = (settings.reached_level, settings.adventure_bombs);
                if let Some(at) = g.adventure_at().filter(|&at| counts && at.0 > 1 && at != saved) {
                    (settings.reached_level, settings.adventure_bombs) = at;
                    menu::save(&settings);
                }
                if let Some((land, made)) = g.record(!go_on)
                    && counts
                    && settings.beats_the_record(land, made)
                {
                    menu::save(&settings);
                }
                if !go_on {
                    g.pause_for_menu();
                    menu.open();
                    controls.open_menu();
                    screen = Screen::Menu;
                    if g.is_finished() {
                        intro.open_the_ending();
                        screen = Screen::Ending;
                    } else if let Some(land) = g.lost_on() {
                        lands.pick(land);
                        screen = Screen::Lands;
                    }
                }
            }
        }
        // Not while a key is being chosen: any key is then for that.
        if !matches!(screen, Screen::Keys(_)) && Controls::read_mute(&settings, &pad, in_a_game) {
            settings.music_muted = !settings.music_muted;
            menu::save(&settings);
        }
        let scene = match (&screen, &game) {
            (Screen::Game, Some(g)) if g.is_paused() => Scene::Paused,
            (Screen::Game, _) => Scene::Play,
            _ => Scene::Menu,
        };
        let changed = std::mem::discriminant(&screen) != before;
        if let Some(accent) = asked.and_then(|input| heard_in_a_menu(&input, changed)) {
            audio.accent(accent);
        }
        audio.frame(game.as_mut().map(ArenaView::soundtrack), scene, settings.music_level());
        if Controls::read_frame_rate() {
            settings.show_fps = !settings.show_fps;
            menu::save(&settings);
        }
        frame_rate.count(get_frame_time());
        if let Some(shown) = frame_rate.shown().filter(|_| settings.show_fps) {
            arena::draw_frame_rate(shown, scene == Scene::Menu);
        }
        limiter.wait(settings.frame_limit);
        next_frame().await;
    }
}

/// What turning a page asks for, whatever it was turned with: as an arrow.
fn turned(was: usize, now: usize) -> MenuCommands {
    MenuCommands { right: now > was, left: now < was, ..MenuCommands::default() }
}

/// What the music makes of what was asked in a menu, that led to another screen
/// or not.
fn heard_in_a_menu(input: &MenuCommands, changed: bool) -> Option<Accent> {
    match (changed, input.up || input.right, input.down || input.left) {
        (true, ..) => Some(Accent::Chosen),
        (false, true, _) => Some(Accent::Moved { up: true }),
        (false, _, true) => Some(Accent::Moved { up: false }),
        (false, false, false) => None,
    }
}
