// SPDX-License-Identifier: GPL-3.0-or-later
//! The game's music, made as it is played: no recording, no file, notes and
//! sounds are computed from a seed and from what goes on in the game. Pure
//! logic: told of the moment (`Moment`) and of what happens (`Accent`), it
//! gives samples, and knows neither the game nor the sound card.
//!
//! Three things make it more intense, each in its own way: the enemies bring in
//! the beat, step by step; the player's shots play a sequence over it, higher
//! for shorter waves; a boss brings its own scale, riff, theme and drums. See
//! `composer`. It is techno and acid: `style` says what is played, `sounds` how it
//! sounds.
//!
//! The same seed told the same things at the same samples plays the same
//! music, to the bit. Once built, a `Music` allocates nothing, locks nothing
//! and waits for nothing: it can run in a sound card's callback.

mod composer;
mod effects;
mod harmony;
mod moment;
mod pattern;
mod rng;
mod sounds;
mod style;
mod synth;
mod theme;
mod tuning;

pub use moment::{Accent, Boss, BossState, Color, Moment, Ringing, Scene};
pub use synth::Layer;

use composer::{BEAT, Composer, Cue, Score};
use effects::{Echo, Hall, Limiter, Stereo, Tape, Veil, WIDE_OPEN};
use synth::{BLOCK, Buses, Drum, Instrument, LAYERS, Note, Synth, soft};
use tuning::{
    BOSS_GOES, CEILING, DRIVE, DUCK, DUCK_BEATS, ECHO_FEEDBACK, ECHO_SIXTEENTHS, GOES, HALL_SECONDS, LEVELS, MENU_VEIL,
    TO_ECHO, TO_HALL,
};

/// Seconds the volume takes to follow what is asked.
const VOLUME_FOLLOWS: f32 = 0.05;
/// Seconds the music takes to hold its breath, and to find it again.
const BREATH: f32 = 0.002;
/// Blocks everything takes to duck under a kick: about 2 ms.
const DUCKS_IN: f32 = 3.0;

/// The music under way.
pub struct Music {
    rate: f32,
    composer: Composer,
    score: Score,
    synth: Synth,
    buses: Buses,
    hall: Hall,
    echo: Echo,
    /// What was just heard of the music, to stutter or stop.
    tape: Tape,
    /// Over the music alone, and over all of it.
    music_veil: Veil,
    veil: Veil,
    /// 0 while a bomb holds its breath.
    breath: f32,
    limiter: Limiter,
    /// Loudness of each layer: as it is, and as asked (see `set_layer`).
    levels: [f32; LAYERS],
    mix: [f32; LAYERS],
    volume: f32,
    volume_asked: f32,
    /// How far under the last kick the rest is, from 0 to 1; whether it still
    /// goes down, and where to.
    ducked: f32,
    ducks_to: Option<f32>,
    drums: bool,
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
            tape: Tape::new(rate),
            music_veil: Veil::new(rate, WIDE_OPEN.to),
            veil: Veil::new(rate, MENU_VEIL),
            breath: 1.0,
            limiter: Limiter::new(rate, CEILING),
            levels: [0.0; LAYERS],
            mix: [1.0; LAYERS],
            // It comes up from silence.
            volume: 0.0,
            volume_asked: 1.0,
            ducked: 0.0,
            ducks_to: None,
            drums: true,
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

    /// Something just happened: what must be felt at once is in the next block.
    /// Lost if nobody listens: it is not for later.
    pub fn accent(&mut self, accent: Accent) {
        if self.volume_asked > 0.0 {
            if self.composer.accent(accent, &mut self.score) {
                self.until_slot = 0.0;
            }
            self.perform();
        }
    }

