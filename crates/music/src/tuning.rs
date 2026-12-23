// SPDX-License-Identifier: GPL-3.0-or-later
//! What to change by ear, in one place: how fast, how loud, from when on. The
//! sound of each instrument is in `synth.rs` (its `gain` first of all), the
//! rhythms of the enemies in `composer/enemies.rs`.

use crate::synth::LAYERS;

/// Beats a minute: in the menu, in the calm, once the ship is lost.
pub(crate) const MENU_TEMPO: f32 = 72.0;
pub(crate) const CALM_TEMPO: f32 = 84.0;
pub(crate) const LOST_TEMPO: f32 = 66.0;
/// What the enemies add to it when they press the most.
pub(crate) const ENEMIES_HURRY: f32 = 22.0;
/// In front of a boss, and what is added when it is almost beaten.
pub(crate) const BOSS_TEMPO: f32 = 100.0;
pub(crate) const BOSS_HURRY: f32 = 14.0;
/// The most the tempo changes from one bar to the next, as a ratio.
pub(crate) const TEMPO_CHANGE: f32 = 1.07;

/// The loudness of each layer, in the order of `Layer`: pad, melody, bass,
/// enemies, shots, boss, signals, accents.
pub(crate) const LEVELS: [f32; LAYERS] = [0.65, 1.3, 1.0, 0.92, 1.2, 0.95, 0.95, 1.1];
/// How much of each goes to the hall, and to the echo.
pub(crate) const TO_HALL: [f32; LAYERS] = [0.5, 0.55, 0.05, 0.12, 0.35, 0.28, 0.28, 0.5];
pub(crate) const TO_ECHO: [f32; LAYERS] = [0.0, 0.3, 0.0, 0.0, 0.28, 0.0, 0.0, 0.2];
/// Seconds a sound takes to die out in the hall, and what is left of an echo
/// each time it comes back.
pub(crate) const HALL_SECONDS: f32 = 2.8;
pub(crate) const ECHO_FEEDBACK: f32 = 0.36;
/// Everything, before the limiter.
pub(crate) const MASTER: f32 = 1.0;
/// Nothing goes over this, at full volume (1: the loudest a sound card can
/// play).
pub(crate) const CEILING: f32 = 0.8;

/// Seconds each layer takes to come, in the same order: the shots and signals
/// at once, the boss without startling anyone. The enemies take from the first
/// of `ENEMIES_COME`, for a few, to the second, for a crowd: only a crowd could
/// startle. And seconds they take to go, a boss left behind more slowly than
/// what a pause cuts.
pub(crate) const COMES: [f32; LAYERS] = [0.6, 0.6, 1.2, 0.0, 0.5, 3.5, 0.05, 0.3];
pub(crate) const ENEMIES_COME: (f32, f32) = (0.8, 5.0);
pub(crate) const GOES: f32 = 0.25;
pub(crate) const BOSS_GOES: f32 = 1.0;

/// Where the highs stop, in hertz: in the menu, in a game, paused, lost.
pub(crate) const MENU_VEIL: f32 = 5000.0;
pub(crate) const PLAY_VEIL: f32 = 9000.0;
pub(crate) const PAUSED_VEIL: f32 = 650.0;
pub(crate) const LOST_VEIL: f32 = 1100.0;

/// The enemies' pressure from which each of their five steps comes in, and
/// how far below it must fall for the step to go.
pub(crate) const ENEMY_STEPS: [f32; 5] = [0.05, 0.17, 0.4, 0.6, 0.8];
pub(crate) const ENEMY_STEP_BACK: f32 = 0.04;
/// How many of them can come in at a bar.
pub(crate) const ENEMY_STEPS_A_BAR: usize = 2;
/// The pressure from which the chords turn dark, and that under which they
/// clear up.
pub(crate) const DARK_FROM: f32 = 0.5;
pub(crate) const DARK_UNTIL: f32 = 0.35;

/// The share of the hull under which the heart is heard: the last point of five.
pub(crate) const HEART_FROM: f32 = 0.3;
/// Bars of bright calm after a boss.
pub(crate) const RELIEF_BARS: u32 = 12;
