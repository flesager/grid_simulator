// SPDX-License-Identifier: GPL-3.0-or-later
//! The rock on the screen: painted square by square, as they come near, on a thread of
//! its own, then kept as textures. The game never waits for it.

use crate::view::Layout;
use game::colors::{Palette, palette};
use game::decor::Bedrock;
use game::play::Play;
use game::returns::{Returns, gray};
use macroquad::prelude::*;
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender, channel};

/// Side of a square, in cells.
const SIDE: usize = 100;
/// How many squares beyond the view are painted ahead, and kept.
const AHEAD: i64 = 1;
const KEPT: i64 = 2;
/// How many are handed to the graphics card in one frame, at most.
const A_FRAME: usize = 2;

type Square = (i64, i64);
/// A box of the map, in cells: left, top, right, bottom.
type Box = (usize, usize, usize, usize);

/// What the rock was laid for: anything else, and it is laid again.
#[derive(Clone, Copy, PartialEq)]
struct For {
    /// Changes with the level.
    map: (u64, u32),
    size: (usize, usize),
    palette: Palette,
}

/// A square asked for, at so many pixels a cell; what it last came as, whatever its
/// scale, until the new one comes.
struct Asked {
    scale: usize,
    texture: Option<Texture2D>,
    /// The same without its colors, where they have to come back.
    gray: Option<Texture2D>,
}

/// The rock of one level.
struct Painted {
    squares: HashMap<Square, Asked>,
    asks: Sender<(Square, usize)>,
    done: Receiver<(Square, usize, Vec<u8>)>,
}

#[derive(Default)]
pub struct Backdrop {
    /// What it was last laid for, and the rock: none on a map without any.
    painted: Option<(For, Option<Painted>)>,
}

impl Backdrop {
    /// Draws what of the rock is in view: first `plain`, given the boxes that are not
    /// painted yet, then all that is.
    pub fn draw(
        &mut self,
        layout: &Layout,
        (play, returns): (&Play, &Returns),
        map: (u64, u32),
        plain: impl FnOnce(&[Box]),
    ) {
        let arena = play.arena();
        let laid_for = For { map, size: (arena.width(), arena.height()), palette: palette() };
        if self.painted.as_ref().is_none_or(|p| p.0 != laid_for) {
            self.painted = Some((laid_for, Painted::start(play, laid_for.palette)));
        }
        let Some((_, Some(painted))) = self.painted.as_mut() else {
            // No rock, or no thread to paint it on.
            return plain(&[(0, 0, laid_for.size.0, laid_for.size.1)]);
        };
        painted.receive(returns.is_gray());
        // A whole number of pixels a cell, no fewer than the screen has.
        painted.ask(layout, (layout.cell.ceil() as usize).clamp(2, 5));

        let in_view = squares_in(layout, 0);
        let texture = |square| painted.squares.get(square).and_then(|s| s.texture.as_ref());
        let corner = |&(i, j): &Square| (i as usize * SIDE, j as usize * SIDE);
        let missing: Vec<Box> = in_view
            .iter()
            .filter(|square| texture(square).is_none())
            .map(corner)
            .map(|(x, y)| (x, y, x + SIDE, y + SIDE))
            .collect();
        if !missing.is_empty() {
            plain(&missing);
        }
        for square in &in_view {
            let Some(texture) = texture(square) else { continue };
            let (x, y) = corner(square);
            let at = layout.grid_to_screen((x as f32, y as f32));
            let side = SIDE as f32 * layout.cell;
            let whole = DrawTextureParams { dest_size: Some(vec2(side, side)), ..Default::default() };
            let gray = painted.squares.get(square).and_then(|s| s.gray.as_ref()).filter(|_| returns.is_gray());
            let Some(gray) = gray else {
                draw_texture_ex(texture, at.x, at.y, WHITE, whole);
                continue;
            };
            draw_texture_ex(gray, at.x, at.y, WHITE, whole);
            // Its colors, where a room was given back.
            for ((x0, y0, x1, y1), share) in returns.given_back(arena.tick()) {
                let (x0, y0) = (x0.max(x), y0.max(y));
                let (x1, y1) = (x1.min(x + SIDE), y1.min(y + SIDE));
                if x0 >= x1 || y0 >= y1 {
                    continue;
                }
                let scale = texture.width() / SIDE as f32;
                let part = Rect::new(
                    (x0 - x) as f32 * scale,
                    (y0 - y) as f32 * scale,
                    (x1 - x0) as f32 * scale,
                    (y1 - y0) as f32 * scale,
                );
                let at = layout.grid_to_screen((x0 as f32, y0 as f32));
                let size = vec2((x1 - x0) as f32 * layout.cell, (y1 - y0) as f32 * layout.cell);
                let part = DrawTextureParams { dest_size: Some(size), source: Some(part), ..Default::default() };
                draw_texture_ex(texture, at.x, at.y, Color::new(1.0, 1.0, 1.0, share), part);
            }
        }
    }
}

