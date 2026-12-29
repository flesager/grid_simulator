// SPDX-License-Identifier: GPL-3.0-or-later
//! What one sees of the bosses of the Unseen Wood besides their bodies.

use crate::arena::Arena;
use crate::boss::kit::{Besides, HOLES_OF_MARMOTS, HOLES_OF_THE_MOLE};
use crate::structure::middle;

/// A point of the map, in cells.
type Spot = (f32, f32);

/// What one sees of a boss of the wood besides its bodies, on the map.
#[derive(Clone, Debug, PartialEq)]
pub enum WoodSight {
    /// Nobody called her: where she would be, the way her front is, and whether one is behind her.
    Hush { at: Spot, front: f32, is_behind: bool },
    /// Her signal: how many times, how many she made so far, how many came back, and whether her lamp is
    /// lit now.
    Signal { times: u32, made: u32, heard: u32, lit: bool },
    /// The pine: the way it falls, how far down it is, from 0 to 1, or none if it stands, and whether
    /// anybody heard it.
    Pine { way: f32, falls: Option<f32>, heard: bool },
    /// Its cries under way: where from, and how far each got.
    Cries(Vec<(Spot, f32)>),
    /// The holes of its tunnels; where it digs, if it is under the ground, and whether it bumped its nose.
    Ridge { holes: [Spot; 4], at: Option<Spot>, bumped: bool },
    /// The hill, its middle and how wide it is; the holes of those who live in the walls, and how near they are to throw something, if they are.
    Marmots { hill: (Spot, f32), holes: [Spot; 4], near: Option<f32> },
    /// A pine that was thrown, and lies there.
    PineOnTheGround(Spot),
    /// The dark it carries before it: where, and how far it goes.
    Dark { at: Spot, far: f32 },
}

impl Arena {
    /// What one sees of the boss besides its bodies, if it is one of the wood.
    pub fn wood_sight(&self) -> Option<WoodSight> {
        let boss = self.boss.as_ref()?;
        let (x, y) = middle(self.lair_room()?);
        let (wide, high) = self.size_of_the_lair();
        let on_the_map = |holes: [Spot; 4], by: Spot| holes.map(|(a, b)| (x + a * by.0, y + b * by.1));
        // There before the fight, and what is in the ground after it too.
        let holes = on_the_map(HOLES_OF_THE_MOLE, (1.0, 1.0));
        let of_marmots = on_the_map(HOLES_OF_MARMOTS, (0.5 * wide, 0.5 * high));
        let hill = ((x, y), boss.kind().hill().unwrap_or(0.0));
        let still = match boss.kind().name() {
            "THE STAR-NOSED MOLE" => Some(WoodSight::Ridge { holes, at: None, bumped: false }),
            "THE DAHU" => Some(WoodSight::Marmots { hill, holes: of_marmots, near: None }),
            "THE TREE THAT FELL" if !boss.is_beaten() => Some(WoodSight::Pine { way: 0.0, falls: None, heard: false }),
            _ => None,
        };
        let sight = match boss.besides(self.tick) {
            Some(Besides::Hush { gone: true, at, front }) => {
                let (dx, dy) = (self.player.x - at.0, self.player.y - at.1);
                WoodSight::Hush { at, front, is_behind: dx * front.cos() + dy * front.sin() < 0.0 }
            }
            Some(Besides::Signal(Some((times, made, heard, lit)))) => WoodSight::Signal { times, made, heard, lit },
            Some(Besides::Pine { way, falls, heard }) => WoodSight::Pine { way, falls, heard },
            Some(Besides::Cries(cries)) => WoodSight::Cries(cries.into_iter().flatten().collect()),
            Some(Besides::Ridge { at, bumped }) => WoodSight::Ridge { holes, at, bumped },
            Some(Besides::Marmots(near)) => WoodSight::Marmots { hill, holes: of_marmots, near },
            Some(Besides::PineOnTheGround(Some(at))) => WoodSight::PineOnTheGround(at),
            Some(Besides::Dark { at, far }) => WoodSight::Dark { at, far },
            _ => return still,
        };
        Some(sight)
    }
}
