// SPDX-License-Identifier: GPL-3.0-or-later
//! What to change by ear, but for what is played (`style.rs`) and how it sounds
//! (`sounds.rs`): when each thing comes in, how loud, what it goes through.

use crate::synth::LAYERS;

/// The most the tempo changes from one bar to the next, as a ratio.
pub(crate) const TEMPO_CHANGE: f32 = 1.03;

/// The loudness of each layer, in the order of `Layer`: pad, melody, bass,
/// pulse, enemies, shots, boss, signals, accents, touch.
pub(crate) const LEVELS: [f32; LAYERS] = [1.0, 1.0, 1.0, 1.0, 0.95, 2.2, 1.0, 1.0, 1.35, 1.5];
/// How much of each goes to the hall, and to the echo.
pub(crate) const TO_HALL: [f32; LAYERS] = [0.4, 0.3, 0.05, 0.1, 0.09, 0.18, 0.1, 0.3, 0.25, 0.0];
pub(crate) const TO_ECHO: [f32; LAYERS] = [0.0, 0.45, 0.0, 0.0, 0.03, 0.3, 0.0, 0.0, 0.4, 0.0];
/// How much each ducks under a kick, and for how many beats.
pub(crate) const DUCK: [f32; LAYERS] = [0.8, 0.4, 0.7, 0.0, 0.35, 0.2, 0.35, 0.0, 0.25, 0.0];
pub(crate) const DUCK_BEATS: f32 = 0.7;
/// Seconds a sound takes to die out in the hall; the sixteenths from an echo to
/// the next, and what is left of it each time.
pub(crate) const HALL_SECONDS: f32 = 1.6;
pub(crate) const ECHO_SIXTEENTHS: f32 = 3.0;
pub(crate) const ECHO_FEEDBACK: f32 = 0.45;
/// Saturation of the whole, 1 for hardly any.
pub(crate) const DRIVE: f32 = 1.3;
/// Nothing goes over this, at full volume (1: the loudest a sound card can
/// play).
pub(crate) const CEILING: f32 = 0.85;

/// Seconds each layer takes to come, in the order of `Layer`: at once, for
/// those that beat; notes have their own attack. And to go.
pub(crate) const COMES: [f32; LAYERS] = [0.4, 0.3, 0.02, 0.02, 0.0, 0.0, 0.03, 0.0, 0.0, 0.0];
pub(crate) const GOES: f32 = 0.2;
/// The same for a boss left behind.
pub(crate) const BOSS_GOES: f32 = 1.0;

/// Where the highs stop, in hertz: in the menu, in a game, paused, lost.
pub(crate) const MENU_VEIL: f32 = 7000.0;
pub(crate) const PLAY_VEIL: f32 = 18_000.0;
pub(crate) const PAUSED_VEIL: f32 = 420.0;
pub(crate) const LOST_VEIL: f32 = 900.0;

/// The enemies' pressure from which each of their steps comes in: any enemy,
/// one near, two, three, a crowd. And the share of it under which the pressure
/// must fall for the step to go.
pub(crate) const ENEMY_STEPS: [f32; crate::style::STEPS] = [0.02, 0.15, 0.3, 0.47, 0.68];
pub(crate) const ENEMY_STEP_BACK: f32 = 0.8;
/// The pressure from which the chords turn dark, and that under which they
/// clear up.
pub(crate) const DARK_FROM: f32 = 0.42;
pub(crate) const DARK_UNTIL: f32 = 0.25;

/// Shots that follow each other within so many seconds are held fire, and
/// play a sequence until one is this many times as late.
pub(crate) const HELD_WITHIN: f32 = 0.75;
pub(crate) const HELD_UNTIL: f32 = 1.5;

/// The share of the hull under which the heart is heard: the last point of five.
pub(crate) const HEART_FROM: f32 = 0.3;
/// Bars of bright calm after a boss.
pub(crate) const RELIEF_BARS: u32 = 16;

/// A blow taken muffles the music, this many octaves down from 60 kHz (which
/// nobody hears: 7 leave it 470 Hz), and it opens again within so many beats.
pub(crate) const CHOKE: (f32, f32) = (7.0, 2.5);
/// The same for a door.
pub(crate) const DOOR: (f32, f32) = (6.0, 4.0);
/// Slices the beat stutters by when the hull is hit, in thirty-seconds, and how
/// many times each comes back.
pub(crate) const STUTTER: (usize, usize) = (1, 4);
/// Under the last point of the hull the music loses its lows, up to this many
/// hertz: only the heart has some.
pub(crate) const THIN: f32 = 150.0;
/// As far as a bomb sucks the lows away, just before it goes off.
pub(crate) const SUCKED: f32 = 1100.0;
/// Seconds the music takes to stop when the ship is lost, like a tape.
pub(crate) const TAPE_STOPS: f32 = 1.0;

/// Things that break one after the other wait for their turn, a roll: at most
/// so many, and faster from the second number on.
pub(crate) const ROLL: usize = 6;
pub(crate) const ROLL_HURRIES: usize = 3;
/// How much softer each gesture makes the next ones, and what is left of that a
/// slot later: a crowd of them must not cover the beat.
pub(crate) const CROWDS: f32 = 0.5;
pub(crate) const CROWD_CLEARS: f32 = 0.94;
/// Bars the whole beat plays after a bomb, whatever is around.
pub(crate) const BOMB_BARS: usize = 2;
