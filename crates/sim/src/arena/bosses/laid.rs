// SPDX-License-Identifier: GPL-3.0-or-later
//! What is laid in the room of a boss before the fight: strips told in blocks, a pool, a hill, a glass.

use crate::arena::hush::{Hush, Hushed};
use crate::arena::storm::{Lead, Storm};
use crate::arena::{Arena, ForgottenKind, Glass, LeavesKind, Well};
use crate::boss::BossKind;
use crate::boss::kit::{Laid, Strip};
use crate::footprint::Footprint;
use crate::path_gen::BLOCK;
use crate::structure::{Rect, Structure, middle};
use crate::tuning::{SHOT_LEVELS, VIOLET};

/// The lock of the rods of a boss's room: it has no door.
const RODS: usize = usize::MAX - 1;

/// The cells of a disc in the middle of a room, and where its box starts.
fn round_in_the_middle(room: Rect, radius: f32) -> Option<(Footprint, (usize, usize))> {
    let (cx, cy) = middle(room);
    let (r, side) = (radius as usize, |v: f32| v as usize);
    let cells = (0..2 * r).flat_map(|y| (0..2 * r).map(move |x| (x, y)));
    let inside = |&(x, y): &(usize, usize)| (x as f32 + 0.5 - radius).hypot(y as f32 + 0.5 - radius) < radius;
    let on_the_map = |(x, y): (usize, usize)| (x + side(cx - radius), y + side(cy - radius));
    Footprint::from_cells(cells.filter(inside).map(on_the_map))
}

impl Arena {
    /// Lays it, once all else that stands in the room does: as told for one that faces down, turned
    /// about for one that faces up. They never face aside.
    pub(crate) fn lay_the_strips(&mut self, room: Rect, strips: &[Strip]) {
        if strips.is_empty() {
            return;
        }
        // One that never comes down is up there from the start: what stands under it has its place.
        if self.boss.as_ref().is_some_and(|b| matches!(b.kind, BossKind::Kit(r) if r.stays_aloft)) {
            (0..self.body_count()).for_each(|b| self.leave_the_ground(b));
            if let Some(lair) = self.lair.as_mut() {
                lair.structures.iter_mut().filter(|s| !s.is_away()).for_each(|s| s.lift(true));
            }
        }
        let (cx, cy) = middle(room);
        let block = |v: i32, middle: f32| (middle / BLOCK as f32).round() as i32 + v;
        let is_up = self.frame() < 0.0;
        let mut storm = Storm { room, ..Storm::default() };
        for s in strips {
            let about = |(x0, y0): (i32, i32), (x1, y1): (i32, i32)| ((-x1, -y1), (-x0, -y0));
            let (from, to) = if is_up { about(s.from, s.to) } else { (s.from, s.to) };
            let (x0, y0, x1, y1) = (block(from.0, cx), block(from.1, cy), block(to.0, cx), block(to.1, cy));
            let (x0, y0, x1, y1) = (x0 as usize, y0 as usize, x1 as usize, y1 as usize);
            let cells = (x0 * BLOCK, y0 * BLOCK, x1 * BLOCK, y1 * BLOCK);
            let mut lay = |lead| storm.leads.extend((y0..y1).flat_map(|y| (x0..x1).map(move |x| ((x, y), lead))));
            match s.laid {
                Laid::Dry => lay(Lead::Gutter { wet: false }),
                Laid::Wet => lay(Lead::Gutter { wet: true }),
                Laid::Wire => lay(Lead::Wire),
                Laid::Earth => lay(Lead::Earth),
                Laid::Post => {
                    self.stands_under_the_boss(Structure::scenery(cells));
                }
                Laid::Trunk => {
                    if self.stands_under_the_boss(Structure::scenery(cells)) {
                        self.forget_the_last(room, ForgottenKind::Trunk);
                    }
                }
                Laid::Log => {
                    let shape = Footprint::rect(cells.2 - cells.0, cells.3 - cells.1);
                    self.structures.push(Structure::ditch_shaped((cells.0, cells.1), shape));
                    self.forget_the_last(room, ForgottenKind::Log);
                }
                Laid::Brook => {
                    let shape = Footprint::rect(cells.2 - cells.0, cells.3 - cells.1);
                    self.structures.push(Structure::ditch_shaped((cells.0, cells.1), shape));
                }
                Laid::Loose(color) => self.plant(room, cells, color, LeavesKind::Loose),
                Laid::Clipped(color) => self.plant(room, cells, color, LeavesKind::Clipped),
                Laid::Tub(color) => self.plant(room, cells, color, LeavesKind::Tub),
                Laid::Dark => {
                    let (x0, y0, x1, y1) = room;
                    let (mx, my) = ((x0 + x1) / 2, (y0 + y1) / 2);
                    for at in [(x0, y0, mx, my), (mx, y0, x1, my), (x0, my, mx, y1), (mx, my, x1, y1)] {
                        let hush = Hushed::new(Hush { room, at, is_the_dark: true });
                        self.hushes.push(hush);
                    }
                    self.restore_the_hushes();
                }
                Laid::Hook => self.hang_a_new_lamp(room, middle(cells)),
                Laid::Well => self.wells.push((Well { at: middle(cells), color: VIOLET }, 0)),
                Laid::Rod => {
                    if self.stands_under_the_boss(Structure::trigger(cells, SHOT_LEVELS[1], RODS)) {
                        storm.rods.push(self.structures.len() - 1);
                    }
                }
                Laid::Horn(color) => {
                    let shape = Footprint::rect(cells.2 - cells.0, cells.3 - cells.1);
                    if self.stands_under_the_boss(Structure::ditch_shaped((cells.0, cells.1), shape)) {
                        storm.horns.push((self.structures.len() - 1, color));
                    }
                }
            }
        }
        self.pour_a_storm(&storm);
    }

    /// Digs a round pool in the middle of its room.
    pub(crate) fn dig_a_pool(&mut self, room: Rect, radius: f32) {
        if let Some((shape, at)) = round_in_the_middle(room, radius) {
            // Whoever bends over it is in nobody's way: waves go over it.
            self.structures.push(Structure::ditch_shaped(at, shape));
        }
    }

    /// Raises a round hill there: rock.
    pub(crate) fn raise_a_hill(&mut self, room: Rect, radius: f32) {
        if let Some((shape, at)) = round_in_the_middle(room, radius) {
            // Even where a leg of the boss lies on it, asleep: it gets off as it wakes.
            self.structures.push(Structure::scenery_shaped(at, shape));
            self.fill_cells(self.structures.len() - 1);
        }
    }

    /// Hangs a great glass across its room, that far from the middle, told for a boss that faces down.
    pub(crate) fn lay_the_glass(&mut self, room: Rect, y: f32) {
        let line = (self.in_its_frame((0.0, y)).1 / BLOCK as f32).round() * BLOCK as f32;
        let half = BLOCK / 2;
        let shape = Footprint::rect(room.2 - room.0, 2 * half);
        if self.stands_under_the_boss(Structure::mirror_shaped((room.0, line as usize - half), shape)) {
            self.hang_a_glass(Glass { room, line, lies: true });
        }
    }

    /// Puts something in its room, also where the boss is, if that is up in the air: whether it fits.
    fn stands_under_the_boss(&mut self, s: Structure) -> bool {
        let fits = !self.structures.iter().any(|o| !o.is_broken() && !o.is_aloft() && o.overlaps(&s));
        if fits {
            // Without a look at who is over it.
            self.structures.push(s);
            self.fill_cells(self.structures.len() - 1);
        }
        fits
    }
}
