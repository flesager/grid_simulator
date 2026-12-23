// SPDX-License-Identifier: GPL-3.0-or-later
//! The game's music, made as it is played: no recording, no file, notes and
//! sounds are computed from a seed and from what goes on in the game. Pure
//! logic: told of the moment (`Moment`) and of what happens (`Accent`), it
//! gives samples, and knows neither the game nor the sound card.
//!
//! Three things make it more intense, each in its own way: the player's shots
//! play notes, higher for shorter waves; the enemies bring in a beat, step by
//! step; a boss brings its own scale, theme and drum. See `composer`.
//!
//! The same seed told the same things at the same samples plays the same
//! music, to the bit. Once built, a `Music` allocates nothing, locks nothing
//! and waits for nothing: it can run in a sound card's callback.

mod composer;
mod effects;
mod harmony;
mod moment;
mod rng;
mod synth;
mod theme;
mod tuning;

pub use moment::{Accent, Boss, BossState, Color, Moment, Scene};
pub use synth::Layer;

use composer::{Composer, Cue, SLOTS_PER_ECHO, Score};
use effects::{Echo, Hall, Limiter, Stereo, Veil};
use synth::{BLOCK, Buses, LAYERS, Synth};
use tuning::{BOSS_GOES, CEILING, ECHO_FEEDBACK, GOES, HALL_SECONDS, LEVELS, MASTER, MENU_VEIL, TO_ECHO, TO_HALL};

/// Seconds the volume takes to follow what is asked.
const VOLUME_FOLLOWS: f32 = 0.05;

/// The music under way.
pub struct Music {
    rate: f32,
    composer: Composer,
    score: Score,
    synth: Synth,
    buses: Buses,
    hall: Hall,
    echo: Echo,
    veil: Veil,
    limiter: Limiter,
    /// Loudness of each layer: as it is, and as asked (see `set_layer`).
    levels: [f32; LAYERS],
    mix: [f32; LAYERS],
    volume: f32,
    volume_asked: f32,
    /// Frames until the next slot.
    until_slot: f64,
    /// The block being given out, and how far.
    block: Stereo,
    given: usize,
}

impl Music {
    /// Music drawn from `seed`, for a sound card that plays `rate` samples a
    /// second.
    pub fn new(seed: u64, rate: u32) -> Self {
        let rate = rate.clamp(8000, 384_000) as f32;
        Self {
            rate,
            composer: Composer::new(seed),
            score: Score::new(),
            synth: Synth::new(rate, seed),
            buses: [[[0.0; BLOCK]; 2]; LAYERS],
            hall: Hall::new(rate, HALL_SECONDS),
            echo: Echo::new(rate),
            veil: Veil::new(rate, MENU_VEIL),
            limiter: Limiter::new(rate, CEILING),
            levels: [0.0; LAYERS],
            mix: [1.0; LAYERS],
            // It comes up from silence.
            volume: 0.0,
            volume_asked: 1.0,
            until_slot: 0.0,
            block: [[0.0; BLOCK]; 2],
            given: BLOCK,
        }
    }

    /// How things stand from now on.
    pub fn hear(&mut self, moment: Moment) {
        if self.volume_asked == 0.0 {
            self.composer.start_over(moment);
            return;
        }
        self.composer.hear(moment);
    }

    /// Something just happened. Lost if nobody listens: it is not for later.
    pub fn accent(&mut self, accent: Accent) {
        if self.volume_asked > 0.0 {
            self.composer.accent(accent);
        }
    }

    /// How loud it plays, from 0 (it stops, and costs nothing) to 1.
    pub fn set_volume(&mut self, volume: f32) {
        self.volume_asked = if volume > 0.0 { volume.min(1.0) } else { 0.0 };
    }

    /// Turns a layer up or down (1: as composed), to listen to it alone or
    /// without it.
    pub fn set_layer(&mut self, layer: Layer, level: f32) {
        self.mix[layer as usize] = level.clamp(0.0, 4.0);
    }

