// SPDX-License-Identifier: GPL-3.0-or-later
//! Renders the music of a scripted game to a sound file, to listen to it
//! without playing; or measures it (`--check`), for those who cannot listen.

mod check;
mod filter;
mod rhythm;
mod story;
mod wav;

use std::process::ExitCode;

use music::{Layer, Music};
use story::Story;

const RATE: u32 = 48_000;

const USAGE: &str = "usage: render OUT.wav [--tour | --sounds] [--seed N] [--only LAYER] [--without LAYER]
       render --check [--apart] [--seed N]
    OUT.wav          the sound file to write: a scripted game, told in the terminal
    --tour           a longer game, with every color, every accent, two bosses
    --sounds         every event one after the other, then all together, then the bomb
    --seed N         another draw of the same music (default: 1)
    --only LAYER     that layer alone: pad, melody, bass, pulse, enemies, shots,
                     boss, signals, accents
    --without LAYER  all but that layer; or but the drums
    --check          no file: loudness, rhythm, tone, clicks and cost, situation by
                     situation; --apart: the loudness of each layer too";

struct Options {
    out: Option<String>,
    story: fn() -> Vec<story::Chapter>,
    seed: u64,
    layers: Vec<Layer>,
    drums: bool,
    apart: bool,
}

fn options(args: &[String]) -> Option<Options> {
    let mut o =
        Options { out: None, story: story::demo, seed: 1, layers: Layer::ALL.to_vec(), drums: true, apart: false };
    let mut check = false;
    let layer = |name: &String| Layer::ALL.into_iter().find(|l| format!("{l:?}").eq_ignore_ascii_case(name));
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--check" => check = true,
            "--apart" => o.apart = true,
            "--tour" => o.story = story::tour,
            "--sounds" => o.story = story::sounds,
            "--seed" => o.seed = args.next()?.parse().ok()?,
            "--only" => o.layers = vec![layer(args.next()?)?],
            "--without" => match args.next()? {
                name if name == "drums" => o.drums = false,
                name => {
                    let left_out = layer(name)?;
                    o.layers.retain(|&l| l != left_out);
                }
            },
            path if !path.starts_with('-') && o.out.is_none() => o.out = Some(path.to_owned()),
            _ => return None,
        }
    }
    (check != o.out.is_some()).then_some(o)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(options) = options(&args) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    let Some(out) = &options.out else {
        check::run(options.seed, options.apart);
        return ExitCode::SUCCESS;
    };
    let mut music = Music::new(options.seed, RATE);
    music.set_drums(options.drums);
    for layer in Layer::ALL {
        music.set_layer(layer, if options.layers.contains(&layer) { 1.0 } else { 0.0 });
    }
    let mut samples = Vec::new();
    for chapter in (options.story)() {
        let seconds = samples.len() / RATE as usize;
        println!("{}:{:02}  {}", seconds / 60, seconds % 60, chapter.title);
        Story::new(&chapter).play(&mut music, RATE, |_, frame| samples.push(frame));
    }
    if let Err(e) = wav::write(out, RATE, &samples) {
        eprintln!("render: {out}: {e}");
        return ExitCode::FAILURE;
    }
    println!("{out}: {} s", samples.len() / RATE as usize);
    ExitCode::SUCCESS
}
