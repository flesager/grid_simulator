// SPDX-License-Identifier: GPL-3.0-or-later
//! Those that sit on a perch and face the player whatever they do, their trigger on their
//! back. A bird: only mirrors see it. A shy lion: red frightens it, and it turns its back
//! for a moment; three times in a row, and it is used to it for a while. A hut: its legs
//! broken, it turns so slowly that one runs round to its door.

use super::Arena;
use super::vanes::{EVERY, Gusts, Kind, Turning, turn_to};
use crate::tuning::{HUT_LIMPS, LION_FEARS_NOTHING, LION_FLEES, LION_TURN, LION_USED_AFTER, PERCH_TURN, SHOT_LEVELS};
use std::f32::consts::PI;

/// How far round a lion a red wave is felt, in cells, and in how many places at least.
const EARS: usize = 34;
const FELT: usize = 5;

/// What a lion remembers: how many times it was frightened, and since when; until when
/// its back is turned, and until when it fears nothing.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Fright {
    times: u32,
    since: u64,
    flees_until: u64,
    brave_until: u64,
}

impl Arena {
    /// One on its perch acts for a tick: it faces the player, or turns its back to them.
    pub(super) fn run_a_perch(&mut self, Turning { mut vane, mut fright, .. }: Turning, tick: u64) -> Turning {
        if vane.kind == Kind::Lion && tick >= fright.flees_until && tick >= fright.brave_until {
            if tick > fright.since + LION_FEARS_NOTHING {
                fright.times = 0;
            }
            if tick.is_multiple_of(6) && self.feels_red(vane.at) {
                if fright.times == 0 {
                    fright.since = tick;
                }
                fright.times += 1;
                if fright.times > LION_USED_AFTER {
                    fright = Fright { brave_until: tick + LION_FEARS_NOTHING, ..Fright::default() };
                } else {
                    fright.flees_until = tick + LION_FLEES;
                }
            }
        }
        let flees = tick < fright.flees_until;
        if tick.is_multiple_of(EVERY) {
            let off = turn_to(vane, (self.player.x, self.player.y));
            let off = if flees { off - PI * if off < 0.0 { -1.0 } else { 1.0 } } else { off };
            let limps = matches!(vane.kind, Kind::Hut { legs } if self.lock(legs).all(|(_, on)| on));
            let turn = if flees {
                LION_TURN
            } else if limps {
                HUT_LIMPS
            } else {
                PERCH_TURN
            };
            let most = turn * EVERY as f32;
            self.turn_a_vane(&mut vane, off.clamp(-most, most));
        }
        let does = if flees {
            Gusts::Flees
        } else if tick < fright.brave_until {
            Gusts::Braves
        } else {
            Gusts::Turns
        };
        Turning { vane, does, until: None, fright }
    }

