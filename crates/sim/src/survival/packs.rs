// SPDX-License-Identifier: GPL-3.0-or-later
//! What each wave of the survival mode brings: so many points, spent on packs, each kind from its
//! own wave on. Waves go by fives, so that no two in a row are alike: a breath, a single color, a
//! puzzle of colors, a mixture, a crowd.

use crate::arena::{Pack, Tempo};
use crate::rng::Rng;
use crate::tuning::{
    ENEMY_SPEED, FAIR_CROWD, HUNT_CROWD, HUNT_EVERY, HUNT_FEW, HUNT_POINTS, HUNT_SPEED, HUNT_TOUGH, HUNT_WARNS,
    SHOT_LEVELS,
};

/// The last wave that only has a small crowd out at once.
const SMALL_CROWD: u32 = 4;
/// How much more a crowd is worth, and how much sooner its packs follow one another.
const CROWD: f32 = 1.25;
const CROWD_SOONER: f32 = 0.9;

/// The land where somebody does again what one did.
const FAIR: u32 = 7;

/// What a wave is like, by its place among five.
#[derive(Clone, Copy, PartialEq)]
enum Beat {
    Breath,
    OneColor,
    Puzzle,
    Mixture,
    Crowd,
}

fn beat(wave: u32) -> Beat {
    [Beat::Crowd, Beat::Breath, Beat::OneColor, Beat::Puzzle, Beat::Mixture][wave as usize % 5]
}

/// How those of a wave come.
pub(super) fn tempo(wave: u32) -> Tempo {
    let n = (wave - 1) as f32;
    let speed = (HUNT_SPEED[0] + HUNT_SPEED[1] * n).min(HUNT_SPEED[2]);
    let every = HUNT_EVERY as f32 * if beat(wave) == Beat::Crowd { CROWD_SOONER } else { 1.0 };
    Tempo {
        crowd: HUNT_CROWD[usize::from(wave > SMALL_CROWD)],
        wakes: HUNT_WARNS,
        every: every as u64,
        few: HUNT_FEW,
        warns: HUNT_WARNS,
        pace: speed / ENEMY_SPEED,
        tough: 1.0 + HUNT_TOUGH * n,
    }
}

/// The packs of a wave on a land, in the order they come.
pub(super) fn packs(wave: u32, land: u32, rng: &mut Rng) -> Vec<Pack> {
    let beat = beat(wave);
    let mut points = HUNT_POINTS[0] + HUNT_POINTS[1] * (wave - 1) as f32;
    if beat == Beat::Crowd {
        points *= CROWD;
    }
    if land == FAIR {
        points *= FAIR_CROWD;
    }
    let mut colors = Colors::default();
    let only = SHOT_LEVELS[rng.below(3)];
    let mut packs: Vec<Pack> = Vec::new();
    // Half of the cheapest one is still one.
    while points > 1.0 {
        let mut color = |rng: &mut Rng| if beat == Beat::OneColor { only } else { colors.next(rng) };
        let kinds = kinds(wave, beat);
        let all: f32 = kinds.iter().map(|k| k.1).sum();
        let mut left = rng.unit() * all;
        let drawn = kinds.iter().find(|k| {
            left -= k.1;
            left < 0.0
        });
        let pack = match drawn.unwrap_or(&kinds[0]).0 {
            Kind::Sprats => Pack::Sprats(color(rng)),
            Kind::Weasels => Pack::Same(color(rng)),
            Kind::Guarded => Pack::Guarded(color(rng), color(rng)),
            Kind::Trio => Pack::Trio,
            Kind::Eggs => Pack::Eggs,
            Kind::Toad => Pack::Toad(color(rng)),
            Kind::Ermines => Pack::Ermines(color(rng)),
        };
        // Never the same three times in a row.
        let same = |p: &&Pack| std::mem::discriminant(*p) == std::mem::discriminant(&pack);
        if kinds.len() > 1 && packs.iter().rev().take(2).filter(same).count() == 2 {
            continue;
        }
        points -= cost(pack);
        packs.push(pack);
    }
    packs
}

#[derive(Clone, Copy)]
enum Kind {
    Sprats,
    Weasels,
    Guarded,
    Trio,
    Eggs,
    Toad,
    Ermines,
}

/// Which packs a wave may bring, and how likely each is.
fn kinds(wave: u32, beat: Beat) -> Vec<(Kind, f32)> {
    let all = [
        (Kind::Sprats, 1, [3.0, 2.0, 1.0, 2.0, 3.0]),
        (Kind::Weasels, 2, [2.0, 3.0, 1.0, 2.0, 3.0]),
        (Kind::Guarded, 3, [1.0, 1.0, 1.0, 2.0, 1.0]),
        (Kind::Trio, 4, [0.0, 0.0, 3.0, 2.0, 1.0]),
        (Kind::Eggs, 6, [0.0, 0.0, 3.0, 1.0, 1.0]),
        (Kind::Toad, 7, [0.0, 3.0, 1.0, 2.0, 2.0]),
        (Kind::Ermines, 8, [0.0, 0.0, 3.0, 2.0, 1.0]),
    ];
    let known = all.into_iter().filter(|k| wave >= k.1);
    known.map(|(kind, _, likely)| (kind, likely[beat as usize])).filter(|k| k.1 > 0.0).collect()
}

/// What a pack costs, in points.
fn cost(pack: Pack) -> f32 {
    match pack {
        Pack::Sprats(_) => 2.0,
        Pack::Guarded(..) => 2.5,
        Pack::Same(_) => 3.0,
        Pack::Trio | Pack::Toad(_) | Pack::Ermines(_) => 4.0,
        Pack::Hands => 5.0,
        Pack::Eggs => 6.0,
    }
}

/// The three colors, each once before any comes again.
#[derive(Default)]
struct Colors {
    left: Vec<f32>,
}

impl Colors {
    fn next(&mut self, rng: &mut Rng) -> f32 {
        if self.left.is_empty() {
            self.left.extend(SHOT_LEVELS);
        }
        self.left.swap_remove(rng.below(self.left.len()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waves_grow_and_no_pack_comes_before_its_time() {
        let count = |wave: u32| -> f32 {
            let of = |seed| packs(wave, 1, &mut Rng::new(seed)).into_iter().map(cost).sum::<f32>();
            (0..40).map(of).sum::<f32>() / 40.0
        };
        assert!(count(21) > 1.4 * count(1), "{} then {}", count(1), count(21));
        for seed in 0..40 {
            assert!(packs(1, 1, &mut Rng::new(seed)).iter().all(|p| matches!(p, Pack::Sprats(_))));
            assert!(!packs(3, 1, &mut Rng::new(seed)).contains(&Pack::Trio));
        }
    }

    #[test]
    fn one_wave_in_five_has_a_single_color() {
        for seed in 0..40 {
            let color = |p: Pack| match p {
                Pack::Same(c) | Pack::Sprats(c) | Pack::Guarded(c, _) | Pack::Toad(c) => c,
                _ => panic!("{p:?} has several"),
            };
            let all: Vec<f32> = packs(7, 1, &mut Rng::new(seed)).into_iter().map(color).collect();
            assert!(all.iter().all(|&c| c == all[0]), "{all:?}");
        }
    }

    #[test]
    fn they_never_go_as_fast_as_the_ship() {
        for wave in 1..200 {
            let speed = tempo(wave).pace * ENEMY_SPEED;
            assert!(speed < 0.85 * crate::tuning::UNIT_SPEED, "{speed} at wave {wave}");
        }
    }
}