    /// The next sample, left and right, within -1..1.
    pub fn next_frame(&mut self) -> [f32; 2] {
        if self.given == BLOCK {
            self.next_block();
            self.given = 0;
        }
        let k = self.given;
        self.given += 1;
        [self.block[0][k], self.block[1][k]]
    }

    fn next_block(&mut self) {
        let volume = self.volume;
        self.volume += (self.volume_asked - volume) * (BLOCK as f32 / (VOLUME_FOLLOWS * self.rate)).min(1.0);
        if self.volume_asked == 0.0 && self.volume < 1e-4 {
            if self.volume > 0.0 {
                self.fall_silent();
            }
            self.block = [[0.0; BLOCK]; 2];
            return;
        }
        while self.until_slot <= 0.0 {
            self.composer.play(&mut self.score);
            for cue in self.score.cues() {
                match cue {
                    Cue::Play(note) => self.synth.play(note),
                    Cue::LetGo(instrument) => self.synth.let_go(instrument),
                }
            }
            self.score.clear();
            self.until_slot += f64::from(self.composer.slot_seconds() * self.rate);
        }
        self.until_slot -= BLOCK as f64;

        self.buses = [[[0.0; BLOCK]; 2]; LAYERS];
        self.synth.render(&mut self.buses);
        self.mix_down(volume);
    }

    /// Nobody hears it any more: when the sound comes back, nothing of now
    /// must ring on.
    fn fall_silent(&mut self) {
        self.volume = 0.0;
        self.levels = [0.0; LAYERS];
        self.synth.clear();
        self.hall.clear();
        self.echo.clear();
        self.veil.clear();
        self.limiter.clear();
    }

    /// The layers, their hall and echo, down to the block to give out.
    fn mix_down(&mut self, volume: f32) {
        let [mut dry, mut to_hall, mut to_echo] = [[[0.0; BLOCK]; 2]; 3];
        let asked = self.composer.levels();
        for (n, bus) in self.buses.iter().enumerate() {
            let goal = asked[n] * self.mix[n] * LEVELS[n];
            let from = self.levels[n];
            let left_behind = n == Layer::Boss as usize && self.composer.in_play();
            let seconds = match (goal > from, left_behind) {
                (true, _) => self.composer.comes_in(n),
                (false, true) => BOSS_GOES,
                (false, false) => GOES,
            };
            let to = from + (goal - from) * (BLOCK as f32 / (seconds * self.rate)).min(1.0);
            self.levels[n] = if to < 1e-6 { 0.0 } else { to };
            let by = (self.levels[n] - from) / BLOCK as f32;
            for side in 0..2 {
                for k in 0..BLOCK {
                    let v = bus[side][k] * (from + by * k as f32);
                    dry[side][k] += v;
                    to_hall[side][k] += v * TO_HALL[n];
                    to_echo[side][k] += v * TO_ECHO[n];
                }
            }
        }
        let seconds = self.composer.slot_seconds() * SLOTS_PER_ECHO as f32;
        let mut echoes = [[0.0; BLOCK]; 2];
        self.echo.run(&to_echo, &mut echoes, seconds, ECHO_FEEDBACK);
        for side in 0..2 {
            for k in 0..BLOCK {
                dry[side][k] += echoes[side][k];
                to_hall[side][k] += 0.4 * echoes[side][k];
            }
        }
        self.hall.run(&to_hall, &mut dry);
        self.veil.run(&mut dry, self.composer.veil());
        for v in dry.iter_mut().flatten() {
            *v *= MASTER;
        }
        self.limiter.run(&mut dry);
        let by = (self.volume - volume) / BLOCK as f32;
        for side in &mut dry {
            for (k, v) in side.iter_mut().enumerate() {
                *v *= volume + by * k as f32;
            }
        }
        self.block = dry;
    }

    /// How much the limiter turns the sound down now (1: not at all): to
    /// check the balance.
    pub fn limited(&self) -> f32 {
        self.limiter.gain()
    }
}

#[cfg(test)]
mod tests;