    /// Whether red waves are high enough round there, and not lost among shorter ones.
    fn feels_red(&self, (x, y): (f32, f32)) -> bool {
        let (x, y) = (x as usize, y as usize);
        let round = (x.saturating_sub(EARS), y.saturating_sub(EARS), x + EARS, y + EARS);
        let red = SHOT_LEVELS[2];
        let felt = self.stirred_in(round, 0.82 * red..=1.18 * red);
        felt >= FELT && 2 * self.stirred_in(round, 0.0..=0.75 * red) < felt
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::vanes::Vane;
    use crate::arena::{Input, UNIT_RADIUS};
    use crate::footprint::Footprint;
    use crate::map::Map;
    use crate::structure::{Rect, Structure};

    const ROOM: Rect = (20, 20, 400, 280);
    const AT: (f32, f32) = (240.0, 150.0);

    /// A blue lion in a room of rock, that looks left, to the ship.
    fn arena() -> Arena {
        let rock = |(x0, y0, x1, y1)| Structure::bedrock_shaped((x0, y0), Footprint::rect(x1 - x0, y1 - y0));
        let walls = [(0, 0, 420, 20), (0, 280, 420, 300), (0, 20, 20, 280), (400, 20, 420, 280)].map(rock);
        let parts = Vane::parts(AT, PI, SHOT_LEVELS[0], 0);
        let mut map = Map::one_screen((130.0, 150.0), walls.into_iter().chain(parts).collect());
        map.vanes = vec![Vane { at: AT, angle: PI, room: ROOM, fin: 4, tail: 5, kind: Kind::Lion }];
        Arena::from_map(&map)
    }

    fn fire(blue: bool, red: bool) -> Input {
        Input { fire: [blue, red], aim: (1.0, 0.0), ..Input::default() }
    }

    fn does(a: &Arena) -> Gusts {
        a.vanes().next().unwrap().1
    }

    #[test]
    fn blue_reaches_its_tail_only_after_red_frightened_it() {
        let mut a = arena();
        assert!((0..180 * 8).all(|_| a.step(fire(true, false)).triggered.is_empty()), "blue alone");
        assert_ne!(does(&a), Gusts::Flees);
        let mut a = arena();
        let both = (0..180 * 8).find(|_| !a.step(fire(true, true)).triggered.is_empty());
        println!("both held: {both:?}");
        let mut a = arena();
        let flees = (0..900).find(|_| (a.step(fire(false, true)), does(&a) == Gusts::Flees).1).expect("red does");
        let on = (0..LION_FLEES).find(|_| !a.step(fire(true, false)).triggered.is_empty());
        println!("frightened after {:.1} s, set {:?} s later", flees as f32 / 180.0, on.map(|t| t as f32 / 180.0));
        assert!(on.is_some());
    }

    /// Whoever runs round it at 50 cells sees its door, once its legs are broken.
    #[test]
    fn one_runs_round_a_hut_that_limps() {
        for limps in [false, true] {
            let mut a = arena();
            a.add_structure(Structure::trigger((30, 30, 54, 54), SHOT_LEVELS[0], 9));
            a.keepers.push((9, crate::map::Keeper::Trigger(6)));
            a.vanes[0].vane.kind = Kind::Hut { legs: 9 };
            if limps {
                a.light(6);
            }
            a.move_player_to((190.0, 150.0));
            let on = (0..180 * 20).find(|_| {
                let (dx, dy) = (AT.0 - a.player().x, AT.1 - a.player().y);
                let near = (dx.hypot(dy) - 50.0) / 20.0;
                let far = dx.hypot(dy);
                let move_dir = ((dy + near * dx) / far, (-dx + near * dy) / far);
                a.step(Input { move_dir, fire: [true, false], aim: (dx, dy), ..Input::default() }).triggered == [5]
            });
            println!("its legs broken: {limps}, its door after {:?} s", on.map(|t| t as f32 / 180.0));
            assert_eq!(on.is_some(), limps);
        }
    }

    #[test]
    fn it_gets_used_to_it() {
        let mut a = arena();
        let mut seen = Vec::new();
        for _ in 0..180 * 14 {
            a.step(fire(false, true));
            seen.push(does(&a));
        }
        // Three times, end to end or not, then no more for a while.
        let first = seen.iter().position(|&s| s == Gusts::Braves).expect("it gets used to it");
        let fled = seen.iter().filter(|&&s| s == Gusts::Flees).count() as u64;
        assert_eq!(fled, LION_USED_AFTER as u64 * LION_FLEES);
        assert!(seen[first..].iter().all(|&s| s == Gusts::Braves), "{first}");
        // Then, left alone, it fears red again.
        (0..LION_FEARS_NOTHING).for_each(|_| drop(a.step(Input::default())));
        assert!((0..900).any(|_| (a.step(fire(false, true)), does(&a) == Gusts::Flees).1));
        let p = *a.player();
        assert!((p.x - AT.0).hypot(p.y - AT.1) > UNIT_RADIUS);
    }
}
