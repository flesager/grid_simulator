# game

2D game in Rust, built on [macroquad](https://github.com/not-fl3/macroquad):
fire waves at the right frequency to make enemy structures resonate and
break. Also includes a 2D wave propagation playground (Tab).

## Run

```sh
cargo run --release
cargo test        # simulation tests
# Headless snapshot of a scripted scenario (PNG + final state):
cargo run --release --bin snapshot -- shot.png --ticks 300 --wavelength 16
```

Roadmap, roles and test strategy: [docs/ROADMAP.md](docs/ROADMAP.md).

## Game controls (version 1)

| Input | Action |
|---|---|
| ZQSD / WASD / arrows | Move |
| Mouse | Aim (the lines show the beam's width) |
| Space / left mouse | Fire a wave burst |
| Mouse wheel, + / - | Wavelength (frequency) |
| 1 – 4 | Wavelength presets: 10, 16, 24, 36 cells |
| P | Pause |
| R | Restart |
| Tab | Switch to the playground |

A burst is 3 oscillations under a smooth envelope, fired as a beam toward
the mouse. Low frequencies fan out wide (about 120° at 48 cells), high
frequencies go nearly straight (about 22° at 8 cells): that is diffraction,
the same source spreads long waves more. The weapon reloads while it emits,
so long wavelengths (low frequencies) fire more slowly.

Waves are colored by frequency, from blue (high) through gray to
red-orange (low), all at the same lightness so brightness only means
strength. That blue-to-orange axis stays readable with the common kinds of
color blindness (the color tests simulate them). The aim lines and the HUD
scale show the color of the selected wavelength.

The frequency at each cell is exact, by superposition: the wave equation is
linear, so a second field receives only a wavelength-dependent share of
each shot, and its ratio to the real field gives the wavelength passing
there, even where shots overlap (`crates/sim/src/spectrum.rs`). The
playground keeps its orange/blue colors by sign.

## Playground controls

| Input | Action |
|---|---|
| P / W / E | Tool: pulse / wall / emitter |
| Left mouse | Pulse: drop a pulse. Wall: draw. Emitter: place, select or drag |
| Right mouse | Erase wall / remove emitter |
| 0 – 4 | Scene: empty, double slit, two sources, parabolic reflector, phased array |
| Space | Pause / resume |
| N | Single step (while paused) |
| Up / Down | Selected emitter's wavelength |
| Del / Backspace | Delete selected emitter |
| Left / Right | Simulation speed |
| B | Toggle edges absorbing / reflective |
| C | Clear waves (keep walls and emitters) |
| X | Clear everything |
| Esc | Quit |

### Emitters

Each emitter has its own wavelength, phase and amplitude. Select one (emitter
tool, left click) to edit it in the side panel. New emitters copy the settings
of the selected one, so you can tune one emitter and then click out an array.
"Same freq for all" gives every emitter the selected one's wavelength. Emitters
interfere in a stable pattern only when they share a frequency.

## How it works

`crates/sim/src/wave.rs` solves the 2D wave equation `u_tt = c² ∇²u` with
explicit finite differences (leapfrog). Walls are cells pinned at `u = 0`,
which makes them perfect reflectors. Absorbing edges are a damping layer
("sponge") along the border that soaks up outgoing waves, ending on a border
that lets what is left pass out (Mur boundary). In the game, the sponge is a
hidden margin around the map, so the whole map behaves like open ground.

A shot is a beam: a line of sources across the aim, doubled by a second
line one cell behind that plays the same signal inverted and delayed by the
time the wave takes to cross that cell. Behind the shooter the two lines
cancel, ahead they add up.

## Layout

- `crates/sim`: simulation core (`wave.rs` solver, `arena.rs` game rules, `scenes.rs` playground presets). Pure logic, deterministic, no graphics dependencies.
- `crates/game`: frontend. Main loop, input, rendering.

## License

Code: [GPL-3.0-or-later](LICENSE).
