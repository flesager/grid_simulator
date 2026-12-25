// SPDX-License-Identifier: GPL-3.0-or-later
//! Conches: one swallows shots, a pearl at a time, blue or red. The third one in, it shakes,
//! then throws out of its mouth, all at once, what the three make: each red pearl brings it a
//! color down, from blue to red. Two red ones and a blue one make yellow, that nothing else
//! does. A mistake is thrown away like the rest.

use super::{Arena, Events};
use crate::footprint::Side;
use crate::structure::Columns;
use crate::tuning::{CONCH_CHEWS, CONCH_GAIN, CONCH_PEARL, CONCH_RESTS, CONCH_SHAKES, SHOT_LEVELS, VAT_CHARGE, YELLOW};

/// How many pearls it holds before it throws.
pub const PEARLS: usize = 3;

/// A conch of the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Conch {
    /// What swallows, by number: it drinks as a vat does.
    pub body: usize,
    /// The side it throws from.
    pub mouth: Side,
}

/// How a conch is, as seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shell {
    /// It hears what is fired at it.
    Open,
    /// It chews, or rests after a throw: nothing goes in.
    Shut,
    /// It is about to throw this color: how near it is to it, from 0 to 1.
    Shakes { color: f32, near: f32 },
}

/// A conch in the arena.
#[derive(Clone, Debug)]
pub(super) struct Swallowing {
    conch: Conch,
    /// The color of each pearl, in the order they came.
    pearls: Vec<f32>,
    /// The tick it opens again at, or throws at once it is full.
    waits_until: u64,
}

impl Swallowing {
    pub(super) fn new(conch: Conch) -> Self {
        Self { conch, pearls: Vec::new(), waits_until: 0 }
    }
}

/// What pearls make: a color further for each red one.
fn made_of(pearls: &[f32]) -> f32 {
    let [blue, green, red] = SHOT_LEVELS;
    [blue, green, YELLOW, red][pearls.iter().filter(|&&p| p == red).count()]
}

impl Arena {
    /// The pearl that forms in a conch: its color, and how much of it is there, up to 1.
    pub fn forming_pearl(&self, conch: Conch) -> (f32, f32) {
        let [blue, red]: Columns = self.structures[conch.body].columns().unwrap_or_default();
        let [blue, red] = [blue * VAT_CHARGE[0], red * VAT_CHARGE[1]];
        (SHOT_LEVELS[if red > blue { 2 } else { 0 }], (blue.max(red) / CONCH_PEARL).min(1.0))
    }

