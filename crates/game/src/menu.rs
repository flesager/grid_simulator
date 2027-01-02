// SPDX-License-Identifier: GPL-3.0-or-later
//! The welcome menu, the settings screen and the keys screen. All three are
//! lists of items: up and down (or moving the mouse) pick one, Enter, Space
//! or a click uses it; on a setting, left and right change it too. On a pad, the cross or the
//! left stick, and two of its buttons. Their
//! input comes from `controls` (`MenuCommands`), like the game's.

use std::sync::atomic::{AtomicBool, Ordering};

use game::colors::{self, Palette};
use game::keys::{ALL_KEYS, Action, Bindings, Keys, Pressed};
use game::lang::{self, Language, text, text_with};
use game::night;
use game::pad::{Buttons, PadButton, menu_button, menu_line};
use game::picture::Picture;
use game::settings::Settings;
use game::waves;
use macroquad::miniquad;
use macroquad::prelude::*;
use sim::tuning::SHOT_LEVELS;

use crate::controls::MenuCommands;
use crate::page::proportion;
use crate::view::fitting;

/// What the player chose in the welcome menu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MenuChoice {
    /// Go back to the game under way.
    Continue,
    /// Take the last adventure up again, at the level it is at.
    Resume,
    /// Start a new adventure, from its first level.
    Adventure,
    /// Choose a land for a new game in waves of enemies.
    Survival,
    /// Open the bestiary.
    Bestiary,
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
        settings: &Settings,
    ) -> Option<MenuChoice> {
        let mut items = vec![
            (MenuChoice::Adventure, text("menu.adventure").to_owned()),
            (MenuChoice::Survival, text("menu.survival").to_owned()),
        ];
        if can_resume {
            items.insert(0, (MenuChoice::Resume, text_with("menu.resume", &[("level", &settings.resumes_at())])));
        }
        if can_continue {
            items.insert(0, (MenuChoice::Continue, text("menu.continue").to_owned()));
        }
        items.push((MenuChoice::Bestiary, text("menu.bestiary").to_owned()));
        items.push((MenuChoice::Settings, text("menu.settings").to_owned()));
        items.push((MenuChoice::Quit, text("menu.quit").to_owned()));
        draw_title("GRID SIMULATOR", text("menu.subtitle"));
        if !SAVED.load(Ordering::Relaxed) {
            draw_centered(text("menu.not_saved"), screen_height() * 0.2 + 92.0, 22.0, WARNING_COLOR);
        }
        let labels: Vec<(String, bool)> = items.iter().map(|(_, l)| (l.clone(), true)).collect();
        let top = screen_height() * 0.45;
        let picked = list(&mut self.selected, &labels, top, input, over_the_footer(ITEM_SIZE, top, labels.len()));
        draw_footer(&how_to_play(settings, input.with_pad));
        if input.back {
            if can_continue {
                return Some(MenuChoice::Continue);
            }
            self.selected = items.len() - 1;
        }
        picked.map(|k| items[k].0)
    }
}

/// In a line, with what the player holds.
fn how_to_play(settings: &Settings, with_pad: bool) -> String {
    let ([_, both, _], Settings { keys, buttons, .. }) = (colors::level_names(), settings);
    if with_pad {
        let help = [
            ("left", &buttons.text(Action::FireLeft) as &dyn std::fmt::Display),
            ("right", &buttons.text(Action::FireRight)),
            ("both", &both),
            ("bomb", &buttons.text(Action::Bomb)),
            ("pause", &buttons.text(Action::Pause)),
            ("menu", &menu_button()),
        ];
        return text_with("pad.menu_footer", &help);
    }
    let help = [
        ("moves", &keys.moves_text() as &dyn std::fmt::Display),
        ("both", &both),
        ("bomb", &keys.text(Action::Bomb)),
        ("pause", &keys.text(Action::Pause)),
    ];
    text_with("menu.footer", &help)
}

