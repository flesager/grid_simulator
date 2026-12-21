// SPDX-License-Identifier: GPL-3.0-or-later
//! The welcome menu and the settings screen. Both are lists of items: up
//! and down (or moving the mouse) pick one, Enter, Space or a click uses
//! it; on a setting, left and right change it too. Their input comes from
//! `controls` (`MenuCommands`), like the game's.

use game::colors::{self, Palette};
use game::settings::Settings;
use macroquad::miniquad;
use macroquad::prelude::*;
use sim::tuning::SHOT_LEVELS;

use crate::controls::MenuCommands;

/// What the player chose in the welcome menu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MenuChoice {
    /// Go back to the game under way.
    Continue,
    /// Start a new game.
    Play,
    /// Open the settings.
    Settings,
    /// Leave.
    Quit,
}

/// The welcome menu.
#[derive(Default)]
pub struct Menu {
    selected: usize,
}

impl Menu {
    /// Opens the menu with its first item picked: Continue when a game is
    /// under way, Play otherwise.
    pub fn open(&mut self) {
        self.selected = 0;
    }

    /// Draws the menu and reads `input`: the player's choice, if any.
    /// `can_continue`: a game is under way, not over, and can be taken up
    /// again. Esc goes back to it, or picks Quit.
    pub fn frame(&mut self, input: &MenuCommands, can_continue: bool, best_wave: u32) -> Option<MenuChoice> {
        let mut items = vec![(MenuChoice::Play, if can_continue { "New game" } else { "Play" })];
        if can_continue {
            items.insert(0, (MenuChoice::Continue, "Continue"));
        }
        items.push((MenuChoice::Settings, "Settings"));
        items.push((MenuChoice::Quit, "Quit"));
        draw_title("GRID SIMULATOR", "a ship with two cannons, waves of enemies, and the waves it fires");
        let labels: Vec<(String, bool)> = items.iter().map(|(_, l)| (l.to_string(), true)).collect();
        let picked = list(&mut self.selected, &labels, screen_height() * 0.45, input);
        let best = if best_wave > 0 { format!("best wave: {best_wave}      ") } else { String::new() };
        let both = match colors::palette() {
            Palette::Classic => "both: green",
            Palette::ColorBlind => "both: the middle color",
        };
        draw_footer(&format!(
            "{best}move ZQSD/WASD/arrows   aim mouse   fire left/right buttons ({both})   P pause   Esc menu"
        ));
        if input.back {
            if can_continue {
                return Some(MenuChoice::Continue);
            }
            self.selected = items.len() - 1;
        }
        picked.map(|k| items[k].0)
    }
}

/// The settings, in the order the screen lists them.
#[derive(Clone, Copy, Debug, PartialEq)]
enum SettingItem {
    WindowSize,
    FullScreen,
    Colors,
    Back,
}

const SETTING_ITEMS: [SettingItem; 4] =
    [SettingItem::WindowSize, SettingItem::FullScreen, SettingItem::Colors, SettingItem::Back];

/// The settings screen.
#[derive(Default)]
pub struct SettingsScreen {
    selected: usize,
}

impl SettingsScreen {
    /// Draws the settings and reads `input`, changing `settings`, applying
    /// and saving each change at once. True when the player goes back.
    pub fn frame(&mut self, input: &MenuCommands, settings: &mut Settings) -> bool {
        let (w, h) = settings.resolution;
        let labels: Vec<(String, bool)> = SETTING_ITEMS
            .iter()
            .map(|item| match item {
                SettingItem::WindowSize if settings.fullscreen => {
                    (format!("Window size: {w} x {h} (in a window)"), false)
                }
                SettingItem::WindowSize => (format!("Window size: {w} x {h}"), true),
                SettingItem::FullScreen => {
                    (format!("Full screen: {}", if settings.fullscreen { "on" } else { "off" }), true)
                }
                SettingItem::Colors => {
                    let colors = match settings.palette {
                        Palette::Classic => "classic",
                        Palette::ColorBlind => "color-blind friendly",
                    };
                    (format!("Colors: {colors}"), true)
                }
                SettingItem::Back => ("Back".to_owned(), true),
            })
            .collect();
        draw_title("SETTINGS", "saved for the next time");
        let picked = list(&mut self.selected, &labels, screen_height() * 0.4, input);
        draw_footer("up/down pick   left/right or Enter change   Esc back");
        // Enter or a click changes forward; left and right either way.
        let side = if input.left {
            Some(false)
        } else if input.right {
            Some(true)
        } else {
            None
        };
        let sided = side.map(|f| (SETTING_ITEMS[self.selected], f)).filter(|&(item, _)| item != SettingItem::Back);
        let change = picked.map(|k| (SETTING_ITEMS[k], true)).or(sided);
        let Some((item, forward)) = change else { return input.back };
        match item {
            SettingItem::WindowSize if !settings.fullscreen => {
                settings.resolution = if forward { settings.next_resolution() } else { settings.previous_resolution() };
                apply_window_size(settings);
            }
            SettingItem::WindowSize => {}
            SettingItem::FullScreen => {
                settings.fullscreen = !settings.fullscreen;
                set_fullscreen(settings.fullscreen);
                if !settings.fullscreen {
                    // Back in a window: at the size chosen, not the one the
                    // window manager remembers.
                    apply_window_size(settings);
                }
            }
            SettingItem::Colors => {
                settings.palette = match settings.palette {
                    Palette::Classic => Palette::ColorBlind,
                    Palette::ColorBlind => Palette::Classic,
                };
                colors::set_palette(settings.palette);
            }
            SettingItem::Back => return true,
        }
        if let Err(e) = settings.save() {
            eprintln!("game: settings not saved: {e}");
        }
        input.back
    }
}

