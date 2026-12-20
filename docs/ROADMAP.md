# Roadmap

A top-down 2D game where you destroy structures by making them resonate:
each shot is a wave burst, and its frequency decides what it breaks. The
wave physics (`crates/sim/src/wave.rs`) is the core of the gameplay, not a
decoration.

## Versions

### V1: one shooter (done)

- The player is a cross on a top-down map, moves with ZQSD / WASD / arrows,
  and cannot walk through walls.
- Fires a wave burst (3 oscillations, smooth envelope) at a chosen
  wavelength. Reloads while the burst is emitted.
- Three static structures on the right, not destructible yet.

### V2: resonance

- Each structure has its own natural frequency and strength.
- A structure is a damped oscillator driven by the wave field around it:
  it only builds up energy when the incoming frequency is close to its own.
  Past a threshold, it breaks (its wall cells disappear).
- Visible feedback: the structure shakes and changes color as stress builds.
- Test: sweep the frequencies and check that only the right band breaks a
  given structure.

### V3: a squad

- Several units, selected and moved with the mouse.
- Shots from several units interfere: firing together can focus energy or
  steer a beam (phased array, already shown in the playground).

### V4: tower defense

- Enemies and structures arrive in waves, with different frequencies and
  strengths. Levels, score, difficulty that grows.

## How we work

| Role | Who | Does | Does not |
|---|---|---|---|
| Developer | main Claude Code session | Writes code and unit tests | Judge its own gameplay |
| Reviewer | `gameplay-reviewer` agent | Builds, tests, plays scripted scenarios, reviews code and UI from snapshots, reports | Edit the code |
| Game designer | `game-designer` agent | Proposes mechanics, structure types, balancing, level ideas | Decide or validate |
| Product owner | the user | Decides what goes in each version | |

Loop for each version: the developer builds it, the reviewer checks it,
and the developer fixes the blocking issues. At the end of a version, the
designer proposes ideas for the next one, and the user picks.

## Testing

- **Rules and physics**: unit tests in `crates/sim` (`cargo test`). The
  simulation is deterministic, so every rule can be tested headless.
- **What the player sees**: `cargo run --release --bin snapshot -- OUT.png
  [--ticks N] [--wavelength L] [--no-fire] [--move DX,DY]` plays a scripted
  scenario without a window and writes a PNG plus the final state.
- **Feel**: the user plays the build; the reviewer can only judge from
  snapshots and numbers.