/// What the warning screen says, line by line, and in what size and color.
const WARNING_LINES: [(&str, f32, Color); 7] = [
    ("warning.1", 26.0, WHITE),
    ("warning.2", 30.0, WARNING_COLOR),
    ("warning.3", 26.0, WHITE),
    ("warning.4", 26.0, WHITE),
    ("warning.5", 26.0, WHITE),
    ("warning.6", 26.0, WHITE),
    ("warning.7", 30.0, WARNING_COLOR),
];
const WARNING_COLOR: Color = Color::new(1.0, 0.78, 0.25, 1.0);

/// How long the warning shows before it can be answered, in seconds.
const READING: f64 = 2.5;
/// How long the keys that launched the game are left out, in seconds.
const LAUNCHING: f64 = 0.7;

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
    /// When it began to show in this language: each asks for the time to read it.
    since: f64,
}

impl Default for WarningScreen {
    fn default() -> Self {
        let p = Picture::warning();
        let texture = |pixels: &Vec<u8>| {
            let texture = Texture2D::from_rgba8(p.width as u16, p.height as u16, pixels);
            texture.set_filter(FilterMode::Nearest);
            texture
        };
        Self { selected: 0, picture: p.frames.iter().map(texture).collect(), since: 0.0 }
    }
}

impl WarningScreen {
    /// Draws the warning and reads `input`: the answer, if any.
    pub fn frame(&mut self, input: &MenuCommands, settings: &mut Settings) -> Option<WarningChoice> {
        let (w, h) = (screen_width(), screen_height());
        // All of it in proportion to the window.
        let k = proportion();
        // The picture: whole pixels, as large as a third of the screen.
        let image = &self.picture[(get_time() / PICTURE_SECONDS) as usize % self.picture.len()];
        let scale = (0.36 * h / image.height()).min(0.9 * w / image.width()).floor().max(1.0);
        let size = vec2(image.width() * scale, image.height() * scale);
        let top = 0.03 * h;
        let params = DrawTextureParams { dest_size: Some(size), ..Default::default() };
        draw_texture_ex(image, ((w - size.x) / 2.0).round(), top.round(), WHITE, params);
        let title = top + size.y + 50.0 * k;
        draw_centered(text("warning.title"), title, 54.0 * k, WARNING_COLOR);
        for (n, &(line, size, color)) in WARNING_LINES.iter().enumerate() {
            draw_centered(text(line), title + (40.0 + 33.0 * n as f32) * k, size * k, color);
        }
        // Not to be passed by the keys that launched the game, nor unread: until then, only
        // the language can be changed.
        let read = get_time() > self.since + READING;
        let input = if get_time() > LAUNCHING { *input } else { MenuCommands::default() };
        // All of them, each in itself: who does not read this one finds their own.
        let spoken = settings.speaks();
        let name = |l: Language| if l == spoken { format!("[ {} ]", l.name()) } else { l.name().to_owned() };
        let languages = Language::ALL.map(name);
        let accept = text("warning.accept");
        // Before any help told them which button it is.
        let accept =
            if input.with_pad { format!("{accept}  ({})", PadButton::South.name()) } else { accept.to_owned() };
        let labels = [(accept, read), (languages.join("   "), true), (text("menu.quit").to_owned(), true)];
        let picked = list(&mut self.selected, &labels, h - 112.0 * k, &input, 28.0 * k);
        // It must be read: in one's own language, before anything else.
        let turned = if input.left || input.right { Some(1) } else { picked };
        match turned {
            Some(0) => read.then_some(WarningChoice::Play),
            Some(1) => {
                speak(settings, !input.left);
                self.since = get_time();
                None
            }
            Some(_) => Some(WarningChoice::Quit),
            None => input.back.then_some(WarningChoice::Quit),
        }
    }
}

/// The settings, in the order the screen lists them.
#[derive(Clone, Copy, Debug, PartialEq)]
enum SettingItem {
    Language,
    WindowSize,
    FullScreen,
    Colors,
    Outlines,
    WaveEffects,
    FrameLimit,
    FrameRate,
    Music,
    Keys,
    Buttons,
    Back,
}

