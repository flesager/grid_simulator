// SPDX-License-Identifier: GPL-3.0-or-later
//! The decor of the levels: the rock behind its edge, a theme for each chapter; the
//! mirrors, the doors, the dust that waves stir. Only drawn: walls stand where they are.
//! After the sheets of `art/decor`.

mod bosses;
mod buffer;
mod creatures;
mod devices;
mod glimmer;
mod ground;
mod hazards;
mod machines;
mod rock;
mod set_off;
mod shore;
mod things;
mod works;

use crate::colors::{EDGE_COLOR_BLIND, Palette};
use crate::play::Play;
pub use bosses::with_the_boss;
pub use ground::{charge, ground};
pub use rock::Rock;
pub use set_off::set_off;
use sim::arena::Arena;
pub use things::things;

/// What the rock of a chapter is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    /// Round stones and roots.
    Tale,
    /// Riveted plates of dull bronze.
    Works,
    /// Layers worn by the tide, with shells in them.
    Sea,
}

impl Theme {
    /// The one of a level: a chapter is ten of them.
    pub fn of_level(level: u32) -> Self {
        match level {
            0..=10 => Theme::Tale,
            11..=20 => Theme::Works,
            _ => Theme::Sea,
        }
    }

    /// The one of the game under way.
    pub fn of(play: &Play) -> Self {
        play.adventure().map_or(Theme::Tale, |a| Self::of_level(a.level()))
    }

    pub const ALL: [Self; 3] = [Theme::Tale, Theme::Works, Theme::Sea];

    /// The face of its rock, at the wall.
    fn face(self) -> [f32; 3] {
        match self {
            Theme::Tale => [82.0, 82.0, 92.0],
            Theme::Works => [90.0, 84.0, 78.0],
            Theme::Sea => [72.0, 86.0, 92.0],
        }
    }

    /// The line along its edge, always the lightest thing of it.
    pub fn edge(self, palette: Palette) -> [f32; 3] {
        match self {
            _ if palette == Palette::ColorBlind => EDGE_COLOR_BLIND,
            Theme::Tale => [131.0, 134.0, 154.0],
            Theme::Works => [145.0, 137.0, 127.0],
            Theme::Sea => [125.0, 150.0, 156.0],
        }
    }
}

/// Where the rock of a map is, to be painted from: none on a map that has none.
pub struct Bedrock {
    size: (usize, usize),
    is_rock: Vec<bool>,
}

impl Bedrock {
    pub fn of(arena: &Arena) -> Option<Self> {
        let size = (arena.width(), arena.height());
        let mut is_rock = vec![false; size.0 * size.1];
        for (x, y) in arena.structures().iter().filter(|s| s.is_bedrock()).flat_map(|s| s.cells()) {
            is_rock[y * size.0 + x] = true;
        }
        is_rock.contains(&true).then_some(Self { size, is_rock })
    }

    pub fn paint(&self, theme: Theme, palette: Palette) -> Rock {
        Rock::new(self.size, |x, y| self.is_rock[y * self.size.0 + x], theme, palette)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chapter_is_ten_levels() {
        assert_eq!([1, 10, 11, 20, 21].map(Theme::of_level), {
            use Theme::{Sea, Tale, Works};
            [Tale, Tale, Works, Works, Sea]
        });
    }

    #[test]
    fn all_that_a_level_drawn_by_hand_holds_is_drawn() {
        let count = |level, color: [u8; 4]| {
            // Level 0: the survival mode, on an open map.
            let play = match level {
                0 => crate::MapSource::Random(1),
                level => crate::MapSource::Adventure { seed: 1, level },
            }
            .start();
            let whole = (0.0, 0.0, play.arena().width() as f32, play.arena().height() as f32);
            ground(&play, whole).into_iter().chain(things(&play, whole)).filter(|p| p.color == color).count()
        };
        for level in [1, 2] {
            for (what, color) in [
                ("ditch", ground::DITCH),
                ("burrow", things::MOUTH),
                ("gong", things::BRONZE),
                ("medal", buffer::LIGHT),
                ("nest", buffer::DULL),
            ] {
                assert!(count(level, color) > 0, "level {level}: no {what}");
                assert_eq!(count(0, color), 0, "an open map has no {what}");
            }
        }
        assert!(count(2, ground::WELL) > 0 && count(1, ground::WELL) == 0, "the well");
    }
}
