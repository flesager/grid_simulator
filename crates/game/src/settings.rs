// SPDX-License-Identifier: GPL-3.0-or-later
//! The player's settings: window size, full screen, language, colors, music, keys, buttons; how far
//! in the adventure they went, the bosses they met, their best scores. Kept in a
//! small text file (one `key = value` per line) in the user's config
//! folder, so that they carry over from one game to the next.

use std::ffi::OsString;
use std::path::PathBuf;

use sim::adventure::{LEVELS, LEVELS_A_CHAPTER};
use sim::survival::LANDS;
use sim::tuning::{BOMBS_AT_START, BOMBS_MOST};

use crate::colors::Palette;
use crate::frame_rate::LIMITS;
use crate::keys::Keys;
use crate::lang::Language;
use crate::pad::Buttons;

/// Window sizes offered, in pixels (width, height).
pub const RESOLUTIONS: [(u32, u32); 6] =
    [(1280, 800), (1440, 900), (1680, 1050), (1920, 1080), (1920, 1200), (2560, 1440)];

/// What a step of 10% of the music's volume changes, in decibels: the lowest
/// one, 22 dB down, is still heard in a quiet room.
const VOLUME_STEP_DECIBELS: f32 = 2.5;

/// The player's settings.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// Window size, in pixels, when not full screen.
    pub resolution: (u32, u32),
    /// Full screen, or a window.
    pub fullscreen: bool,
    /// None until it was chosen: that of the system then.
    pub language: Option<Language>,
    /// The colors waves and structures use.
    pub palette: Palette,
    /// Whether the outline of the rock shows by night.
    pub outlines: bool,
    /// Whether the waves shine and tear.
    pub wave_effects: bool,
    /// The most frames a second, if not as many as the screen shows; and whether their number shows.
    pub frame_limit: Option<u32>,
    pub show_fps: bool,
    /// The keys of each action.
    pub keys: Keys,
    /// The buttons of each action, on a pad.
    pub buttons: Buttons,
    /// How loud the music is, in percent (0: off), and whether it is muted.
    pub music_volume: u32,
    pub music_muted: bool,
    /// Where the last adventure is at: its level, to resume it from, and the
    /// bombs the player had as they got there.
    pub reached_level: u32,
    pub adventure_bombs: u32,
    /// The bosses met so far, by level: a bit each, the first one for level 1.
    pub bosses_met: u128,
    /// The best score on the field of each land, and the wave it was made at.
    records: [Option<(u32, u32)>; LANDS as usize],
}

const _: () = assert!(LEVELS <= u128::BITS, "a bit for each boss");

impl Default for Settings {
    fn default() -> Self {
        Self {
            resolution: RESOLUTIONS[0],
            fullscreen: false,
            language: None,
            palette: Palette::Classic,
            outlines: false,
            wave_effects: true,
            frame_limit: None,
            show_fps: false,
            keys: Keys::default(),
            buttons: Buttons::default(),
            music_volume: 70,
            music_muted: false,
            reached_level: 1,
            adventure_bombs: BOMBS_AT_START,
            bosses_met: 0,
            records: [None; LANDS as usize],
        }
    }
}

impl Settings {
    /// How loud to play the music, from 0 to 1: the same number of decibels
    /// less for each step down, which the ear hears as even.
    pub fn music_level(&self) -> f32 {
        if self.music_muted || self.music_volume == 0 {
            return 0.0;
        }
        let steps = (100 - self.music_volume.min(100)) as f32 / 10.0;
        10f32.powf(-VOLUME_STEP_DECIBELS * steps / 20.0)
    }

