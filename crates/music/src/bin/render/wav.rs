// SPDX-License-Identifier: GPL-3.0-or-later
//! Sound files: 16 bits, stereo, no compression.

use std::io::{BufWriter, Write};

pub fn write(path: &str, rate: u32, samples: &[[f32; 2]]) -> std::io::Result<()> {
    let mut out = BufWriter::new(std::fs::File::create(path)?);
    let size = u32::try_from(samples.len() * 4).map_err(std::io::Error::other)?;
    let mut header = Vec::from(*b"RIFF");
    header.extend((36 + size).to_le_bytes());
    header.extend(b"WAVEfmt ");
    header.extend(16u32.to_le_bytes());
    // Plain samples, two channels.
    header.extend([1u16, 2].map(u16::to_le_bytes).concat());
    header.extend([rate, rate * 4].map(u32::to_le_bytes).concat());
    // Bytes a frame, bits a sample.
    header.extend([4u16, 16].map(u16::to_le_bytes).concat());
    header.extend(b"data");
    header.extend(size.to_le_bytes());
    out.write_all(&header)?;
    for v in samples.iter().flatten() {
        out.write_all(&((v.clamp(-1.0, 1.0) * f32::from(i16::MAX)).round() as i16).to_le_bytes())?;
    }
    out.flush()
}
