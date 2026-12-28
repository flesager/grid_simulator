// SPDX-License-Identifier: GPL-3.0-or-later
//! What one sees of the bosses of the Fair besides their bodies.

use crate::arena::{Arena, Zone};
use crate::boss::kit::{Besides, frame_of_a_picture};
use crate::structure::middle;

/// A point of the map, in cells.
type Spot = (f32, f32);

/// What one sees of a boss of the Fair besides its bodies, on the map.
#[derive(Clone, Debug, PartialEq)]
pub enum FairSight {
    /// Knives that stand in the floor.
    Knives(Vec<Spot>),
    /// The frame it follows the ship with: from where to where, and half its width.
    Frame { from: Spot, to: Spot, half: f32 },
    /// A floor that turns: its middle, and how far it turned.
    Disc { at: Spot, turned: f32 },
    /// A pool: its middle; whether tears fall in it; whether his image is there; the one that got up
    /// from it, the way it faces, and whether it lowered its mirror.
    Pool { at: Spot, weeps: bool, image: bool, other: Option<(Spot, f32, bool)> },
}

impl Arena {
    /// What one sees of the boss besides its bodies, if it is one of the Fair.
    pub fn fair_sight(&self) -> Option<FairSight> {
        let boss = self.boss.as_ref()?;
        let room = self.lair_room()?;
        let Some(besides) = boss.besides(self.tick) else {
            // Before the fight, and after: what is laid there for good.
            let still = |b: usize| self.points(b).0;
            return match boss.kind {
                kind if kind.hole().is_some() => {
                    Some(FairSight::Pool { at: middle(room), weeps: false, image: false, other: None })
                }
                kind if !kind.brakes().is_empty() => Some(FairSight::Disc { at: still(0), turned: 0.0 }),
                _ => None,
            };
        };
        Some(match besides {
            Besides::Knives(knives) => FairSight::Knives(knives.into_iter().flatten().collect()),
            Besides::Frame(true) => {
                let Zone::Lane { from, to, half } = frame_of_a_picture(self) else { return None };
                FairSight::Frame { from, to, half }
            }
            Besides::Disc(turned) => FairSight::Disc { at: self.points(0).0, turned },
            Besides::Pool { weeps, image, lowers } => {
                let other = self.has_a_body(1).then(|| (self.points(1).0, self.front_of(1), lowers));
                FairSight::Pool { at: middle(room), weeps, image, other }
            }
            _ => return None,
        })
    }
}