/// Resizes the window to the settings' size, in pixels of the screen (as
/// the window was opened at; macroquad's own request scales by the DPI).
fn apply_window_size(settings: &Settings) {
    let (w, h) = settings.resolution;
    miniquad::window::set_window_size(w, h);
}

/// Size of the menus' text, in pixels.
const ITEM_SIZE: f32 = 34.0;
const ITEM_GAP: f32 = 52.0;

/// Draws `labels` as a list (each with whether it can be used; others are
/// dimmed), the selected one framed, starting at height `top`; reads up
/// and down, the mouse moving or clicking, and Enter or Space. The item
/// used this frame, if any.
fn list(selected: &mut usize, labels: &[(String, bool)], top: f32, input: &MenuCommands) -> Option<usize> {
    *selected = (*selected).min(labels.len() - 1);
    if input.down {
        *selected = (*selected + 1) % labels.len();
    }
    if input.up {
        *selected = (*selected + labels.len() - 1) % labels.len();
    }
    let mut clicked = None;
    for (k, (label, usable)) in labels.iter().enumerate() {
        let size = measure_text(label, None, ITEM_SIZE as u16, 1.0);
        let (x, y) = ((screen_width() - size.width) / 2.0, top + k as f32 * ITEM_GAP);
        let area = Rect::new(x - 24.0, y - ITEM_SIZE, size.width + 48.0, ITEM_SIZE * 1.4);
        if input.pointer.is_some_and(|p| area.contains(p)) {
            *selected = k;
        }
        if input.click.is_some_and(|p| area.contains(p)) {
            *selected = k;
            clicked = Some(k);
        }
        if k == *selected {
            draw_rectangle_lines(area.x, area.y, area.w, area.h, 2.0, WHITE);
        }
        let color = match (k == *selected, usable) {
            (_, false) => DARKGRAY,
            (true, true) => WHITE,
            (false, true) => GRAY,
        };
        draw_text(label, x, y, ITEM_SIZE, color);
    }
    clicked.or(input.confirm.then_some(*selected))
}

/// A big title, a line under it, and the three colors of the game.
fn draw_title(title: &str, subtitle: &str) {
    let size = 64.0;
    let width = measure_text(title, None, size as u16, 1.0).width;
    let y = screen_height() * 0.2;
    draw_text(title, (screen_width() - width) / 2.0, y, size, WHITE);
    let sub = measure_text(subtitle, None, 22, 1.0).width;
    draw_text(subtitle, (screen_width() - sub) / 2.0, y + 40.0, 22.0, GRAY);
    // The three levels' colors, as a band under the title.
    let band = 240.0;
    let left = (screen_width() - band) / 2.0;
    for (k, &w) in SHOT_LEVELS.iter().enumerate() {
        let [r, g, b, _] = colors::shot_color(w);
        let x = left + k as f32 * band / 3.0;
        draw_rectangle(x, y + 60.0, band / 3.0 - 4.0, 6.0, Color::from_rgba(r, g, b, 255));
    }
}

/// A line of help at the bottom of the screen.
fn draw_footer(text: &str) {
    let width = measure_text(text, None, 18, 1.0).width;
    draw_text(text, (screen_width() - width) / 2.0, screen_height() - 24.0, 18.0, GRAY);
}
