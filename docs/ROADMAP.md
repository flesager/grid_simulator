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
- Shots are beams aimed with the mouse: about 120° wide at the lowest
  frequency (λ = 48), narrowing to about 22° at the highest (λ = 8). Lines
  from the player show the beam's width.
- Waves are colored by their local frequency (blue high, red-orange low),
  exact by superposition, with a palette that stays readable for
  color-blind players.
- Three static structures on the right, not destructible yet.
- The map is surrounded by a hidden absorbing margin, so waves leave it as
  if it were open ground (echo under ~10% at every wavelength) and the whole
  visible map is playable.

### V2: resonance

Structure types (user's decision):

| | Fixed | Mobile |
|---|---|---|
| **Breakable** | yes | yes |
| **Unbreakable** | yes (scenery) | no |

- The main split is breakable or not. Unbreakable structures are scenery:
  they reflect waves and block movement, nothing more.
- Fixed or mobile only says whether the position changes over time; a
  mobile structure behaves like a fixed one otherwise.

Resonance:

- Each breakable structure has its own natural frequency and strength.
- A structure is a damped oscillator driven by the wave field around it:
  it only builds up energy when the incoming frequency is close to its own.
  Past a threshold, it breaks (its wall cells disappear).
- Visible feedback: the structure shakes and changes color as stress builds.
- Test: sweep the frequencies and check that only the right band breaks a
  given structure.
- Still to decide: how damage is counted (open question 1).

Groundwork from the architecture review, before the resonance itself:
resonance in its own module, testable on a small field; a broken structure
stays in the list with a state (stable indices); no overlapping structures;
events in map coordinates; structures drawn over the grid (to shake and
change color); a single place where waves are emitted.

### V3: a squad

- Several units, selected and moved with the mouse.
- Shots from several units interfere: firing together can focus energy or
  steer a beam (phased array: delayed sources in a row tilt the wavefront;
  the beam shots already rely on the same principle).

### V4: tower defense

- Enemies and structures arrive in waves, with different frequencies and
  strengths. Levels, score, difficulty that grows.

## Open questions (for the user to decide)

Raised by the V1 review; to settle before or during V2.

1. **Which frequency pays most?** Since shots are beams with the same
   strength on their axis whatever the wavelength, a target in front gets
   about the same energy per second from any frequency, and λ = 48 covers
   120° instead of 22°: without resonance, the lowest frequency is simply
   the best shot. Up close it also hits about 2.3 times harder (near field).
   Resonance (V2) is meant to make the choice matter; decide how damage is
   counted (received energy, peak amplitude, energy near the structure's
   own frequency).
2. **Point-blank shots dominate.** Near the source the beam is much
   stronger than far away (on the axis: about 0.9 at 5 cells for λ = 48,
   0.4 for λ = 8, against about 0.28 at 120 cells for all), and it arrives
   at once. Forbidden zone near structures, structures that fight back, or
   accept it?
3. **The burst stays where it was fired** while the player moves on. Keep
   it (a dropped charge) or make it follow the player?
4. **Beam shape, kept as is for now (user's decision).** The narrowest beam
   is about 22° (25 cells wide at the muzzle, 47 at 120 cells), not a
   straight line: narrower would need a finer grid. On screen, a 120° shot
   reads wider than its guide lines because faint waves are brightened.
   To revisit when more mechanics are in.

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
  [--ticks N] [--wavelength L] [--fire-at T[:L[:DX:DY]],...] [--no-fire] [--move DX,DY]
  [--aim DX,DY]` plays a scripted
  scenario without a window and writes a PNG plus the final state.
- **Feel**: the user plays the build; the reviewer can only judge from
  snapshots and numbers.
