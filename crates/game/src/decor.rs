// SPDX-License-Identifier: GPL-3.0-or-later
//! The decor of the levels: the rock behind its edge, a theme for each chapter; the
//! mirrors, the doors, the dust that waves stir. Only drawn: walls stand where they are.
//! After the sheets of `art/decor`.

mod bosses;
mod buffer;
mod creatures;
mod devices;
mod embers;
mod fair;
mod fittings;
mod frost;
mod garden;
mod glimmer;
mod ground;
mod hazards;
mod hush;
mod machines;
mod rock;
mod sand;
mod set_off;
mod shore;
mod sprite;
mod storm;
mod things;
mod wood;
mod works;

use crate::colors::{EDGE_COLOR_BLIND, Palette};
use crate::play::Play;
pub use bosses::with_the_boss;
pub use embers::frost_and_embers;
pub use ground::{charge, ground};
pub use rock::Rock;
pub use set_off::set_off;
use sim::adventure::{LEVELS_A_CHAPTER, chapter_of};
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
    /// Old ice in broken slabs, and firs under the snow.
    North,
    /// Dark stone under the sand, in courses, with niches and jars.
    City,
    /// Wet slate in leaves that all lean one way, with veins of what lightning melted.
    Storm,
    /// The striped canvas of old tents, in folds, with a hem along the ground.
    Fair,
    /// Old roots and bark, packed like a wall.
    Wood,
    /// The brick wall of an old garden, with its coping.
    Garden,
    /// Smooth, black, and nothing in it.
    Silence,
}

impl Theme {
    /// The one of a level: a chapter is ten of them.
    pub fn of_level(level: u32) -> Self {
        // Each level of the last chapter looks as the land it recalls.
        match chapter_of(crate::returns::recalled(level)) {
            1 => Theme::Tale,
            2 => Theme::Works,
            3 => Theme::Sea,
            4 => Theme::North,
            5 => Theme::City,
            6 => Theme::Storm,
            7 => Theme::Fair,
            8 => Theme::Wood,
            9 => Theme::Garden,
            _ => Theme::Silence,
        }
    }

    /// The one of the game under way.
    pub fn of(play: &Play) -> Self {
        play.adventure().map_or(Theme::Tale, |a| Self::of_level(a.level()))
    }

    pub const ALL: [Self; 10] = [
        Theme::Tale,
        Theme::Works,
        Theme::Sea,
        Theme::North,
        Theme::City,
        Theme::Storm,
        Theme::Fair,
        Theme::Wood,
        Theme::Garden,
        Theme::Silence,
    ];

    /// The face of its rock, at the wall.
    fn face(self) -> [f32; 3] {
        match self {
            Theme::Tale => [82.0, 82.0, 92.0],
            Theme::Works => [90.0, 84.0, 78.0],
            Theme::Sea => [72.0, 86.0, 92.0],
            Theme::North => [84.0, 98.0, 118.0],
            Theme::City => [76.0, 66.0, 72.0],
            Theme::Storm => [70.0, 74.0, 84.0],
            Theme::Fair => [88.0, 80.0, 84.0],
            Theme::Wood => [66.0, 62.0, 68.0],
            Theme::Garden => [80.0, 56.0, 52.0],
            Theme::Silence => [22.0, 22.0, 28.0],
        }
    }

    /// The line along its edge, always the lightest thing of it.
    pub fn edge(self, palette: Palette) -> [f32; 3] {
        match self {
            _ if palette == Palette::ColorBlind => EDGE_COLOR_BLIND,
            Theme::Tale => [131.0, 134.0, 154.0],
            Theme::Works => [145.0, 137.0, 127.0],
            Theme::Sea => [125.0, 150.0, 156.0],
            Theme::North => [158.0, 174.0, 192.0],
            Theme::City => [150.0, 134.0, 134.0],
            Theme::Storm => [140.0, 146.0, 158.0],
            Theme::Fair => [158.0, 146.0, 142.0],
            Theme::Wood => [150.0, 156.0, 150.0],
            Theme::Garden => [176.0, 160.0, 140.0],
            Theme::Silence => [125.0, 130.0, 152.0],
        }
    }
}

/// Where the rock of a map is, to be painted from: none on a map that has none.
pub struct Bedrock {
    theme: Theme,
    /// How much of the village is lit: nothing at its first level, all of it at its last.
    lights: f32,
    size: (usize, usize),
    is_rock: Vec<bool>,
    /// What is set in the walls, or has to be seen first: nothing stands over it.
    keep_off: Vec<fittings::Area>,
}

impl Bedrock {
    pub fn of(play: &Play) -> Option<Self> {
        let (arena, level) = (play.arena(), play.adventure().map_or(1, |a| a.level()));
        let size = (arena.width(), arena.height());
        let mut is_rock = vec![false; size.0 * size.1];
        for (x, y) in arena.structures().iter().filter(|s| s.is_bedrock()).flat_map(|s| s.cells()) {
            is_rock[y * size.0 + x] = true;
        }
        let around = |(x0, y0, x1, y1): sim::structure::Rect, by: f32| {
            (x0 as f32 - by, y0 as f32 - by, x1 as f32 + by, y1 as f32 + by)
        };
        // A hearth is as warm as an iron that is soft: farther from those.
        let irons = arena.embers().map(|e| around(arena.structures()[e.body].bounds(), 24.0));
        let set = arena.structures().iter().filter(|s| !s.is_bedrock()).map(|s| around(s.bounds(), 4.0));
        let medal = play.adventure().and_then(|a| buffer::medal_box(a.path()));
        let keep_off = irons.chain(set).chain(medal).collect();
        let lights = ((level - 1) as f32 / (LEVELS_A_CHAPTER - 1) as f32).min(1.0);
        is_rock.contains(&true).then_some(Self { theme: Theme::of(play), lights, size, is_rock, keep_off })
    }

    pub fn paint(&self, palette: Palette) -> Rock {
        let mut rock = Rock::new(self.size, |x, y| self.is_rock[y * self.size.0 + x], self.theme, palette);
        rock.furnish(self.lights, &self.keep_off);
        rock
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chapter_is_ten_levels() {
        assert_eq!([1, 10, 11, 20, 21, 30, 31].map(Theme::of_level), {
            use Theme::{North, Sea, Tale, Works};
            [Tale, Tale, Works, Works, Sea, Sea, North]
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
