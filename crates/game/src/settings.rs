// SPDX-License-Identifier: GPL-3.0-or-later
//! The player's settings: window size, full screen, colors, keys; and how far
//! in the adventure they went. Kept in a
//! small text file (one `key = value` per line) in the user's config
//! folder, so that they carry over from one game to the next.

use std::path::PathBuf;

use sim::path_gen::MAX_LEVEL;

use crate::colors::Palette;
use crate::keys::Keys;

/// Window sizes offered, in pixels (width, height).
pub const RESOLUTIONS: [(u32, u32); 6] =
    [(1280, 800), (1440, 900), (1680, 1050), (1920, 1080), (1920, 1200), (2560, 1440)];

/// The player's settings.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// Window size, in pixels, when not full screen.
    pub resolution: (u32, u32),
    /// Full screen, or a window.
    pub fullscreen: bool,
    /// The colors waves and structures use.
    pub palette: Palette,
    /// The keys of each action.
    pub keys: Keys,
    /// The highest level of the adventure reached: the player starts from
    /// any level up to it.
    pub reached_level: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            resolution: RESOLUTIONS[0],
            fullscreen: false,
            palette: Palette::Classic,
            keys: Keys::default(),
            reached_level: 1,
        }
    }
}

impl Settings {
    /// The settings in this text: unknown or bad lines are left out, and
    /// what is missing keeps its default.
    pub fn from_text(text: &str) -> Self {
        let mut s = Self::default();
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
                ("palette", "color-blind") => s.palette = Palette::ColorBlind,
                ("palette", _) => s.palette = Palette::Classic,
                ("reached_level", v) => s.reached_level = v.parse().unwrap_or(1).clamp(1, MAX_LEVEL),
                (key, value) => s.keys.read_line(key, value),
            }
        }
        s
    }

    /// The settings as text, for `from_text`.
    pub fn to_text(&self) -> String {
        let palette = match self.palette {
            Palette::Classic => "classic",
            Palette::ColorBlind => "color-blind",
        };
        format!(
            "resolution = {}x{}\nfullscreen = {}\npalette = {palette}\nreached_level = {}\n{}",
            self.resolution.0,
            self.resolution.1,
            self.fullscreen,
            self.reached_level,
            self.keys.to_text()
        )
    }

    /// Where the settings are kept: `$XDG_CONFIG_HOME` (if it is an
    /// absolute path, as its spec wants) or `~/.config`, in
    /// `grid_simulator/settings.txt`.
    pub fn path() -> Option<PathBuf> {
        let config = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
        Some(config.join("grid_simulator").join("settings.txt"))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_read_back_what_they_write() {
        let mut s = Settings {
            resolution: (1920, 1080),
            fullscreen: true,
            palette: Palette::ColorBlind,
            reached_level: 7,
            ..Settings::default()
        };
        s.keys.bind(crate::keys::Action::Pause, macroquad::prelude::KeyCode::F5);
        assert_eq!(Settings::from_text(&s.to_text()), s);
        assert_eq!(Settings::from_text(""), Settings::default());
        // Bad lines are left out.
        let bad = Settings::from_text("resolution = 10x10\nwhatever\npalette = color-blind\n");
        assert_eq!(bad, Settings { palette: Palette::ColorBlind, ..Settings::default() });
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
}