/// The squares of the map in view, and so many more all around.
fn squares_in(layout: &Layout, more: i64) -> Vec<Square> {
    let range = |from: f32, view: usize, size: usize| {
        let last = (size.div_ceil(SIDE) - 1) as i64;
        let (first, end) = (from as i64 / SIDE as i64, (from as i64 + view as i64 + 1) / SIDE as i64);
        (first - more).max(0)..=(end + more).min(last)
    };
    let across = range(layout.camera.0, layout.view.0, layout.map.0);
    let down = range(layout.camera.1, layout.view.1, layout.map.1);
    down.flat_map(|j| across.clone().map(move |i| (i, j))).collect()
}

impl Painted {
    /// Its painter on a thread of its own, that ends with it: none on a map without rock.
    fn start(play: &Play, palette: Palette) -> Option<Self> {
        let bedrock = Bedrock::of(play)?;
        let ((asks, asked), (gives, done)) = (channel::<(Square, usize)>(), channel());
        std::thread::Builder::new()
            .name("decor".to_owned())
            .spawn(move || {
                let rock = bedrock.paint(palette);
                for ((i, j), scale) in asked {
                    let image = rock.image((i as usize * SIDE, j as usize * SIDE), SIDE, scale);
                    if gives.send(((i, j), scale, image)).is_err() {
                        break;
                    }
                }
            })
            .inspect_err(|e| eprintln!("the rock stays plain, no thread to paint it: {e}"))
            .ok()?;
        Some(Self { squares: HashMap::new(), asks, done })
    }

    /// Takes in a few of the squares that are done, if they are still wanted.
    fn receive(&mut self, with_gray: bool) {
        for (square, scale, image) in self.done.try_iter().take(A_FRAME) {
            if let Some(asked) = self.squares.get_mut(&square).filter(|s| s.scale == scale) {
                let side = (SIDE * scale) as u16;
                let texture = Texture2D::from_rgba8(side, side, &image);
                texture.set_filter(FilterMode::Linear);
                asked.texture = Some(texture);
                asked.gray = with_gray.then(|| {
                    let dull: Vec<u8> = image.chunks_exact(4).flat_map(|c| gray([c[0], c[1], c[2], c[3]])).collect();
                    let texture = Texture2D::from_rgba8(side, side, &dull);
                    texture.set_filter(FilterMode::Linear);
                    texture
                });
            }
        }
    }

    /// Asks for the squares in view and those near it; forgets those far away.
    fn ask(&mut self, layout: &Layout, scale: usize) {
        // The nearest to the middle of the view first.
        let middle = |from: f32, view: usize| (from + view as f32 / 2.0) / SIDE as f32 - 0.5;
        let (x, y) = (middle(layout.camera.0, layout.view.0), middle(layout.camera.1, layout.view.1));
        let far = |&(i, j): &Square| (i as f32 - x).hypot(j as f32 - y);
        let mut wanted = squares_in(layout, AHEAD);
        wanted.sort_by(|a, b| far(a).total_cmp(&far(b)));
        for square in wanted {
            let known = self.squares.entry(square).or_insert(Asked { scale: 0, texture: None, gray: None });
            if known.scale != scale {
                known.scale = scale;
                // The painter ends after the game only, but if it failed: then the rock
                // stays plain.
                let _ = self.asks.send((square, scale));
            }
        }
        let kept = squares_in(layout, KEPT);
        self.squares.retain(|square, _| kept.contains(square));
    }
}