const SETTING_ITEMS: [SettingItem; 12] = [
    SettingItem::Language,
    SettingItem::WindowSize,
    SettingItem::FullScreen,
    SettingItem::Colors,
    SettingItem::Outlines,
    SettingItem::WaveEffects,
    SettingItem::FrameLimit,
    SettingItem::FrameRate,
    SettingItem::Music,
    SettingItem::Keys,
    SettingItem::Buttons,
    SettingItem::Back,
];

/// How much the music's volume changes at once, in percent.
const VOLUME_STEP: u32 = 10;

/// Where the settings screen leads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SettingsExit {
    /// Back to the menu.
    Back,
    /// On to the keys, or to the buttons of the pad.
    Keys(Device),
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
                SettingItem::Language => {
                    (text_with("settings.language", &[("language", &settings.speaks().name())]), true)
                }
                SettingItem::WindowSize if settings.fullscreen => {
                    (text_with("settings.windowed", &[("w", &w), ("h", &h)]), false)
                }
                SettingItem::WindowSize => (text_with("settings.window", &[("w", &w), ("h", &h)]), true),
                SettingItem::FullScreen => {
                    let state = text(if settings.fullscreen { "settings.on" } else { "settings.off" });
                    (text_with("settings.fullscreen", &[("state", &state)]), true)
                }
                SettingItem::Colors => {
                    let colors = match settings.palette {
                        Palette::Classic => text("settings.classic"),
                        Palette::ColorBlind => text("settings.color_blind"),
                    };
                    (text_with("settings.colors", &[("colors", &colors)]), true)
                }
                SettingItem::Outlines => {
                    let state = text(if settings.outlines { "settings.on" } else { "settings.off" });
                    (text_with("settings.outlines", &[("state", &state)]), true)
                }
                SettingItem::WaveEffects => {
                    let state = text(if settings.wave_effects { "settings.on" } else { "settings.off" });
                    (text_with("settings.wave_effects", &[("state", &state)]), true)
                }
                SettingItem::FrameLimit => {
                    let limit = settings.frame_limit.map_or(text("settings.no_limit").to_owned(), |n| n.to_string());
                    (text_with("settings.frame_limit", &[("limit", &limit)]), true)
                }
                SettingItem::FrameRate => {
                    let state = text(if settings.show_fps { "settings.on" } else { "settings.off" });
                    (text_with("settings.show_fps", &[("state", &state)]), true)
                }
                SettingItem::Music => {
                    let volume = match (settings.music_volume, settings.music_muted) {
                        (0, _) => text("settings.silent").to_owned(),
                        (v, false) => format!("{v}%"),
                        (v, true) => text_with("settings.muted", &[("volume", &v)]),
                    };
                    (text_with("settings.music", &[("volume", &volume)]), true)
                }
                SettingItem::Keys => (text("settings.keys").to_owned(), true),
                SettingItem::Buttons if input.has_pad => (text("pad.settings").to_owned(), true),
                SettingItem::Buttons => (text("pad.unplugged").to_owned(), false),
                SettingItem::Back => (text("settings.back").to_owned(), true),
            })
            .collect();
        draw_title(text("settings.title"), text("settings.subtitle"));
        let top = screen_height() * 0.4;
        let picked = list(&mut self.selected, &labels, top, input, over_the_footer(ITEM_SIZE, top, labels.len()));
        draw_help(input, "settings.footer", "pad.settings_footer");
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
            .filter(|&(item, _)| !matches!(item, SettingItem::Back | SettingItem::Keys | SettingItem::Buttons));
        let change = picked.map(|k| (SETTING_ITEMS[k], true)).or(sided);
        let back = input.back.then_some(SettingsExit::Back);
        let Some((item, forward)) = change else { return back };
        match item {
            SettingItem::Language => speak(settings, forward),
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
            SettingItem::Outlines => {
                settings.outlines = !settings.outlines;
                night::set_outlines(settings.outlines);
            }
            SettingItem::WaveEffects => {
                settings.wave_effects = !settings.wave_effects;
                waves::set_effects(settings.wave_effects);
            }
            SettingItem::FrameLimit => settings.frame_limit = settings.next_limit(forward),
            SettingItem::FrameRate => settings.show_fps = !settings.show_fps,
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
            SettingItem::Keys => return Some(SettingsExit::Keys(Device::Keyboard)),
            SettingItem::Buttons if input.has_pad => return Some(SettingsExit::Keys(Device::Pad)),
            SettingItem::Buttons => {}
            SettingItem::Back => return Some(SettingsExit::Back),
        }
        save(settings);
        back
    }
}