    /// The conches, the pearls in each, and how each is.
    pub fn conches(&self) -> impl Iterator<Item = (Conch, &[f32], Shell)> + '_ {
        self.conches.iter().map(|c| {
            let left = c.waits_until.saturating_sub(self.tick);
            let shell = match left {
                _ if c.pearls.len() == PEARLS => {
                    Shell::Shakes { color: made_of(&c.pearls), near: 1.0 - left as f32 / CONCH_SHAKES as f32 }
                }
                0 => Shell::Open,
                _ => Shell::Shut,
            };
            (c.conch, &c.pearls[..], shell)
        })
    }

    pub(super) fn run_conches(&mut self, tick: u64, events: &mut Events) {
        for k in 0..self.conches.len() {
            let Conch { body, mouth } = self.conches[k].conch;
            if self.conches[k].pearls.len() == PEARLS {
                if tick >= self.conches[k].waits_until {
                    let color = made_of(&self.conches[k].pearls);
                    self.throw_out_of(body, mouth, color, CONCH_GAIN);
                    events.thrown.push(color);
                    self.conches[k].pearls.clear();
                    self.shut_the_conch(k, CONCH_RESTS);
                }
                continue;
            }
            let (pearl, formed) = self.forming_pearl(self.conches[k].conch);
            if formed >= 1.0 {
                self.conches[k].pearls.push(pearl);
                events.swallowed.push(pearl);
                let full = self.conches[k].pearls.len() == PEARLS;
                self.shut_the_conch(k, if full { CONCH_SHAKES } else { CONCH_CHEWS });
            }
        }
    }

    /// Nothing goes in for so many ticks.
    fn shut_the_conch(&mut self, k: usize, ticks: u32) {
        self.structures[self.conches[k].conch.body].empty_for(ticks);
        self.conches[k].waits_until = self.tick + ticks as u64;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::map::Map;
    use crate::structure::Structure;

    /// The ship before a conch that fills a hole in a wall; behind it, a trigger of this color.
    fn arena(color: f32) -> Arena {
        let all = vec![
            Structure::conch((200, 138, 224, 162), Side::Right),
            Structure::scenery((206, 0, 218, 138)),
            Structure::scenery((206, 162, 218, 300)),
            Structure::trigger((290, 138, 314, 162), color, 2),
            Structure::door((20, 20, 26, 44), 2),
        ];
        let mut map = Map::one_screen((120.0, 150.0), all);
        map.conches = vec![Conch { body: 0, mouth: Side::Right }];
        Arena::from_map(&map)
    }

    /// Presses these cannons one after the other, for a moment, at its rhythm: what it
    /// swallowed, what it threw, and whether the trigger went on.
    fn play(a: &mut Arena, presses: &[usize]) -> (Vec<f32>, Vec<f32>, bool) {
        let (mut swallowed, mut thrown, mut on) = (Vec::new(), Vec::new(), false);
        let mut step = |fire| {
            let events = a.step(Input { fire, aim: (1.0, 0.0), ..Input::default() });
            swallowed.extend(events.swallowed);
            thrown.extend(events.thrown);
            on |= !events.triggered.is_empty();
        };
        for &cannon in presses {
            let mut fire = [false; 2];
            fire[cannon] = true;
            (0..230).for_each(|t| step(if t < 10 { fire } else { [false; 2] }));
        }
        (0..700).for_each(|_| step([false; 2]));
        (swallowed, thrown, on)
    }

    #[test]
    fn it_throws_what_its_three_pearls_make() {
        let [blue, green, red] = SHOT_LEVELS;
        for (presses, color) in [([0, 0, 0], blue), ([0, 1, 0], green), ([1, 0, 1], YELLOW), ([1, 1, 1], red)] {
            let mut a = arena(color);
            let (swallowed, thrown, on) = play(&mut a, &presses);
            assert_eq!(swallowed, presses.map(|c| SHOT_LEVELS[2 * c]));
            assert_eq!(thrown, [color]);
            assert!(on, "{presses:?} light {color}");
            assert_eq!(a.conches().next().map(|(_, pearls, shell)| (pearls.len(), shell)), Some((0, Shell::Open)));
        }
    }

    #[test]
    fn nothing_else_lights_a_yellow_trigger_behind_it() {
        for presses in [[0, 0, 0], [0, 0, 1], [1, 1, 1]] {
            assert!(!play(&mut arena(YELLOW), &presses).2, "{presses:?}");
        }
    }

    /// In plain sight too: both cannons held pass by yellow, and leave it cold.
    #[test]
    fn no_cannon_lights_a_yellow_trigger() {
        for far in [40, 90, 150, 220] {
            for fire in [[true, true], [true, false], [false, true]] {
                let all = vec![Structure::trigger((100 + far, 138, 124 + far, 162), YELLOW, 2)];
                let mut a = Arena::from_map(&Map::one_screen((100.0, 150.0), all));
                let input = Input { fire, aim: (1.0, 0.0), ..Input::default() };
                let most = (0..900).map(|_| (drop(a.step(input)), a.structures()[0].charge()).1).fold(0.0, f32::max);
                assert!(most < 0.5, "{far} cells away, {fire:?}: {most}");
            }
        }
    }

    #[test]
    fn it_waits_for_its_third_pearl() {
        let mut a = arena(SHOT_LEVELS[0]);
        assert_eq!(play(&mut a, &[0, 0]).1, []);
        assert_eq!(a.conches().next().map(|(_, pearls, _)| pearls.len()), Some(2));
        assert_eq!(play(&mut a, &[0]).1, [SHOT_LEVELS[0]]);
    }
}
