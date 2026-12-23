// SPDX-License-Identifier: GPL-3.0-or-later
//! Pixel art kept as text, as `art/warning/draw.py` writes it: a letter for
//! each color, then images of the same size, one after the other.

use std::collections::BTreeMap;

/// The images of an animation, their pixels row by row, red, green, blue and
/// alpha.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub frames: Vec<Vec<u8>>,
}

impl Picture {
    /// The picture of the seizure warning: a player who did not read the sign.
    pub fn warning() -> Self {
        Self::from_text(include_str!("../../../art/warning/frames.txt")).expect("the game's own picture")
    }

    /// Reads such a text: `None` if an image is not of the size of the first, or
    /// a color is missing. `.` is see-through.
    pub fn from_text(text: &str) -> Option<Self> {
        let lines: Vec<&str> = text.lines().filter(|l| !l.starts_with(';')).collect();
        let mut blocks = lines.split(|l| l.is_empty()).filter(|b| !b.is_empty());
        let mut colors = BTreeMap::from([('.', [0; 4])]);
        for line in blocks.next()? {
            let (letter, rgb) = line.split_once(" = ")?;
            let rgb: Vec<u8> = rgb.split(' ').map(|v| v.parse().ok()).collect::<Option<_>>()?;
            let [r, g, b] = rgb[..] else { return None };
            colors.insert(letter.chars().next()?, [r, g, b, 255]);
        }
        let mut size = None;
        let mut frames = Vec::new();
        for block in blocks {
            let width = block[0].chars().count();
            if block.iter().any(|row| row.chars().count() != width)
                || *size.get_or_insert((width, block.len())) != (width, block.len())
            {
                return None;
            }
            let pixels = block.iter().flat_map(|row| row.chars()).map(|c| colors.get(&c).copied());
            frames.push(pixels.collect::<Option<Vec<_>>>()?.concat());
        }
        let (width, height) = size?;
        Some(Self { width, height, frames })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_warning_is_five_images_that_differ_and_never_flash() {
        let p = Picture::warning();
        assert_eq!(p.frames.len(), 5);
        assert!(p.frames.iter().all(|f| f.len() == p.width * p.height * 4));
        // Seen by those it warns: from one image to the next, few pixels change
        // much in brightness.
        let light = |p: &[u8]| 0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32;
        for k in 0..5 {
            let (a, b) = (&p.frames[k], &p.frames[(k + 1) % 5]);
            assert_ne!(a, b);
            let much = a.chunks(4).zip(b.chunks(4)).filter(|(a, b)| (light(a) - light(b)).abs() > 25.0).count();
            assert!(much * 25 < p.width * p.height, "{much} pixels flash after image {k}");
        }
    }

    #[test]
    fn a_text_that_makes_no_picture_is_refused() {
        assert!(Picture::from_text("a = 1 2 3\n\na.\n.a\n\n..\naa\n").is_some_and(|p| p.frames.len() == 2));
        for bad in ["", "a = 1 2\n\na\n", "a = 1 2 3\n\nab\n", "a = 1 2 3\n\naa\na\n", "a = 1 2 3\n\na\n\naa\n"] {
            assert_eq!(Picture::from_text(bad), None, "{bad:?}");
        }
    }
}