    /// The settings in this text: unknown or bad lines are left out, and
    /// what is missing keeps its default.
    pub fn from_text(text: &str) -> Self {
        let mut s = Self::default();
        let (mut has_action_key, mut knows_the_end) = (false, false);
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            match (key.trim(), value.trim()) {
                ("resolution", v) => {
                    if let Some((w, h)) = v.split_once('x')
                        && let (Ok(w), Ok(h)) = (w.trim().parse(), h.trim().parse())
                        && (640..=16384).contains(&w)
                        && (400..=16384).contains(&h)
                    {
                        s.resolution = (w, h);
                    }
                }
                ("fullscreen", v) => s.fullscreen = v == "true",
                ("language", v) => s.language = Language::from_code(v),
                ("palette", "color-blind") => s.palette = Palette::ColorBlind,
                ("palette", _) => s.palette = Palette::Classic,
                ("outlines", v) => s.outlines = v == "true",
                ("wave_effects", v) => s.wave_effects = v != "false",
                ("frame_limit", v) => s.frame_limit = v.parse().ok().filter(|&n| LIMITS.contains(&Some(n))),
                ("show_fps", v) => s.show_fps = v == "true",
                ("music_volume", v) => s.music_volume = v.parse().map_or(s.music_volume, |v: u32| v.min(100)),
                ("music_muted", v) => s.music_muted = v == "true",
                ("adventure_bombs", v) => s.adventure_bombs = v.parse().unwrap_or(BOMBS_AT_START).min(BOMBS_MOST),
                ("bosses_met", v) => {
                    v.split(' ').filter_map(|l| l.parse().ok()).for_each(|level| s.meet(level));
                }
                // Past the last one: it was finished, and the next one there is comes after it.
                ("reached_level", v) => s.reached_level = v.parse().unwrap_or(1).clamp(1, LEVELS + 1),
                ("levels", _) => knows_the_end = true,
                (key, v) if key.starts_with("survival.") => s.read_record(key, v),
                (key, value) => {
                    has_action_key |= key == "key.action";
                    s.keys.read_line(key, value);
                    s.buttons.read_line(key, value);
                }
            }
        }
        // Until there were 21 levels, whoever had finished the last one was still said to be
        // there: they have met its boss, at least.
        if !knows_the_end && s.reached_level == 20 && s.has_met(20) {
            s.reached_level = 21;
        }
        if !has_action_key {
            s.keys.add_the_action_key();
        }
        // Saved before the bestiary: they were met on the way.
        (1..s.reached_level).for_each(|level| s.meet(level));
        s
    }

    /// The level the adventure goes on from.
    pub fn resumes_at(&self) -> u32 {
        self.reached_level.min(LEVELS)
    }

    /// Notes that the boss of this level was met.
    pub fn meet(&mut self, level: u32) {
        if (1..=LEVELS).contains(&level) {
            self.bosses_met |= 1 << (level - 1);
        }
    }

    /// Whether the boss of this level was met.
    pub fn has_met(&self, level: u32) -> bool {
        (1..=LEVELS).contains(&level) && self.bosses_met & (1 << (level - 1)) != 0
    }

    /// The best score on the field of a land, from 1, and the wave it was made at.
    pub fn record(&self, land: u32) -> Option<(u32, u32)> {
        *self.records.get(land.checked_sub(1)? as usize)?
    }

    /// Keeps that score if it is the best on that land: whether it is.
    pub fn beats_the_record(&mut self, land: u32, (score, wave): (u32, u32)) -> bool {
        let is_best = score > self.record(land).map_or(0, |r| r.0);
        if let Some(record) = self.records.get_mut(land as usize - 1).filter(|_| is_best) {
            *record = Some((score, wave));
        }
        is_best
    }

    /// Whether one may play on the field of a land: it is finished in the adventure, or the first.
    pub fn has_opened(&self, land: u32) -> bool {
        land == 1 || self.reached_level > land * LEVELS_A_CHAPTER
    }

    fn read_record(&mut self, key: &str, value: &str) {
        let land = key.split_once('.').and_then(|(_, land)| land.parse::<usize>().ok());
        let Some(record) = land.and_then(|land| self.records.get_mut(land.checked_sub(1)?)) else { return };
        let numbers: Vec<u32> = value.split(' ').filter_map(|v| v.parse().ok()).collect();
        if let [score, wave] = numbers[..] {
            *record = Some((score, wave));
        }
    }

    /// The settings as text, for `from_text`.
    pub fn to_text(&self) -> String {
        let met: Vec<String> = (1..=LEVELS).filter(|&l| self.has_met(l)).map(|l| l.to_string()).collect();
        let palette = match self.palette {
            Palette::Classic => "classic",
            Palette::ColorBlind => "color-blind",
        };
        let records = (1..=LANDS).filter_map(|land| Some((land, self.record(land)?)));
        let records: String =
            records.map(|(land, (score, wave))| format!("survival.{land} = {score} {wave}\n")).collect();
        format!(
            "resolution = {}x{}\nfullscreen = {}\nlanguage = {}\npalette = {palette}\noutlines = {}\nwave_effects = {}\nframe_limit = {}\nshow_fps = {}\nmusic_volume = {}\nmusic_muted = {}\n\
             levels = {LEVELS}\nreached_level = {}\nadventure_bombs = {}\nbosses_met = {}\n{records}{}{}",
            self.resolution.0,
            self.resolution.1,
            self.fullscreen,
            self.language.map_or("", Language::code),
            self.outlines,
            self.wave_effects,
            self.frame_limit.map_or("none".to_owned(), |n| n.to_string()),
            self.show_fps,
            self.music_volume,
            self.music_muted,
            self.reached_level,
            self.adventure_bombs,
            met.join(" "),
            self.keys.to_text(),
            self.buttons.to_text()
        )
    }

    /// Where the settings are kept: `settings.txt`, in the game's folder.
    pub fn path() -> Option<PathBuf> {
        Some(folder()?.join("settings.txt"))
    }

    /// The language of the game: the one chosen, or that of the system.
    pub fn speaks(&self) -> Language {
        self.language.unwrap_or_else(Language::of_this_computer)
    }

    /// The saved settings, or the defaults.
    pub fn load() -> Self {
        Self::path().and_then(|p| std::fs::read_to_string(p).ok()).map_or_else(Self::default, |t| Self::from_text(&t))
    }

    /// Saves the settings (see `path`).
    pub fn save(&self) -> std::io::Result<()> {
        let path = Self::path().ok_or_else(|| std::io::Error::other("no home folder"))?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, self.to_text())
    }

    /// The limit of frames offered after this one, or before it.
    pub fn next_limit(&self, forward: bool) -> Option<u32> {
        let (at, n) = (LIMITS.iter().position(|&l| l == self.frame_limit).unwrap_or(0), LIMITS.len());
        LIMITS[(at + if forward { 1 } else { n - 1 }) % n]
    }

    /// The window size offered before this one.
    pub fn previous_resolution(&self) -> (u32, u32) {
        let n = RESOLUTIONS.len();
        let at = RESOLUTIONS.iter().position(|&r| r == self.resolution);
        RESOLUTIONS[at.map_or(0, |k| (k + n - 1) % n)]
    }

    /// The next window size offered after this one.
    pub fn next_resolution(&self) -> (u32, u32) {
        let at = RESOLUTIONS.iter().position(|&r| r == self.resolution);
        RESOLUTIONS[at.map_or(0, |k| (k + 1) % RESOLUTIONS.len())]
    }
}

