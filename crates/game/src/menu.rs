// SPDX-License-Identifier: GPL-3.0-or-later
//! The welcome menu, the settings screen and the keys screen. All three are
//! lists of items: up and down (or moving the mouse) pick one, Enter, Space
//! or a click uses it; on a setting, left and right change it too. Their
//! input comes from `controls` (`MenuCommands`), like the game's.

use game::colors::{self, Palette};
use game::keys::{ALL_KEYS, Action, Keys, key_name};
use game::picture::Picture;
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
    /// Take the last adventure up again, at the level it is at.
    Resume,
    /// Start a new adventure, from its first level.
    Adventure,
    /// Start a new game in waves of enemies.
    Survival,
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
    /// under way, the adventure otherwise.
    pub fn open(&mut self) {
        self.selected = 0;
    }

    /// Draws the menu and reads `input`: the player's choice, if any.
    /// `can_continue`: a game is under way, not over, and can be taken up
    /// again. Esc goes back to it, or picks Quit. `can_resume`: the last
    /// adventure got past its first level, and is not that game.
    pub fn frame(
        &mut self,
        input: &MenuCommands,
        can_continue: bool,
        can_resume: bool,
        best_wave: u32,
        settings: &Settings,
    ) -> Option<MenuChoice> {
        let keys = &settings.keys;
        let mut items = vec![
            (MenuChoice::Adventure, "New adventure".to_owned()),
            (MenuChoice::Survival, "New survival game".to_owned()),
        ];
        if can_resume {
            items.insert(0, (MenuChoice::Resume, format!("Resume adventure: level {}", settings.reached_level)));
        }
        if can_continue {
            items.insert(0, (MenuChoice::Continue, "Continue".to_owned()));
        }
        items.push((MenuChoice::Settings, "Settings".to_owned()));
        items.push((MenuChoice::Quit, "Quit".to_owned()));
        draw_title("GRID SIMULATOR", "Echo: two heads, two voices, and the waves they sing");
        let labels: Vec<(String, bool)> = items.iter().map(|(_, l)| (l.clone(), true)).collect();
        let picked = list(&mut self.selected, &labels, screen_height() * 0.45, input);
        let best = if best_wave > 0 { format!("best wave: {best_wave}      ") } else { String::new() };
        let both = match colors::palette() {
            Palette::Classic => "both: green",
            Palette::ColorBlind => "both: the middle color",
        };
        draw_footer(&format!(
            "{best}{} move   aim mouse   fire left/right buttons ({both})   {} bomb   {} pause   Esc menu",
            keys.moves_text(),
            keys.text(Action::Bomb),
            keys.text(Action::Pause)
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

/// What the warning screen says, line by line, and in what size and color.
const WARNING_LINES: [(&str, f32, Color); 7] = [
    ("This game is full of fast flashes, flickering waves and bright patterns.", 26.0, WHITE),
    ("It can trigger VERY VIOLENT SEIZURES, with a HIGH RISK OF DEATH.", 30.0, WARNING_COLOR),
    ("Do not play if you, or anyone in your family, ever had epilepsy or a seizure.", 26.0, WHITE),
    ("Anyone can be affected, even without having had one before.", 26.0, WHITE),
    ("Dizziness, troubled sight, twitches, confusion: stop at once and see a doctor.", 26.0, WHITE),
    ("Do not let someone at risk watch the screen either.", 26.0, WHITE),
    ("In doubt, do not play.", 30.0, WARNING_COLOR),
];
const WARNING_COLOR: Color = Color::new(1.0, 0.78, 0.25, 1.0);

/// How long the warning shows before it can be answered, in seconds.
const READING: f64 = 2.5;

/// How long each image of its picture shows, in seconds.
const PICTURE_SECONDS: f64 = 0.45;

/// What the player answered to the warning.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WarningChoice {
    /// They read it, and play.
    Play,
    Quit,
}

/// The warning about seizures, before anything else each time the game
/// starts: it stays until answered. Its picture moves slowly, and never
/// flashes: those it warns are looking at it.
pub struct WarningScreen {
    selected: usize,
    picture: Vec<Texture2D>,
}

impl Default for WarningScreen {
    fn default() -> Self {
        let p = Picture::warning();
        let texture = |pixels: &Vec<u8>| {
            let texture = Texture2D::from_rgba8(p.width as u16, p.height as u16, pixels);
            texture.set_filter(FilterMode::Nearest);
            texture
        };
        Self { selected: 0, picture: p.frames.iter().map(texture).collect() }
    }
}

impl WarningScreen {
    /// Draws the warning and reads `input`: the answer, if any.
    pub fn frame(&mut self, input: &MenuCommands) -> Option<WarningChoice> {
        let (w, h) = (screen_width(), screen_height());
        // All of it in proportion to the window.
        let k = (h / 800.0).min(w / 1280.0);
        let centered = |text: &str, y: f32, size: f32, color: Color| {
            let size = size * k;
            // Smaller in a narrow window: the whole line must be read.
            let width = measure_text(text, None, size as u16, 1.0).width;
            let size = size * (0.94 * w / width).min(1.0);
            let width = measure_text(text, None, size as u16, 1.0).width;
            draw_text(text, (w - width) / 2.0, y, size, color);
        };
        // The picture: whole pixels, as large as a third of the screen.
        let image = &self.picture[(get_time() / PICTURE_SECONDS) as usize % self.picture.len()];
        let scale = (0.36 * h / image.height()).min(0.9 * w / image.width()).floor().max(1.0);
        let size = vec2(image.width() * scale, image.height() * scale);
        let top = 0.03 * h;
        let params = DrawTextureParams { dest_size: Some(size), ..Default::default() };
        draw_texture_ex(image, ((w - size.x) / 2.0).round(), top.round(), WHITE, params);
        let title = top + size.y + 50.0 * k;
        centered("SEIZURE WARNING", title, 54.0, WARNING_COLOR);
        for (n, &(text, size, color)) in WARNING_LINES.iter().enumerate() {
            centered(text, title + (40.0 + 33.0 * n as f32) * k, size, color);
        }
        // Not to be passed by the keys that launched the game, nor unread.
        let read = get_time() > READING;
        let input = if read { *input } else { MenuCommands::default() };
        let labels = [("I understand the risk: play".to_owned(), read), ("Quit".to_owned(), read)];
        let picked = list_at(&mut self.selected, &labels, h - 78.0 * k, &input, ITEM_SIZE * k);
        match picked {
            Some(0) => Some(WarningChoice::Play),
            Some(_) => Some(WarningChoice::Quit),
            None => input.back.then_some(WarningChoice::Quit),
        }
    }
}

/// The settings, in the order the screen lists them.
#[derive(Clone, Copy, Debug, PartialEq)]
enum SettingItem {
    WindowSize,
    FullScreen,
    Colors,
    Music,
    Keys,
    Back,
}

const SETTING_ITEMS: [SettingItem; 6] = [
    SettingItem::WindowSize,
    SettingItem::FullScreen,
    SettingItem::Colors,
    SettingItem::Music,
    SettingItem::Keys,
    SettingItem::Back,
];

/// How much the music's volume changes at once, in percent.
const VOLUME_STEP: u32 = 10;

/// Where the settings screen leads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SettingsExit {
    /// Back to the menu.
    Back,
    /// On to the keys.
    Keys,
}

/// The settings screen.
#[derive(Default)]
pub struct SettingsScreen {
    selected: usize,
}

impl SettingsScreen {
    /// Draws the settings and reads `input`, changing `settings`, applying
    /// and saving each change at once. Where the player goes, if they
    /// leave.
    pub fn frame(&mut self, input: &MenuCommands, settings: &mut Settings) -> Option<SettingsExit> {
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
                SettingItem::Music => {
                    let volume = match (settings.music_volume, settings.music_muted) {
                        (0, _) => "off".to_owned(),
                        (v, false) => format!("{v}%"),
                        (v, true) => format!("{v}% (muted)"),
                    };
                    (format!("Music: {volume}"), true)
                }
                SettingItem::Keys => ("Keys...".to_owned(), true),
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
        let sided = side
            .map(|f| (SETTING_ITEMS[self.selected], f))
            .filter(|&(item, _)| !matches!(item, SettingItem::Back | SettingItem::Keys));
        let change = picked.map(|k| (SETTING_ITEMS[k], true)).or(sided);
        let back = input.back.then_some(SettingsExit::Back);
        let Some((item, forward)) = change else { return back };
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
            SettingItem::Music => {
                let (volume, step) = (settings.music_volume, VOLUME_STEP);
                settings.music_volume = match forward {
                    // Enter and clicks go round; the right key stops at the top.
                    true if picked.is_some() && volume >= 100 => 0,
                    true => (volume + step).min(100),
                    false => volume.saturating_sub(step),
                };
                settings.music_muted = false;
            }
            SettingItem::Keys => return Some(SettingsExit::Keys),
            SettingItem::Back => return Some(SettingsExit::Back),
        }
        save(settings);
        back
    }
}

