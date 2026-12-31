// SPDX-License-Identifier: GPL-3.0-or-later
//! What stands in the rock of a land, behind its walls: the houses of the village, whose windows
//! light up from a level to the next, the hearths of the forge. Small pictures, laid once as the
//! rock is painted (see `art/decor/make.py`).

use super::Theme;
use super::rock::Rock;
use macroquad::texture::Image;
use sim::rng::Rng;
use std::sync::OnceLock;

/// How many pixels of a picture a cell is.
const SCALE: f32 = 5.0;

/// A picture, and what of it is solid: the rest is glow and smoke.
pub(super) struct Fitting {
    picture: &'static [u8],
    /// Where its foot is in it, in cells.
    foot: (f32, f32),
    /// How far it stands to the left of its foot, to the right, and up.
    body: (f32, f32, f32),
    drawn: OnceLock<Image>,
}

macro_rules! fitting {
    ($name:expr, $foot:expr, $body:expr) => {
        Fitting {
            picture: include_bytes!(concat!("../../../../art/decor/", $name, ".png")),
            foot: $foot,
            body: $body,
            drawn: OnceLock::new(),
        }
    };
}

/// The same thing dark, half lit and lit: all stand in the same place.
macro_rules! fittings {
    ($name:literal, [$($state:literal),+], $foot:expr, $body:expr) => {
        [$(fitting!(concat!($name, $state), $foot, $body)),+]
    };
}

/// Each house, dark, with a window lit, then with all of them.
static HOUSES: [[Fitting; 3]; 4] = [
    fittings!("house-1", ["-dark", "-one", "-lit"], (16.0, 43.0), (15.0, 15.0, 28.0)),
    fittings!("house-2", ["-dark", "-one", "-lit"], (19.0, 53.0), (18.0, 18.0, 38.0)),
    fittings!("house-3", ["-dark", "-one", "-lit"], (14.5, 60.0), (13.5, 13.5, 45.0)),
    fittings!("house-4", ["-dark", "-one", "-lit"], (21.5, 49.0), (20.5, 20.5, 35.0)),
];
/// A street lamp, out then lit.
static STREET_LAMPS: [Fitting; 2] = fittings!("street", ["-dark", "-lit"], (15.0, 34.0), (4.0, 4.0, 26.0));
static FENCE: Fitting = fitting!("fence", (12.0, 8.0), (12.0, 12.0, 8.0));
static HEARTHS: [Fitting; 3] = [
    fitting!("hearth-1", (25.0, 78.0), (15.0, 15.0, 61.0)),
    fitting!("hearth-2", (22.0, 92.0), (13.0, 13.0, 76.0)),
    fitting!("hearth-3", (27.0, 66.0), (16.0, 34.0, 50.0)),
];
static ANVIL: Fitting = fitting!("anvil", (9.0, 10.0), (9.0, 7.0, 10.0));

/// How deep what stands in the rock is at least, in cells: behind the first course of stones.
const WALL: f32 = 8.0;

/// A box of the map, in cells: left, top, right, bottom.
pub(super) type Area = (f32, f32, f32, f32);

fn touch(a: &Area, b: &Area) -> bool {
    a.0 < b.2 && b.0 < a.2 && a.1 < b.3 && b.1 < a.3
}

/// One that stands somewhere.
#[derive(Clone, Copy)]
pub(super) struct Standing {
    pub(super) what: &'static Fitting,
    /// Where its foot is on the map.
    pub(super) at: (f32, f32),
}

impl Standing {
    /// What it fills.
    pub(super) fn body(&self) -> Area {
        let ((x, y), (left, right, up)) = (self.at, self.what.body);
        (x - left, y - up, x + right, y)
    }

    /// The whole picture.
    pub(super) fn bounds(&self) -> Area {
        let image = self.what.image();
        let (x, y) = (self.at.0 - self.what.foot.0, self.at.1 - self.what.foot.1);
        (x, y, x + image.width as f32 / SCALE, y + image.height as f32 / SCALE)
    }

    /// The color of `under` once this is over it.
    pub(super) fn over(&self, under: [f32; 3], (x, y): (f32, f32)) -> [f32; 3] {
        let image = self.what.image();
        let pixel = |v: f32, at: f32, foot: f32, size: u16| {
            let k = ((v - at + foot) * SCALE).floor();
            (k >= 0.0 && k < size as f32).then_some(k as usize)
        };
        let (i, j) =
            (pixel(x, self.at.0, self.what.foot.0, image.width), pixel(y, self.at.1, self.what.foot.1, image.height));
        let (Some(i), Some(j)) = (i, j) else { return under };
        let k = 4 * (j * image.width as usize + i);
        let [r, g, b, a] = [0, 1, 2, 3].map(|c| image.bytes[k + c] as f32);
        let share = a / 255.0;
        let color = [r, g, b];
        [0, 1, 2].map(|c| under[c] + (color[c] - under[c]) * share)
    }
}

