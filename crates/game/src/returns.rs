// SPDX-License-Identifier: GPL-3.0-or-later
//! In the country of the Silence a room is gray, and quiet, until one gives it back: as its door opens, the land
//! it recalls has its colors again, and its song one more of its layers. Only the rock is gray: what one fires
//! at, what serves and what wounds always keep their colors.

use sim::adventure::{Adventure, chapter_of};
use sim::arena::SilenceSight;
use sim::structure::Rect;

/// The chapter where all that is.
const COUNTRY: u32 = 10;
/// How many ticks a room takes to have its colors again (2 s).
const TAKES: u64 = 360;
/// How far into the rock around a room its color goes, in cells.
const AROUND: usize = 54;

/// The level whose land a level recalls: itself, before the country of the Silence and in its last level.
pub fn recalled(level: u32) -> u32 {
    if chapter_of(level) == COUNTRY && !level.is_multiple_of(10) { (level - 1) % 10 * 10 + level % 10 } else { level }
}

/// What came back so far in the level under way.
#[derive(Clone, Debug, Default)]
pub struct Returns {
    /// The room, with the rock around it, and the tick it was given back; none at all where nothing is gray.
    rooms: Vec<(Rect, Option<u64>)>,
}

impl Returns {
    pub fn of(adventure: Option<&Adventure>) -> Self {
        let Some(a) = adventure.filter(|a| chapter_of(a.level()) == COUNTRY) else { return Self::default() };
        let around =
            |(x0, y0, x1, y1): Rect| (x0.saturating_sub(AROUND), y0.saturating_sub(AROUND), x1 + AROUND, y1 + AROUND);
        Self { rooms: a.path().rooms.iter().map(|r| (around(r.bounds), None)).collect() }
    }

    /// Whether this level is gray at first.
    pub fn is_gray(&self) -> bool {
        !self.rooms.is_empty()
    }

    /// Sees which rooms are open now; to be told after each tick.
    pub fn watch(&mut self, a: &Adventure) {
        if !self.is_gray() {
            return;
        }
        let (path, arena) = (a.path(), a.arena());
        let ship = (arena.player().x, arena.player().y);
        let beaten = arena.boss().is_some_and(|b| b.is_beaten());
        let last = self.rooms.len() - 1;
        for k in 0..self.rooms.len() {
            if self.rooms[k].1.is_some() {
                continue;
            }
            let door = path.locks.iter().find(|l| path.passages[l.passage].from == k).map(|l| l.door);
            let is_open = match door {
                _ if k == last => beaten,
                Some(door) => arena.structures()[door].is_broken(),
                // Without a door: once one is past it.
                None => path.passages.iter().filter(|p| p.from == k).any(|p| {
                    let (x0, y0, x1, y1) = path.rooms[p.to].bounds;
                    (x0 as f32..x1 as f32).contains(&ship.0) && (y0 as f32..y1 as f32).contains(&ship.1)
                }),
            };
            if is_open {
                self.rooms[k].1 = Some(arena.tick());
            }
        }
    }

    /// The rooms that have their colors again, with the rock around them, and how much of them so far, from 0 to 1.
    pub fn given_back(&self, tick: u64) -> impl Iterator<Item = (Rect, f32)> + '_ {
        let share = move |at: u64| (tick.saturating_sub(at) as f32 / TAKES as f32).min(1.0);
        self.rooms.iter().filter_map(move |&(room, at)| at.map(|at| (room, share(at))))
    }

    /// How much color there is at a point of the map, from 0 to 1.
    pub fn color_at(&self, (x, y): (f32, f32), tick: u64) -> f32 {
        if !self.is_gray() {
            return 1.0;
        }
        let holds = |r: &Rect| (r.0 as f32..r.2 as f32).contains(&x) && (r.1 as f32..r.3 as f32).contains(&y);
        self.given_back(tick).filter(|(room, _)| holds(room)).map(|r| r.1).fold(0.0, f32::max)
    }

    /// How much there is of each layer of the song: chords, bass, beat, tune. In the last level the hearts have them.
    pub fn song(&self, a: &Adventure) -> [f32; 4] {
        if !self.is_gray() {
            return [1.0; 4];
        }
        if a.level().is_multiple_of(10) {
            let lit = match a.arena().silence_sight() {
                Some(SilenceSight::Dark { hearts, small, .. }) => {
                    // The violet one the deep note, the red one the bass, the green one the beat, the blue one the tune.
                    let all = small.is_some();
                    [3, 1, 2, 0].map(|n| all || hearts[n].is_lit)
                }
                _ => [a.arena().boss().is_some_and(|b| b.is_beaten()); 4],
            };
            return lit.map(|l| if l { 1.0 } else { 0.0 });
        }
        // The first room gives nothing but one's own shots.
        let given = self.rooms.iter().skip(1).filter(|r| r.1.is_some()).count();
        [1, 2, 3, 4].map(|n| if given >= n { 1.0 } else { 0.0 })
    }
}

/// How much there is of each layer of the song on a land of the survival mode: in the country they come back one after the other, every second
/// wave.
pub fn song_of(land: u32, wave: u32) -> [f32; 4] {
    [2, 4, 6, 8].map(|back| if land != COUNTRY || wave >= back { 1.0 } else { 0.0 })
}

/// The same color, gray.
pub fn gray([r, g, b, a]: [u8; 4]) -> [u8; 4] {
    let light = (0.30 * r as f32 + 0.59 * g as f32 + 0.11 * b as f32) as u8;
    [light, light, light, a]
}

/// From gray to its color, by a share.
pub fn faded(color: [u8; 4], share: f32) -> [u8; 4] {
    let dull = gray(color);
    [0, 1, 2, 3].map(|k| (dull[k] as f32 + (color[k] as f32 - dull[k] as f32) * share.clamp(0.0, 1.0)) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_the_survival_of_the_country_the_song_comes_back_by_layers() {
        assert_eq!([1, 2, 5, 8].map(|wave| song_of(COUNTRY, wave).iter().sum::<f32>()), [0.0, 1.0, 2.0, 4.0]);
        assert_eq!(song_of(1, 1), [1.0; 4]);
    }

    #[test]
    fn each_level_of_the_country_recalls_a_land() {
        assert_eq!([91, 92, 95, 99, 100].map(recalled), [1, 12, 45, 89, 100]);
        assert_eq!((recalled(37), recalled(90)), (37, 90));
        for level in 91..=99 {
            assert_eq!(chapter_of(recalled(level)), level - 90);
        }
    }

    #[test]
    fn a_room_is_given_back_as_its_door_opens() {
        let mut a = Adventure::new(1, 91);
        let mut r = Returns::of(Some(&a));
        assert!(r.is_gray() && !Returns::of(Some(&Adventure::new(1, 90))).is_gray());
        r.watch(&a);
        assert_eq!(r.song(&a), [0.0; 4]);
        assert_eq!(r.given_back(a.arena().tick()).count(), 0);
        assert!(a.go_to_boss());
        r.watch(&a);
        // All but the one of the boss: their colors, and the whole song.
        let given = r.given_back(a.arena().tick()).count();
        assert!(given > 4 && given < a.path().rooms.len(), "{given} rooms");
        assert_eq!(r.song(&a), [1.0; 4]);
    }

    #[test]
    fn gray_keeps_how_light_a_color_is() {
        assert_eq!(gray([200, 100, 50, 255])[3], 255);
        assert_eq!(faded([200, 100, 50, 255], 1.0), [200, 100, 50, 255]);
    }
}