    /// Plays what is written.
    fn perform(&mut self) {
        for cue in self.score.cues() {
            match cue {
                Cue::Play(note) => {
                    self.ducks_to = kick(&note).or(self.ducks_to);
                    if self.drums || !matches!(note.instrument, Instrument::Drum(_)) {
                        self.synth.play(note);
                    }
                }
                Cue::LetGo(instrument) => self.synth.let_go(instrument),
                Cue::Repeat { slots, times } => {
                    self.tape.again(slots as f32 * self.composer.even_slot_seconds(), times);
                }
                Cue::StopTape(seconds) => self.tape.stop(seconds),
            }
        }
        self.score.clear();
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

    /// Without its drums (or with them again), to listen to the rest.
    pub fn set_drums(&mut self, on: bool) {
        self.drums = on;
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
            self.perform();
            self.until_slot += f64::from(self.composer.slot_seconds() * self.rate);
        }
        self.until_slot -= BLOCK as f64;

        self.buses = [[[0.0; BLOCK]; 2]; LAYERS];
        let duck = self.duck();
        self.synth.render(&duck, &mut self.buses);
        self.mix_down(volume);
    }

    /// How loud the tones of each layer are over the next block, from its start
    /// to its end: under each kick they duck, then come back in time.
    fn duck(&mut self) -> [[f32; 2]; LAYERS] {
        let before = self.ducked;
        if let Some(to) = self.ducks_to {
            self.ducked = (before + to / DUCKS_IN).min(to.max(before));
            if self.ducked >= to {
                self.ducks_to = None;
            }
        } else {
            let seconds = DUCK_BEATS * self.composer.even_slot_seconds() * BEAT as f32;
            self.ducked = (before - BLOCK as f32 / (seconds * self.rate)).max(0.0);
        }
        // Smooth at both ends.
        let depth = |v: f32| v * v * (3.0 - 2.0 * v);
        DUCK.map(|most| [before, self.ducked].map(|v| 1.0 - most * depth(v)))
    }

    /// Nobody hears it any more: when the sound comes back, nothing of now
    /// must ring on.
    fn fall_silent(&mut self) {
        self.volume = 0.0;
        (self.ducked, self.ducks_to) = (0.0, None);
        self.levels = [0.0; LAYERS];
        self.synth.clear();
        self.hall.clear();
        self.echo.clear();
        self.tape.clear();
        self.music_veil.clear();
        self.veil.clear();
        self.breath = 1.0;
        self.limiter.clear();
    }

    /// The layers, their hall and echo, down to the block to give out.
    fn mix_down(&mut self, volume: f32) {
        // The music, and what happens in it.
        let [mut dry, mut events, mut to_hall, mut to_echo] = [[[0.0; BLOCK]; 2]; 4];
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
            let is_event = [Layer::Signals, Layer::Accents, Layer::Touch].iter().any(|&l| l as usize == n);
            let to = if is_event { &mut events } else { &mut dry };
            for side in 0..2 {
                for k in 0..BLOCK {
                    let v = bus[side][k] * (from + by * k as f32);
                    to[side][k] += v;
                    to_hall[side][k] += v * TO_HALL[n];
                    to_echo[side][k] += v * TO_ECHO[n];
                }
            }
        }
        self.tape.run(&mut dry);
        self.music_veil.run(&mut dry, self.composer.music_veil());
        for (v, event) in dry.iter_mut().flatten().zip(events.iter().flatten()) {
            *v += event;
        }
        let seconds = self.composer.even_slot_seconds() * 2.0 * ECHO_SIXTEENTHS;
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
        let (breath, goal) = (self.breath, if self.composer.holds_its_breath() { 0.0 } else { 1.0 });
        self.breath += (goal - breath) * (BLOCK as f32 / (BREATH * self.rate)).min(1.0);
        let by = (self.breath - breath) / BLOCK as f32;
        for side in &mut dry {
            for (k, v) in side.iter_mut().enumerate() {
                *v = soft(*v * DRIVE) / DRIVE * (breath + by * k as f32);
            }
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

    /// Beats a minute, now: to check the rhythm.
    pub fn tempo(&self) -> f32 {
        self.composer.tempo()
    }

    /// How much the limiter turns the sound down now (1: not at all): to
    /// check the balance.
    pub fn limited(&self) -> f32 {
        self.limiter.gain()
    }
}

/// How hard a note is a kick, if it is one.
fn kick(note: &Note) -> Option<f32> {
    matches!(note.instrument, Instrument::Drum(Drum::Kick | Drum::Thump)).then_some(note.velocity)
}

#[cfg(test)]
mod tests;