impl Fitting {
    fn image(&self) -> &Image {
        self.drawn.get_or_init(|| Image::from_file_with_format(self.picture, None).expect("a picture of the game"))
    }
}

impl Rock {
    /// Puts in it all that stands behind the walls of its land.
    pub(super) fn furnish(&mut self, lights: f32, keep_off: &[Area]) {
        let mut rng = Rng::new(0x0dec1);
        match self.theme {
            Theme::Tale => self.build_the_village(lights, keep_off, &mut rng),
            Theme::Works => self.light_the_hearths(keep_off, &mut rng),
            Theme::Sea
            | Theme::North
            | Theme::City
            | Theme::Storm
            | Theme::Fair
            | Theme::Wood
            | Theme::Garden
            | Theme::Silence => {}
        }
    }

    /// Streets along the top of the rooms, houses here and there around, more of them lit as
    /// `lights` goes from 0 to 1. The same ones whatever it is.
    fn build_the_village(&mut self, lights: f32, keep_off: &[Area], rng: &mut Rng) {
        let lit = |rng: &mut Rng| {
            // Lit one after the other: a window, then all of them; the last ones at the last level.
            let late = 0.2 + 0.8 * rng.unit();
            if lights >= late { 2 } else { usize::from(lights >= late - 0.25 && lights > 0.0) }
        };
        for (street, apart) in [(true, 1.5), (false, 9.0)] {
            for at in self.places(3, WALL..44.0, rng) {
                if street && !self.is_over_a_room(at) {
                    continue;
                }
                let house = &HOUSES[rng.below(HOUSES.len())];
                let state = lit(rng);
                if self.stand(&house[state], at, apart, keep_off) && street {
                    let side = if rng.unit() < 0.5 { 1.0 } else { -1.0 };
                    let foot = (at.0 + side * 28.0, at.1);
                    match rng.below(3) {
                        0 => self.stand(&FENCE, foot, 1.0, keep_off),
                        _ => self.stand(&STREET_LAMPS[usize::from(state == 2)], foot, 1.0, keep_off),
                    };
                }
            }
        }
    }

    fn light_the_hearths(&mut self, keep_off: &[Area], rng: &mut Rng) {
        for (over, apart) in [(true, 34.0), (false, 60.0)] {
            for at in self.places(3, WALL..40.0, rng) {
                if over && !self.is_over_a_room(at) {
                    continue;
                }
                let hearth = &HEARTHS[rng.below(HEARTHS.len())];
                if self.stand(hearth, at, apart, keep_off) && over {
                    self.stand(&ANVIL, (at.0 - 27.0, at.1), 1.0, keep_off);
                }
            }
        }
    }

    /// Whether the wall of a room is right under this.
    fn is_over_a_room(&self, (x, y): (f32, f32)) -> bool {
        self.at(x, y) < WALL + 3.0 && self.at(x, y + WALL + 3.0) == 0.0
    }