/// The folder of what the game keeps: `grid_simulator`, where the system wants it.
pub fn folder() -> Option<PathBuf> {
    Some(config_folder(cfg!(windows), |name| std::env::var_os(name))?.join("grid_simulator"))
}

/// Where programs keep their settings: `$XDG_CONFIG_HOME` (if it is an absolute path, as its
/// spec wants), or else `%APPDATA%` on Windows, `~/.config` anywhere else.
fn config_folder(windows: bool, variable: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let folder = |name| variable(name).map(PathBuf::from);
    let usual = || {
        if windows {
            folder("APPDATA").filter(|p| p.is_absolute())
        } else {
            folder("HOME").map(|home| home.join(".config"))
        }
    };
    folder("XDG_CONFIG_HOME").filter(|p| p.is_absolute()).or_else(usual)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn the_settings_go_where_the_system_keeps_them() {
        // Absolute, on whichever system this runs.
        let (asked, roaming) = (std::env::temp_dir().join("asked"), std::env::temp_dir().join("roaming"));
        let of = |windows, set: &[(&str, &Path)]| {
            config_folder(windows, |name| set.iter().find(|v| v.0 == name).map(|v| v.1.into()))
        };
        let (home, here) = (("HOME", Path::new("home")), Path::new("here"));
        let both = [home, ("APPDATA", roaming.as_path())];
        assert_eq!(of(false, &both), Some(PathBuf::from("home").join(".config")));
        assert_eq!(of(true, &both), Some(roaming.clone()));
        // The one asked for goes first, if it says where from the root.
        let own = ("XDG_CONFIG_HOME", asked.as_path());
        assert_eq!((of(false, &[own, home]), of(true, &[own])), (Some(asked.clone()), Some(asked.clone())));
        assert_eq!(of(false, &[("XDG_CONFIG_HOME", here), home]), of(false, &[home]));
        // Nothing to go by: they are not kept, rather than left anywhere.
        assert_eq!((of(true, &[home]), of(true, &[("APPDATA", here)]), of(false, &[])), (None, None, None));
    }

    #[test]
    fn an_old_file_gets_an_action_key_whatever_it_says() {
        use crate::keys::Action;
        use macroquad::prelude::KeyCode;
        for (text, key) in [
            ("", KeyCode::E),
            ("key.bomb = Space E", KeyCode::E),
            ("key.right = E", KeyCode::F),
            ("# key.action is not there\nkey.right = E", KeyCode::F),
            ("key.action = T", KeyCode::T),
        ] {
            assert_eq!(Settings::from_text(text).keys.of(Action::Act), [key], "{text:?}");
        }
        // Left without one on purpose.
        assert!(Settings::from_text("key.action =").keys.of(Action::Act).is_empty());
    }

    #[test]
    fn settings_read_back_what_they_write() {
        let mut s = Settings {
            resolution: (1920, 1080),
            fullscreen: true,
            language: Some(Language::German),
            palette: Palette::ColorBlind,
            outlines: true,
            wave_effects: false,
            frame_limit: Some(60),
            show_fps: true,
            music_volume: 30,
            music_muted: true,
            reached_level: 7,
            adventure_bombs: 5,
            ..Settings::default()
        };
        [1, 2, 3, 4, 5, 6, 7, 12].into_iter().for_each(|level| s.meet(level));
        assert!(s.beats_the_record(4, (12340, 17)) && !s.beats_the_record(4, (900, 30)));
        assert_eq!((s.record(4), s.record(1), s.record(0), s.record(11)), (Some((12340, 17)), None, None, None));
        s.keys.bind(crate::keys::Action::Pause, macroquad::prelude::KeyCode::F5);
        s.buttons.bind(crate::keys::Action::Mute, crate::pad::PadButton::LeftStick);
        assert_eq!(Settings::from_text(&s.to_text()), s);
        assert_eq!(Settings::from_text(""), Settings::default());
        // Bad lines are left out.
        let bad = Settings::from_text("survival.0 = 3 4\nsurvival.11 = 3 4\nsurvival.x = 3 4\nsurvival.2 = 3\n");
        assert_eq!(bad, Settings::default());
        let bad = Settings::from_text("resolution = 10x10\nwhatever\npalette = color-blind\n");
        assert_eq!(bad, Settings { palette: Palette::ColorBlind, ..Settings::default() });
    }

    #[test]
    fn settings_from_before_the_music_still_load() {
        let old = "resolution = 2560x1440\nfullscreen = true\npalette = classic\nreached_level = 8\nkey.restart = M\n";
        let s = Settings::from_text(old);
        assert_eq!((s.resolution, s.reached_level), ((2560, 1440), 8));
        assert_eq!(s.adventure_bombs, BOMBS_AT_START, "saved before there were bombs");
        assert!(s.has_met(7) && !s.has_met(8), "and before there was a bestiary");
        assert_eq!((s.music_volume, s.music_muted), (70, false));
        // A key chosen before stays the player's: muting goes without.
        assert_eq!(s.keys.of(crate::keys::Action::Restart), [macroquad::prelude::KeyCode::M]);
        assert!(s.keys.of(crate::keys::Action::Mute).is_empty());
        assert_eq!(Settings::from_text("music_volume = 900").music_volume, 100);
        assert_eq!(Settings::from_text("music_volume = loud").music_volume, 70);
    }

    #[test]
    fn muted_or_at_zero_the_music_is_silent() {
        let at =
            |music_volume, music_muted| Settings { music_volume, music_muted, ..Settings::default() }.music_level();
        assert_eq!((at(0, false), at(70, true), at(100, false)), (0.0, 0.0, 1.0));
        // Even steps, and the lowest is no silence.
        assert!((1..10).all(|k| (at(10 * k + 10, false) / at(10 * k, false) - 1.334).abs() < 0.01));
        assert!(at(10, false) > 0.07);
    }

    #[test]
    fn resolutions_go_round() {
        let mut s = Settings::default();
        for _ in 0..RESOLUTIONS.len() {
            s.resolution = s.next_resolution();
        }
        assert_eq!(s.resolution, RESOLUTIONS[0]);
        s.resolution = s.previous_resolution();
        assert_eq!(s.resolution, RESOLUTIONS[RESOLUTIONS.len() - 1]);
        assert_eq!(Settings::from_text("resolution = 99999x800").resolution, RESOLUTIONS[0], "too large");
    }

    #[test]
    fn limits_go_round_and_no_other_is_read() {
        let mut s = Settings::default();
        for &limit in LIMITS.iter().cycle().skip(1).take(LIMITS.len()) {
            s.frame_limit = s.next_limit(true);
            assert_eq!(s.frame_limit, limit);
        }
        assert_eq!(s.next_limit(false), LIMITS[LIMITS.len() - 1]);
        assert_eq!(Settings::from_text("frame_limit = 45").frame_limit, None);
    }

    #[test]
    fn who_finished_the_last_level_goes_on_when_there_are_more() {
        // As written by this version: past the last level.
        let done = Settings { reached_level: LEVELS + 1, ..Settings::default() };
        let read = Settings::from_text(&done.to_text());
        assert_eq!((read.reached_level, read.resumes_at()), (LEVELS + 1, LEVELS));
        // Saved when 20 was the last one: having met its boss, or not yet.
        let at_20 = |met: &str| Settings::from_text(&format!("reached_level = 20\nbosses_met = {met}\n")).resumes_at();
        assert_eq!((at_20("19 20"), at_20("19")), (21, 20));
        // Since then, still at 20 is still at 20.
        let mut there = Settings { reached_level: 20, ..Settings::default() };
        there.meet(20);
        assert_eq!(Settings::from_text(&there.to_text()).resumes_at(), 20);
    }
}