/// Saves the settings, saying so in the terminal if it fails.
pub fn save(settings: &Settings) {
    if let Err(e) = settings.save() {
        eprintln!("game: settings not saved: {e}");
    }
}

/// The keys screen: each action and its keys; Enter or a click on one
/// waits for a key, which then does it alone (Esc cancels).
#[derive(Default)]
pub struct KeysScreen {
    selected: usize,
    /// The action waiting for its key.
    waiting: Option<Action>,
}

impl KeysScreen {
    /// Draws the keys and reads `input`, changing and saving `settings`.
    /// True when the player goes back.
    pub fn frame(&mut self, input: &MenuCommands, settings: &mut Settings) -> bool {
        if let Some(action) = self.waiting {
            draw_title("KEYS", "");
            let text = format!("Press a key for: {}   (Esc: cancel)", action.label());
            let width = measure_text(&text, None, ITEM_SIZE as u16, 1.0).width;
            draw_text(&text, (screen_width() - width) / 2.0, screen_height() * 0.5, ITEM_SIZE, WHITE);
            if input.back {
                self.waiting = None;
            } else if let Some(key) = input.key.filter(|k| ALL_KEYS.contains(k)) {
                settings.keys.bind(action, key);
                save(settings);
                self.waiting = None;
            }
            return false;
        }
        let mut labels: Vec<(String, bool)> = Action::ALL
            .iter()
            .map(|&a| {
                let keys: Vec<String> = settings.keys.of(a).iter().map(|&k| key_name(k)).collect();
                let keys = if keys.is_empty() { "(none)".to_owned() } else { keys.join(", ") };
                let color = match (a, colors::palette()) {
                    (Action::FireLeft, _) => " (blue)",
                    (Action::FireBoth, Palette::Classic) => " (green)",
                    (Action::FireBoth, Palette::ColorBlind) => " (gray)",
                    (Action::FireRight, Palette::Classic) => " (red)",
                    (Action::FireRight, Palette::ColorBlind) => " (orange)",
                    _ => "",
                };
                (format!("{}{color}: {keys}", a.label()), true)
            })
            .collect();
        labels.push(("Default keys".to_owned(), true));
        labels.push(("Back".to_owned(), true));
        draw_title("KEYS", "Esc stays the menu's, the mouse buttons fire");
        let picked = list_at(&mut self.selected, &labels, screen_height() * 0.36, input, KEY_ITEM_SIZE);
        draw_footer("up/down pick   Enter or click: choose its key   Esc back");
        match picked {
            Some(k) if k < Action::ALL.len() => self.waiting = Some(Action::ALL[k]),
            Some(k) if k == Action::ALL.len() => {
                settings.keys = Keys::default();
                save(settings);
            }
            Some(_) => return true,
            None => {}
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

/// Size of the menus' text, in pixels; the keys screen's, smaller (it has
/// more items).
const ITEM_SIZE: f32 = 34.0;
const KEY_ITEM_SIZE: f32 = 24.0;

/// Draws `labels` as a list (each with whether it can be used; others are
/// dimmed), the selected one framed, starting at height `top`; reads up
/// and down, the mouse moving or clicking, and Enter or Space. The item
/// used this frame, if any.
fn list(selected: &mut usize, labels: &[(String, bool)], top: f32, input: &MenuCommands) -> Option<usize> {
    list_at(selected, labels, top, input, ITEM_SIZE)
}

/// `list`, its text `size` pixels high.
fn list_at(
    selected: &mut usize,
    labels: &[(String, bool)],
    top: f32,
    input: &MenuCommands,
    size: f32,
) -> Option<usize> {
    let gap = size * 1.53;
    *selected = (*selected).min(labels.len() - 1);
    if input.down {
        *selected = (*selected + 1) % labels.len();
    }
    if input.up {
        *selected = (*selected + labels.len() - 1) % labels.len();
    }
    let mut clicked = None;
    for (k, (label, usable)) in labels.iter().enumerate() {
        let width = measure_text(label, None, size as u16, 1.0).width;
        let (x, y) = ((screen_width() - width) / 2.0, top + k as f32 * gap);
        let area = Rect::new(x - 24.0, y - size, width + 48.0, size * 1.4);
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
        draw_text(label, x, y, size, color);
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