    /// Puts that there if it holds behind the walls, and as far from all others: whether it did.
    fn stand(&mut self, what: &'static Fitting, at: (f32, f32), apart: f32, keep_off: &[Area]) -> bool {
        let new = Standing { what, at };
        let (x0, y0, x1, y1) = new.body();
        if x0 < 1.0 || y0 < 1.0 || x1 > self.width as f32 - 1.0 || y1 > self.height as f32 - 1.0 {
            return false;
        }
        // The rock is no nearer than that to any ground: points twice as far apart miss none.
        let steps = |from: f32, to: f32| (0..=8).map(move |k| from + (to - from) * k as f32 / 8.0);
        if steps(y0, y1).any(|y| steps(x0, x1).any(|x| self.at(x, y) < WALL)) {
            return false;
        }
        if keep_off.iter().any(|o| touch(o, &new.body())) {
            return false;
        }
        let near = (x0 - apart, y0 - apart, x1 + apart, y1 + apart);
        let is_near = |other: &Standing| touch(&other.body(), &near);
        if self.squares_of(near).any(|s| self.standing_in[s].iter().any(|&k| is_near(&self.standing[k]))) {
            return false;
        }
        for square in self.squares_of(new.bounds()) {
            self.standing_in[square].push(self.standing.len());
        }
        self.standing.push(new);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::super::rock::tests::room;
    use super::*;
    use crate::colors::Palette;

    fn all() -> impl Iterator<Item = (Theme, &'static Fitting)> {
        let village = HOUSES.iter().flatten().chain(&STREET_LAMPS).chain([&FENCE]).map(|f| (Theme::Tale, f));
        village.chain(HEARTHS.iter().chain([&ANVIL]).map(|f| (Theme::Works, f)))
    }

    #[test]
    fn what_is_solid_holds_in_its_picture() {
        for (_, what) in all() {
            let standing = Standing { what, at: (100.0, 100.0) };
            let (body, whole) = (standing.body(), standing.bounds());
            assert!(body.0 >= whole.0 && body.1 >= whole.1 && body.2 <= whole.2 && body.3 <= whole.3, "{body:?}");
        }
    }

    /// Behind the walls: nothing there is lighter than their edge, but for fires and windows,
    /// that are warm.
    #[test]
    fn only_what_burns_is_lighter_than_the_edge_of_the_rock() {
        for (theme, what) in all() {
            let edge: f32 = theme.edge(Palette::Classic).iter().sum();
            for pixel in what.image().bytes.chunks(4).filter(|p| p[3] > 200) {
                let [r, g, b] = [pixel[0], pixel[1], pixel[2]].map(f32::from);
                let is_warm = r >= g && g > b + 12.0;
                assert!(r + g + b <= edge + 6.0 || is_warm, "{pixel:?}");
            }
        }
    }

    #[test]
    fn what_stands_in_the_rock_is_behind_its_walls_and_apart() {
        for (theme, least) in [(Theme::Tale, 8), (Theme::Works, 2)] {
            let mut rock = Rock::new(
                (400, 300),
                |x, y| !((100..300).contains(&x) && (110..190).contains(&y)),
                theme,
                Palette::Classic,
            );
            rock.furnish(1.0, &[]);
            let bodies: Vec<Area> = rock.standing.iter().map(Standing::body).collect();
            assert!(bodies.len() >= least, "{theme:?}: {}", bodies.len());
            for (k, body) in bodies.iter().enumerate() {
                assert!(!touch(
                    body,
                    &(100.0 - WALL / 2.0, 110.0 - WALL / 2.0, 300.0 + WALL / 2.0, 190.0 + WALL / 2.0)
                ));
                assert!(bodies[..k].iter().all(|b| !touch(body, b)), "{theme:?}: {body:?}");
            }
        }
    }

    #[test]
    fn nothing_stands_over_what_is_set_in_the_walls() {
        let medal = (60.0, 0.0, 100.0, 120.0);
        let mut rock = room(Theme::Tale);
        rock.furnish(1.0, &[medal]);
        assert!(!rock.standing.is_empty() && rock.standing.iter().all(|s| !touch(&s.body(), &medal)));
    }

    /// The same village from a level to the next, but for its lights.
    #[test]
    fn the_village_lights_up_and_does_not_move() {
        let village = |lights: f32| {
            let mut rock = room(Theme::Tale);
            rock.furnish(lights, &[]);
            let places: Vec<(f32, f32)> = rock.standing.iter().map(|s| s.at).collect();
            let bright = |c: [u8; 4]| c[..3].iter().map(|&v| v as u32).sum::<u32>() > 560;
            let points = (0..240).flat_map(|y| (0..320).map(move |x| (x as f32 / 2.0, y as f32 / 2.0)));
            (places, points.filter(|&(x, y)| rock.color(x, y).is_some_and(bright)).count())
        };
        let (dark, half, lit) = (village(0.0), village(0.5), village(1.0));
        assert!(dark.0 == half.0 && half.0 == lit.0 && !lit.0.is_empty());
        assert!(dark.1 == 0 && half.1 < lit.1 && lit.1 > 0, "{} {} {}", dark.1, half.1, lit.1);
    }

    /// Glows too, laid on the rock.
    #[test]
    fn the_edge_stays_the_lightest_thing_but_for_what_burns() {
        for theme in Theme::ALL {
            let mut rock = room(theme);
            rock.furnish(1.0, &[]);
            let edge: f32 = theme.edge(Palette::Classic).iter().sum();
            for (x, y) in (0..240).flat_map(|y| (0..320).map(move |x| (x as f32 / 2.0, y as f32 / 2.0))) {
                let Some([r, g, b, _]) = rock.color(x, y).map(|c| c.map(f32::from)) else { continue };
                assert!(r + g + b <= edge + 1.0 || r >= g && g > b + 12.0, "{theme:?} at {x}, {y}: {r} {g} {b}");
            }
        }
    }
}
