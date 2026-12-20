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

### V2: structures and damage (first version done, to tune by playing)

Structure types (user's decision):

| | Fixed | Mobile |
|---|---|---|
| **Breakable** | yes | yes |
| **Unbreakable** | yes (scenery) | no |

- The main split is breakable or not. Unbreakable structures are scenery:
  they reflect waves and block movement, nothing more.
- Fixed or mobile only says whether the position changes over time; a
  mobile structure behaves like a fixed one otherwise.

Damage (user's decision):

- Shots: low frequency fires wide and weaker; high frequency goes farther,
  aims more precisely and does more damage. A gameplay choice rather than
  realism: the beam strength will decrease with the wavelength instead of
  staying equal as in V1.
- A structure's surface splits an incoming wave: part is reflected, part
  absorbed. Only the absorbed part does damage.
- Each breakable structure has a color, from the same palette as the waves:
  it tells which frequencies it absorbs best. A blue structure is
  vulnerable to high frequencies, an orange one to low frequencies. The
  player reads a structure's color and picks the matching shot.
- Damage depends on the number of units firing (V3): several units on one
  target add up.
- Past its strength, a breakable structure breaks (its wall cells
  disappear). Visible feedback as damage builds.
- Test: sweep the frequencies and check that a structure takes the most
  damage in its own color's band.

Groundwork from the architecture review, before the damage itself:
absorption and damage in their own module, testable on a small field; a broken structure
stays in the list with a state (stable indices); no overlapping structures;
events in map coordinates; structures drawn over the grid (to shake and
change color); a single place where waves are emitted.

### V3: a squad on a larger map

- Several units, selected and moved with the mouse.
- Several unit types (user's decision; which ones is still open).
- A map larger than the screen: the view follows the player and the map
  scrolls around them (user's decision). The wave field covers the whole
  map, so its cost grows with the map's area: a map four screens large
  costs about four times as much (today 10% of a core for one screen).
  Options when it gets heavy: spread the solver over several cores, or
  simulate only a region around the player.
- Shots from several units interfere: firing together can focus energy or
  steer a beam (phased array: delayed sources in a row tilt the wavefront;
  the beam shots already rely on the same principle).

### V4: tower defense

- Enemies and structures arrive in waves, with different frequencies and
  strengths. Levels, score, difficulty that grows.

## Open questions (for the user to decide)

Raised by the V1 review; to settle before or during V2.

1. ~~Which frequency pays most?~~ Settled (see V2, damage): high
   frequencies are stronger, low frequencies wider, and each structure's
   color sets which frequencies hurt it.
2. **Point-blank shots dominate.** Near the source the beam is much
   stronger than far away, and it arrives at once. On the V2 map, from
   10 cells, one or two matching shots break a structure; from the middle
   of the map, 2 to 6; from the start, 10 to 70 (cover and the patrol get
   in the way). Walking to the middle takes about 7 s, so the map is
   cleared in about 15 s: nothing makes shooting from afar worth it yet.
   Forbidden zone near structures, structures that fight back (V4), or
   accept it?
3. **The burst stays where it was fired** while the player moves on. Keep
   it (a dropped charge) or make it follow the player?
4. **Beam shape, kept as is for now (user's decision).** The narrowest beam
   is about 22° (25 cells wide at the muzzle, 47 at 120 cells), not a
   straight line: narrower would need a finer grid. On screen, a 120° shot
   reads wider than its guide lines because faint waves are brightened.
   To revisit when more mechanics are in.

5. ~~Overlapping shots of different frequencies.~~ Settled (user's
   decision): accepted as a mechanic. A structure absorbs according to the
   blend of the waves reaching it, so a short and a long wave together can
   hurt a structure of a color in between that neither hurts alone.

6. **Balance points to settle by playing** (from the V2 review):
   - Firing 2 to 6 cells shorter than a structure's color does a little
     more damage than its exact color (short waves are stronger and
     narrower; the absorption band is ±6 cells around the color). Shift
     the band, or accept it.
   - Per second, color 10 breaks about 10 times faster than color 44 in
     the open (low frequencies are weaker and reload slower). Give
     low-frequency structures less strength (`with_strength`), or accept
     it.
   - With a single player, overlapping frequencies (question 5) never
     happen: the weapon is busy while a shot lasts. They will with
     several units (V3).

## How we work

| Role | Who | Does | Does not |
|---|---|---|---|
| Developer | main Claude Code session | Writes code and unit tests | Judge its own gameplay |
| Reviewer | `gameplay-reviewer` agent | Builds, tests, plays scripted scenarios, reviews code and UI from snapshots, reports | Edit the code |
| Game designer | `game-designer` agent | Proposes mechanics, structure types, balancing, level ideas | Decide or validate |
| Product owner | the user | Decides what goes in each version | |

Balancing (damage, strengths, speeds) is tuned by playing, in several
rounds, rather than fixed up front: tunable values are kept together and
easy to change.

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