/// Goes on to the next language, or back to the one before, and saves it.
fn speak(settings: &mut Settings, forward: bool) {
    settings.language = Some(settings.speaks().next(forward));
    lang::speak(settings.speaks());
    save(settings);
}

/// Whether what was last saved could be: the welcome menu says so if not.
static SAVED: AtomicBool = AtomicBool::new(true);

/// Saves the settings, saying so in the terminal and in the menu if it fails.
pub fn save(settings: &Settings) {
    let saved = settings.save();
    SAVED.store(saved.is_ok(), Ordering::Relaxed);
    if let Err(e) = saved {
        eprintln!("game: settings not saved: {e}");
    }
}

/// What a screen of keys is about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Device {
    Keyboard,
    Pad,
}

impl Device {
    /// The actions it can be told to do otherwise: a pad always moves with its stick or its cross.
    fn actions(self) -> &'static [Action] {
        match self {
            Device::Keyboard => &Action::ALL,
            Device::Pad => Action::ALL.split_at(4).1,
        }
    }
}

/// The screen of the keys, and that of the buttons of a pad: each action and what does it;
/// Enter or a click on one waits for another, which then does it alone (Esc cancels).
#[derive(Default)]
pub struct KeysScreen {
    selected: usize,
    /// The action waiting for its key, or its button.
    waiting: Option<Action>,
}

impl KeysScreen {
    /// Opens it at its first line.
    pub fn open(&mut self) {
        *self = Self::default();
    }

    /// Draws the keys, or the buttons, and reads `input`, changing and saving `settings`.
    /// True when the player goes back.
    pub fn frame(&mut self, of: Device, input: &MenuCommands, settings: &mut Settings) -> bool {
        let title = text(if of == Device::Pad { "pad.title" } else { "keys.title" });
        if let Some(action) = self.waiting {
            self.wait_for(action, title, of, input, settings);
            return false;
        }
        let mut labels: Vec<(String, bool)> = of
            .actions()
            .iter()
            .map(|&a| {
                let names = if of == Device::Pad { names(&settings.buttons, a) } else { names(&settings.keys, a) };
                let fires = [Action::FireLeft, Action::FireBoth, Action::FireRight].iter().position(|&f| f == a);
                let color = fires.map_or(String::new(), |k| format!(" ({})", colors::level_names()[k]));
                (format!("{}{color}: {names}", a.label()), true)
            })
            .collect();
        labels.push((text(if of == Device::Pad { "pad.default" } else { "keys.default" }).to_owned(), true));
        labels.push((text("settings.back").to_owned(), true));
        let subtitle = if of == Device::Pad { menu_line("pad.subtitle") } else { text("keys.subtitle").to_owned() };
        draw_title(title, &subtitle);
        let top = screen_height() * 0.31;
        let picked = list(&mut self.selected, &labels, top, input, over_the_footer(KEY_ITEM_SIZE, top, labels.len()));
        draw_help(input, if of == Device::Pad { "pad.footer" } else { "keys.footer" }, "pad.keys_footer");
        match picked {
            Some(k) if k < of.actions().len() => self.waiting = Some(of.actions()[k]),
            Some(k) if k == of.actions().len() => {
                match of {
                    Device::Keyboard => settings.keys = Keys::default(),
                    Device::Pad => settings.buttons = Buttons::default(),
                }
                save(settings);
            }
            Some(_) => return true,
            None => {}
        }
        input.back
    }

    fn wait_for(&mut self, action: Action, title: &str, of: Device, input: &MenuCommands, settings: &mut Settings) {
        draw_title(title, "");
        let with_menu = [("action", &action.label() as &dyn std::fmt::Display), ("menu", &menu_button())];
        let asked = match of {
            Device::Keyboard if input.with_pad => text_with("pad.press_key", &with_menu),
            Device::Keyboard => text_with("keys.press", &with_menu[..1]),
            Device::Pad => text_with("pad.press", &with_menu),
        };
        draw_centered(&asked, screen_height() * 0.5, ITEM_SIZE, WHITE);
        let chosen = match of {
            Device::Keyboard => {
                input.key.filter(|k| ALL_KEYS.contains(k)).map(|key| settings.keys.bind(action, key)).is_some()
            }
            // Any other button that goes back in a menu is one to choose here.
            Device::Pad if input.select => false,
            Device::Pad => input.button.map(|button| settings.buttons.bind(action, button)).is_some(),
        };
        if chosen {
            save(settings);
        }
        if chosen || input.back {
            self.waiting = None;
        }
    }
}

/// How large the text of `count` lines from `top` is: that size, or what leaves them all over the
/// footer, however low the window.
fn over_the_footer(size: f32, top: f32, count: usize) -> f32 {
    size.min((screen_height() - 60.0 - top) / (count as f32 * LINE))
}

/// The names of what does an action, one after the other.
fn names<K: Pressed>(bindings: &Bindings<K>, action: Action) -> String {
    let names: Vec<String> = bindings.of(action).iter().map(|&k| k.name()).collect();
    if names.is_empty() { text("keys.none").to_owned() } else { names.join(", ") }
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
/// From a line of a list to the next, for text of size 1.
const LINE: f32 = 1.53;

/// Draws `labels` as a list (each with whether it can be used; others are
/// dimmed), the selected one framed, starting at height `top`; reads up
/// and down, the mouse moving or clicking, and Enter or Space. The item
/// used this frame, if any.
fn list(selected: &mut usize, labels: &[(String, bool)], top: f32, input: &MenuCommands, size: f32) -> Option<usize> {
    let gap = size * LINE;
    *selected = (*selected).min(labels.len() - 1);
    if input.down {
        *selected = (*selected + 1) % labels.len();
    }
    if input.up {
        *selected = (*selected + labels.len() - 1) % labels.len();
    }
    let mut clicked = None;
    for (k, (label, usable)) in labels.iter().enumerate() {
        let size = fitting(label, size, 0.94 * screen_width());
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
    let y = screen_height() * 0.2;
    draw_centered(title, y, 64.0, WHITE);
    draw_centered(subtitle, y + 40.0, 22.0, GRAY);
    // The three levels' colors, as a band under the title.
    let band = 240.0;
    let left = (screen_width() - band) / 2.0;
    for (k, &w) in SHOT_LEVELS.iter().enumerate() {
        let [r, g, b, _] = colors::shot_color(w);
        let x = left + k as f32 * band / 3.0;
        draw_rectangle(x, y + 60.0, band / 3.0 - 4.0, 6.0, Color::from_rgba(r, g, b, 255));
    }
}

/// The help at the bottom of a screen: that text, or the other one for who holds a pad.
pub fn draw_help(input: &MenuCommands, with_keys: &'static str, with_pad: &'static str) {
    draw_footer(&if input.with_pad { menu_line(with_pad) } else { text(with_keys).to_owned() });
}

/// A line of help at the bottom of the screen.
fn draw_footer(text: &str) {
    draw_centered(text, screen_height() - 24.0, 18.0, GRAY);
}

/// A line in the middle of the screen, smaller if it does not hold in it.
pub fn draw_centered(text: &str, y: f32, size: f32, color: Color) {
    if text.is_empty() {
        return;
    }
    let size = fitting(text, size, 0.94 * screen_width());
    let width = measure_text(text, None, size as u16, 1.0).width;
    draw_text(text, (screen_width() - width) / 2.0, y, size, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pad_chooses_all_but_how_it_moves() {
        use Action::*;
        let left = Action::ALL.into_iter().filter(|a| !Device::Pad.actions().contains(a));
        assert_eq!(left.collect::<Vec<_>>(), [MoveUp, MoveDown, MoveLeft, MoveRight]);
    }
}
