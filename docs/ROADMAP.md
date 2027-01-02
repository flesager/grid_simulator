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
- Waves are colored by their local frequency, exact by superposition.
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

### Since V2: three levels, classic colors (user's decisions)

- Three frequency levels instead of a continuous range: high (λ 10, blue),
  middle (λ 24, green), low (λ 44, red). The wheel steps between them, keys
  1 to 3 pick one. Structures use the same three colors. (Since replaced
  by one mouse button per level, see below.)
- Classic colors by default. The color-blind palette is kept for an option
  in the settings, later.
- Later: small variations on the lights, maybe assembling lights.

### Since V2: a scrolling map (user's decisions)

- The map is data (size, start, structures) and can be larger than the
  screen; the game map is now two screens by two. The view follows the
  player.
- Waves do not go everywhere: they only live around the view, fading out
  in a ramp past its edges, so they never travel much more than two
  screens across; cells beyond are not computed, so the cost does not
  grow with the map. A structure far off is only hit once you get closer.
- The wave solver runs on several threads: 4 by default (8 for a while), at
  most one per core, or the number given by the GAME_THREADS environment
  variable. Results are the same whatever the number of threads. With the
  window, a tick of the game map costs about 0.2 ms on 4 threads (0.4 ms on
  one), about 4% of the time available at 180 ticks a second, and no more on
  a map of 8 by 8 screens. Memory grew with the map, until the dynamic map
  (see "Adventure mode").
- Maps are checked: an invalid one is refused with a readable error
  (`Map::check`), ready for hand-drawn or generated maps.

### Since V2: structure shapes and a hand-drawn map (user's decisions)

- Structures can have any shape: a set of cells (`Footprint`), not only a
  rectangle. Their absorbing skin follows the shape, into its hollows.
- Maps are drawn as text files (`maps/`, format in `map_text.rs`): one
  character per block of 8 by 8 cells. The game's map, `maps/first.map`,
  is two screens by two, with a wall cut by a gap, rocks, a diagonal of
  blocks, and structures shaped as an L, a U, a ring, a C, a T. The game
  and the snapshot tool can load any map file; a mistake in it is
  reported with its line.
- The player moves faster: 0.35 cells per tick (was 0.15), about 5 s to
  cross a screen, still below the wave speed (`UNIT_SPEED`).
- Later, maybe: random map generation (a generator can write map text,
  which can be saved and replayed).
- Noted by the reviews, to settle by playing or later:
  - the ring's hole is sealed, so it plays as a solid block;
  - the strength bar sits over the shape's box, so on interlocking shapes
    it can land on the other one; the dark outline barely shows on the
    background;
  - `apply_skins` is serial; with many breakable structures on screen
    (V4) a dense scratch grid would halve its cost.
- Noted by the reviews, to do later:
  - the three levels as a rule of the simulation: the ship's two cannons
    are now fixed in it (blue and red, green their blend); other units
    (V3) and enemies (V4) will need their own cannon sets;
  - green looks brighter than blue and red at the same strength;
  - structure errors (color, strength out of range) reported by
    `Map::check` instead of a panic (map errors now name structures by
    number; a text map can only give valid colors).

### Since V2: one button per level, a gliding view (user's decisions)

- Firing: the left mouse button fires the high level (blue), the right
  one the low level (red), the middle button (a click of the wheel) or
  both side buttons together the middle level (green); keys 1 to 3 too.
  The wheel no longer selects a level. Both buttons count as pressed
  together within 60 ms (`CHORD_WINDOW`), so a side button's shot leaves
  that much later; a click released sooner fires at once. All input
  (move, aim, fire, pause, restart, quit) goes through
  `crates/game/src/controls.rs` as `Commands`, which gamepads
  go through too (user's request, 2026-12-31: `game::pad`, `pads.rs`); aim is a
  screen point, or a direction for a stick. The aim guide and the
  HUD show the level fired last.
- A structure's strength grows with its area (`STRENGTH_AREA`: a
  structure of three map characters has the reference strength). Size
  now counts, but less than color: measured on maps/first.map, from 80
  cells, a 4-character target takes 3 to 5 matching shots, the U (7
  characters) 4 to 5, the ring (8) 7 to 8; up close (18 to 28 cells), 1
  to 5. A
  red target takes longest (its reload is 4 times a blue one's): the ring
  about 10 s from 80 cells, a blue target about 2 s. To tune by playing:
  strength could grow faster than area.
- Faster: the player moves at 0.45 cells per tick (4 s to cross a
  screen), just below the wave speed (0.5); patrols at 0.15. Next for the
  player: inertia (user's decision, soon), which will also settle how
  fast the cross may go.
- Arrows at the edge of the view point from the player to the targets
  out of view, in their color. Two targets in the same direction share
  one place on the edge (their arrows overlap).
- The view glides: it follows the player continuously, not cell by cell
  (`map::camera`; the waves still live around the view rounded to cells).

### Since V2: a ship with two cannons (user's decisions)

- The player is a ship with two cannons, left and right of its aim
  (`CANNON_MOUNTS`): the left one fires blue (λ 10), the right one red
  (λ 44) (`CANNON_WAVELENGTHS`). Each reloads on its own. A button fires
  its cannon at once (no more 60 ms wait), and a held button fires again
  as soon as the cannon has reloaded: continuous fire.
- Green is the sum of the two: both buttons (or the middle one, or key 2)
  hold both triggers, and where the blue and red waves overlap, a
  structure absorbs their blend (`Spectrum`). Measured from about 120
  cells, holding for 10 s, damage per unit of strength:

  | Target | Its own cannon | Both cannons |
  |---|---|---|
  | blue | 13.9 | 14.7 |
  | green | (no green cannon; one old green shot every reload: 6.0) | 11.9 |
  | red | 1.7 | 0.1 |

  So both cannons break green targets well; they do not hurt blue ones
  more than blue alone, and they ruin red (the blue waves pull the blend
  away from red). Red is weak: 8 times slower than blue on its own color
  (its reload is 4 times longer, its waves weaker). To tune by playing.
- The ship is drawn as a hull pointing where it aims, each barrel filling
  with its color as it reloads; the beam edges of the cannons firing are
  shown (of both while none fires). Where each cannon sits is set once,
  in the simulation (`CANNON_MOUNTS`), and the drawing follows it.
- Balance questions from the review, for the user (to settle by
  playing):
  - Holding both is never worse than the left button alone, even on blue
    targets (1 to 6% better), so the only rule left is "red: right button
    only, anything else: both". Should firing both cost something (for
    example a longer reload, or weaker shots, while both fire)?
  - Red is the weak color: 3 times slower than blue on the map, 8 times in
    the open. Stronger red shots would also make green (both) stronger,
    since the blend counts both cannons' energy; giving red structures
    less strength would not. Green, with both, is now the fastest color.
  - Holding both on a red target ruins it (the ring never breaks), and the
    screen does not say why. A hint, or accept it as something to learn?
- The chord window, the middle level as a shot of its own, and the level
  "fired last" are gone.

### Since V2: a first version of the game in waves (user's decisions)

A first draft of everything at once, for the user to play and test before
tuning. All values are in `tuning.rs`.

- Red fires faster: a cannon reloads in whole periods of its wave
  (`CANNON_RELOAD_PERIODS`: blue 3, red 2), so red fires 1.5 times as
  often; its bursts then overlap in phase. Red blocks are weaker
  (`LEVEL_STRENGTH`: half). Holding both on a red target still ruins it:
  left for the player to learn (user's decision).
- The ship has inertia (`UNIT_INERTIA`, a sixth of a second) and a higher
  top speed, 0.6 cells per tick, at first faster than the waves (0.5):
  flying on, it could overtake its own shots (since then, the waves move
  1 cell per tick: see below).
- Random maps (`map_gen.rs`), 4 by 4 screens, a new one each game: rocks
  of random shapes on an 8-cell grid, walls, and mirrors (thin plates at
  any angle, pale cyan: scenery that bounces shots around). No enemies on
  the map: they come in waves. Text maps can have mirrors too (`m`).
- The game in waves (`waves.rs`): the goal is the highest wave. Wave n
  brings 2 + n small ships, n/2 shielded ships and, from wave 2, (n+1)/3
  generators, at random places about 260 cells from the ship, of random
  colors; tougher (+15% per wave) and faster (+0.02 per wave) as the
  waves go on. The next wave comes 3 s after the last enemy breaks.
- Enemies:
  - small ships (7 cells across) head for the ship, going round what is in
    their way (they follow a wall until the way is clear); ramming the
    ship, they break and take a point off its hull (5 points; at 0, game
    over, R plays a new map);
  - shielded ships move 150 ticks, then stop 150 ticks behind a shield: no
    damage while it is up;
  - generators (fixed, 16 cells) send out a small ship of their color every
    5 s, at most 3 alive.
- A breaking enemy sends out a wave all around, of its own color
  (`DEATH_BURST_AMPLITUDE`, weaker for long waves). Damage it does to a
  small ship of its color, by distance (15, 25, 40, 60, 80 cells): blue
  13, 9, 6, 4, 3%; green 29, 20, 13, 9, 7%; red 55, 36, 25, 17, 13%. At
  first (3 times stronger) a red one broke every red ship within 80
  cells.
- Enemies find their way to the ship with a distance field on a 6-cell
  grid, grown from the ship round the scenery (`arena/flow.rs`): they go
  round rocks, out of hollows and past mirrors. Over 30 random maps, no
  enemy of the first wave stays stuck (7 games out of 30 had one before).
  Enemies appear at three quarters of `SPAWN_DISTANCE` at least, even
  with the ship in a corner.
  The field is grown again at most every 20 ticks, when the ship changes
  blocks or an obstacle changes, up to 110 blocks from the ship; a growth
  costs about 0.6 ms on a field, and a tick 0.26 ms on average with the ship moving among enemies (4x4
  and 8x8 maps, 4 threads). On a map too small to appear that far,
  enemies appear anywhere at least 100 cells away.
- Each game prints its seed (terminal, game-over screen); the snapshot
  tool replays it with `--generate SEED`.
- Performance: a wave game on a 4x4 map costs about 0.3 ms per tick on 4
  threads (6% of the time available).
- To look at when playing: whether the ship is too fast to aim, whether
  enemies are too fragile (one shot breaks a small ship), the spawn
  distance, the hull, and the inertia.

### Since V2: a welcome menu, settings, a lighter aim (user's decisions)

- A welcome menu (Play, Settings, Quit; with a game under way, Continue
  and New game); Esc in a game goes back to it, the game paused (a pause
  set with P is kept).
- The map's cells are a whole number of pixels (4 at 1280x800). The
  waves are computed and drawn per cell (320 by 200 cells in view), not
  per pixel; what is drawn over them (ship, structures, overlay) is drawn
  per pixel.
- A classic overlay over the map instead of the HUD's band (user's
  request): the hull as small ships top left (an outline per point lost),
  the wave, the best wave and the enemies left top right, PAUSED with the
  keys and colors under the ship when paused, the frame rate with F3. It
  grows with the window's cells. Target arrows stay below its top lines.
- Settings: window size (1280x800 to 2560x1440), full screen, and the
  colors (classic, or the color-blind friendly palette kept since V1),
  saved in `~/.config/grid_simulator/settings.txt`
  (`%APPDATA%\grid_simulator\settings.txt` on Windows).
- The aim cones are gone: a light dashed trace from the ship's nose shows
  where it fires.
- Keys (user's request): each action (moving, the three ways to fire,
  pause, restart) has its keys, to choose in Settings, Keys. A key does
  one thing: given to another action, it leaves the first, and if that
  one is left with none, the two swap, so every action keeps a key.
  "Default keys" goes back to ZQSD/WASD/arrows, 1 2 3, P, R. Esc stays
  the menu's, the mouse buttons fire, and the menus' own keys are fixed.
- Asked: shots taking the ship's speed. A shot cannot have its own
  speed: the waves' speed belongs to the medium, like sound (a plane's
  noise does not go faster because the plane does), and a source carried
  along by the ship changes the shot's color (like an ambulance's siren),
  so it was tried and dropped. Instead (user's decision, "the game must be
  nervous"): faster waves for all, two solver steps a tick
  (`WAVE_STEPS_PER_TICK`), so 1 cell per tick, faster than the ship
  (0.6), which never overtakes its shots any more. Bursts and reloads, set
  in periods of the waves, take half as many ticks: each cannon fires
  twice as often, and a shot does the same damage, so the damage per
  second doubles (to retune by playing: strengths, `DAMAGE_PER_ENERGY`).
  Cost: a tick goes from about 0.26 to 0.44 ms on 4 threads (8% of the
  time available), the same on 8 by 8 screens; results are the same
  whatever the number of threads.

### Since V2: a finer grid (user's decision)

- A screen is 480 by 300 cells instead of 320 by 200: every length and
  speed was multiplied by 1.5 (wavelengths 15, 36, 66; ship 0.9 cells a
  tick; enemies, shapes, maps, text maps at 12 cells a character), and
  rates per solver step lowered to do the same over the same stretch of
  screen (d → 1 − (1 − d)^(2/3)). The waves still move 0.5 cells a step,
  now three steps a tick (1.5 cells a tick). The beam calibration, in
  wavelengths, was scaled too, and the measured beams still match it. The
  grid is drawn smoothly between cells (no more whole-pixel cells).
- Cost: about 1.4 ms a tick on 4 threads, 1.1 on 8 (with peaks at 2.4 to
  4.4 ms when the enemies' way is worked out again), out of 5.6 ms. The
  solver now uses up to 8 threads (no more than the machine's cores).
  Maps were at most 6 by 6 screens (memory), until the dynamic map below.
- Checked against the build before (same screen distances): one shot and
  held fire do the same damage within about 4% (shielded ships under red
  fire take 6 to 9% longer), death bursts and stress match; to do so the
  damage per absorbed energy went from 0.045 to 0.029 (a finer grid sums
  absorption over more cells), and a test pins one shot's damage. Known
  difference: one single volley of both cannons (green) does about half
  what it did; held fire, the normal way, is within 3%.
- The game should play as before, finer: to check by playing.

### Adventure mode (user's request, under way)

The game as it was, waves of enemies on an open map, is the survival mode.
The adventure mode is a path to follow, through maps drawn at random (since: through
rooms drawn by hand, joined at random).
What the user asked for:

- a map is a path, more complicated as the levels go, with narrow passages;
- a point where the player appears (the start; a lost game starts again from
  the last checkpoint passed: confirmed), and a boss at the end;
- things to trigger with the right color;
- exchangers: a surface that turns the wave it receives into another one,
  which also opens the way to colors no cannon fires.

The steps:

1. **Dynamic map: done.** Only the waves around the view are kept in memory
   (`arena/medium.rs`): the part kept moves with the ship, with some slack
   so that it moves once in about a hundred cells. The waves are the same,
   bit for bit, as with the whole map in memory (tested on a game in waves
   flown across a map). Memory: 30 MB on a 4 by 4 map (92 before), 64 MB on
   24 by 24, the new limit; the time per tick does not depend on the map
   (about 1 ms on 8 threads, 6 to 7 ms at worst when the part kept moves). A
   burst the view leaves behind is lost. What is far from the view receives
   no wave: triggers and exchangers must be played with nearby. The enemies'
   search for a way is bounded to the ship's surroundings too.
2. **Path maps: done.** What follows, and what is said of doors and difficulties below, is
   for the record: it tells of the generator of random paths, taken out once every level
   was made of rooms drawn by hand. A walk of 4 + 2
   × level tiles that never crosses itself, dug in solid rock: rooms with a
   few rocks and mirrors, corridors that zigzag, passages 42 to 66 cells
   wide (36 in zigzags) or narrow (18, and 12 from level 4: twice the ship),
   at least one narrow one a map. Higher levels, up to 10, are longer, turn
   more, and have more narrow passages and dead ends. Tests check that every
   room can be reached, that closing a passage closes the way, and that no
   bend of a zigzag can be skipped.
   - The rock swallows waves: it sends back 20% of their height
     (`BEDROCK_ECHO`). Between walls that reflect it all, one shot echoed
     for ten seconds and held fire turned a room into noise, its color
     unreadable; now it dies out in about two seconds. Mirrors and the
     rocks of the survival maps still reflect everything.
   - Narrow passages let little through: behind one 18 cells wide and 120
     long, a fifth of the blue that crosses open ground, and no red. A
     property to play with: a target behind one asks to go through first.
     And a rule for the next steps: never a green or red trigger to be hit
     through one.
   - Every passage knows its gate, the place where a door closes it, and its
     narrowest width. When the way goes through zigzags, the gate is at the
     near end.
   - For the menu: check the overlay's white text over the light rock of the
     color-blind palette.
   - Open question: touching the rock costs nothing but time, so narrow
     passages are not a challenge yet. Damage, enemies waiting there, or
     leave it?
   - Open question: the way takes 9 seconds at full speed at level 1, 36
     at level 10, before anything stops the player. To judge once doors
     and enemies are there.
3. **Exchangers: done** as an element of maps drawn as text (try one:
   `cargo run --release -- maps/exchanger.map`); step 4 puts them on the
   adventure's paths, along with what they set off. The user's rule: an
   exchanger reflects, so it must be hit from the right direction. It is a
   mirror that changes colors: hit on its face by waves of the color of the
   band there, it charges (its arrow lights up), then sends a burst of its
   body's color back, on the other side of the face's normal at the same
   angle, as long as it is fed. The angle is read in the waves
   themselves: a shot that bounced counts from where it comes.
   - Another color alone, or another side, does nothing. Both cannons
     together count as green, and still hold some blue: they set a blue
     exchanger off as well as blue alone, but not a red one. The charge
     fades in about a second, so faint echoes never set it off.
   - The wider its face, the more precise what it sends; blue comes back
     narrow, violet wide. Up to 60° off the normal. A map must leave open
     ground in front of the face.
   - Measured with a violet block 40° to the right of a red exchanger 96
     cells wide, 170 cells away: 4 to 6 seconds from 20° to 60° on the left,
     14 from straight ahead, and a tenth to a half of its strength in 20
     seconds from the right. Between walls that reflect everything, echoes
     blur this: the adventure's rock does not.
   - Two exchangers facing each other, each feeding the other, can go on for
     ever, and a wall at right angles against the end of a face spoils the
     angle: for the maps drawn at random to avoid.
   - The new color is **violet** (yellow with the color-blind palette): a
     wavelength of 96 cells, past red. Not a color between two of the
     cannons': blue and red together read as any color in between, so the
     cannons would make it without the exchanger. Violet waves are followed
     in a channel of their own (see `spectrum.rs`), which exists only while
     there are some (a tick then costs about 60% more): the survival mode
     plays exactly as without them, and no blend of the cannons' shots ever
     reads as violet.
   - With the color-blind palette, faint yellow is close to red for some
     viewers: what violet sets off will need a sign besides its color.
   - Values to tune by playing: `EXCHANGER_*` in `tuning.rs`.
4. **Triggers and doors: done**, on the adventure's paths (`snapshot
   --path`) and in maps drawn as text (try them:
   `cargo run --release -- maps/doors.map`). A trigger is a block with a
   diamond: hit long enough by its color, it goes on for good. A door closes
   a passage and shows a light for each trigger it still waits for, in its
   color; it opens when all are on.
   - The boss's room is always closed; others with the level: one door at
     level 1, four at level 10. From level 3, a door can wait for several
     triggers; from level 5, for a violet one, which only an exchanger in
     its room sets off. A trigger is in the room before the door or on the
     way since the last one, dead ends included, never behind a later door.
   - Each trigger is put with a place to fire from that is checked: within
     reach, with a clear line of fire, in the same room (never through a
     narrow passage), at most three rooms before the door's. Played from
     there, they go on in half a second as a rule, violet ones in two.
   - Violet triggers do not ask for the exact place: within 30° of it, nine
     tries in ten work; on the wrong side, nearly none (reviewer's measure).
   - The exchangers of the paths all take red: held on one, blue and green
     waves pile up over the violet ones and hide them. For the same reason,
     an exchanger is the only thing to set off in its room.
   - Both cannons together set off blue triggers as well as green ones.
   - Later: difficulty grows by the number of locks more than by the kind of
     puzzle (levels 3 and 4 are alike, so are 5 and 6). By playing: whether a
     door out of view needs a sign when it opens, or its missing trigger an
     arrow.
5. The mode itself, in two parts.
   - **Playable from the menu: done** (`adventure.rs` in the simulation,
     `play.rs` in the frontend). The menu offers the adventure and the
     survival mode. Reaching the last room completes the level (the boss,
     once there is one), and the next one follows, up to the last. The
     level reached is saved with the settings: the menu resumes from it.
   - Checkpoints (rings on the ground): at the start, in the room after each
     door, and at least one every three rooms; passed as soon as the player
     is in the room. Dying takes the player back to
     the last one passed (user's decision); by default, not confirmed yet:
     hull full, doors open and triggers on as they were. R goes back to it
     too, whenever the player wants: no level can hold them.
   - **Twenty levels** (the user found ten short): two for each difficulty
     of the paths, the second with a boss, so that all ten bosses are met.
   - **Bosses: started, with Carcinos** (level 2; `--boss 2` goes straight to
     it). `boss.rs` cuts the drawing of `art/monsters` into parts: limbs, a
     core, armor, and a plate of armor that falls once the limbs are broken.
     The parts move as one (`arena/bosses.rs`), and stop waves like any
     structure. Carcinos goes sideways to bring a claw in front of the
     player, blinks for a second, then rushes across the room: a hit, and
     the player is thrown; going back slowly, it is open to fire. Someone
     beside or behind it is not shut in against a wall: it makes room, then
     turns to face them. Hurt from its room only, it mends when the player
     leaves; if the player dies or goes back to the checkpoint, it is whole
     again.
   - The niches of the rock around its room count as part of it: a player in
     one was out of the boss's reach, who went home and mended.
   - No place in its room is safe for long: when the walls keep it from
     lining up with the player or stop its rush, it turns to come from
     another side. With nobody in its room, it goes home.
   - The user found Carcinos rather easy: a little stronger since. Of 10
     fights of simulated players, 9 won in 27 to 81 seconds, 1 to 4 hits
     taken as a rule, a death now and then. To tune by playing: `BOSS_*`.
   - **The Bonnacon: done** (level 4). It keeps its rump to the player and its
     distance, trotting from side to side, and fires fans of five balls
     (three once it lost a haunch), blue but for a red one in the middle;
     once both haunches are gone, it sits and fires twice as often. Of 10
     fights of simulated players, 10 won in 34 to 52 seconds: 0 or 1 hit for
     those who watch the balls, 2 to 4 for one who does not. Values:
     `BALL*`, `BONNACON_*`.
   - A player who leans on a boss, or keeps it from turning, is shoved off,
     unhurt, so that its flank is no shelter.
   - Projectiles (`arena/projectiles.rs`) are not structures: waves pass them
     as if they were not there, and wear them according to their color.
     Blue breaks its own from any distance, both cannons a green one as well;
     red, slower to come, only from far enough.
   - What a boss does in a fight is in a file of its own
     (`arena/bosses/*.rs`); waking, turning, wearing, mending and going home
     are common to all.
   - **Ammout: done** (level 6). Her front legs hide her mane from the front:
     the player alternates colors and places, and sidesteps her charges.
     A crash into a wall hits whoever is between her limbs, and she steps
     back from it: no one is shut in. Simulated players won 9 fights of 10,
     most in 31 to 43 seconds, 0 to 4 hits taken. Values: `AMMOUT_*`.
   - **The Ghost Net: done** (level 8). Its wings are parts of the drawing
     sheared toward the middle, a cell at a time, the player in their way
     pushed along. Half shut from afar, so that its bag is only hurt from
     near; wide open before who comes. In the mouth: one second, then the
     wings shut in a second and a half, and bite; got out in time, they snap
     shut, the net stays still for three seconds, then spits: its rhythm, bait,
     dodge, punish. Its bag is out of reach then, its floats are not. It keeps
     a way out between its wings and the rock, so that nobody is shut in a
     corner (tested). The holes of its mesh, smaller
     than any wave, are filled and only drawn. Simulated players who get out in
     time win unhurt, in 37 to 46 seconds going straight for the bag, 38 to 48
     by the floats; one who stays before the mouth dies at least once.
     Values: `NET_*`, `BUOY_*`, `BOTTLE_*`.
   - A boss is described by pieces of its drawing (name, letter, place, role),
     any number of colors; a piece can hang on a limb, and falls with it. What
     a boss keeps in mind is its `Memory`; parts sheltered for a while are
     asked for in one place (`is_sheltered`).
   - To mend: the Sampo leaves someone in peace in a hollow of its flank, and hits
     who circles it too seldom, 0 to 3 times in a minute (found by the trial).
   - To mend: a leg of Ammout too much harmed for waves to do more to it keeps its bright
     color, in the bars and on its body; only the scales tell.
   - To mend: the fallen Eagle turns back and forth without pecking someone in
     a corner of its room; Carcinos without its claws hardly ever reaches someone who
     stays in a corner of its room (7 tries of 12 without a hit in 45 s).
   - **The Eagle: done** (level 10). What is new is the angle: nothing hurts it
     from the front. Its gust pushes the player, never out of the room; the
     feathers in it, and those it sheds in flight, are what wounds (not on its
     card: the wind alone was no danger). Its body is out of reach until all
     its feathers are gone: else, firing red at it from the start won in 16
     seconds. The mirrors its card wants in the room are not there yet.
     Simulated players win in 46 to 78 seconds, 0 to 4 hits taken. Values: `EAGLE_*`.
   - No blow throws the player out of a boss's room, and no boss pushes them
     out: the fight would stop, and the boss mend. One leaves by flying.
   - Boss parts take new places in one way (`place_parts`), and one question
     says what a boss does to the player's flight (`flight`).
   - **The Sampo: done** (level 12). It does not turn: on the grid, thirds of a
     turn are not exact, and a stone that lights up reads better. It throws at
     the player wherever they are, over the mill if need be: no side is safe.
     What it throws is the color of the stone one fires at, so it is harder to
     break than other projectiles, and hangs for 0.5 s before it goes: whoever
     dodges wins in 44 to 60 seconds, whoever does not dies. The order one
     breaks its stones in hardly matters yet, though its card wants it to. Not done
     from its card: feeding a stone another color. Values: `SAMPO_*`, `SALT_*`,
     `FLOUR_*`, `COIN_*`.
   - A part of a boss that waves cannot hurt for now reflects them, for all of
     them. Each boss is described in a file of its own (`boss/*.rs`), the
     cutting of the drawings in `boss/drawing.rs`.
   - **The Great Ear: done** (level 14). It answers by a strike on the ground
     that shows for 0.85 s, not by a wave as on its card (user's agreement): no
     wave wounds the player. One in three lands where the
     player is going: running round it was a shelter. Simulated players who go round it silently and
     mind the circles win in 45 to 72 seconds, 0 to 3 hits taken. Violet over the
     whole last stage costs 4 to 5 ms a tick on a busy machine: to watch. Not done from its
     card: a shot that bounces does not fool it. Values: `EAR_*`, `STRIKE_*`.
   - A boss's room can be furnished (`furnish`): exchangers on its walls.
   - **Bakunawa: done** (level 16). Its drawing itself is turned, cell by cell,
     in 240 steps a turn (`turned_by`); its six moons show through the scales
     outward of them, else no wave reached them. The full moon is parts of the
     boss broken until the belly is empty (`full_moon`); Humbaba and Ullikummi can
     do the same. Simulated players win in 48 to 56 seconds when they play
     the mirror; firing at the moon without following the head also wins,
     by luck: in 4 seconds or in more than a minute. Not done from its card: the tide, the moons
     that join the last one, the head that changes direction. Values:
     `BAKUNAWA_*`, `CRESCENT_*`.
   - **Humbaba: done** (level 18). Each of his last radiances is the tool of what
     comes next: the red ones fall beside him, for the violet one; that one falls
     before him, for his mouth (not on his card: from the sides, violet did not
     reach it). His jaw is a part that breaks while he roars, else his mouth is
     shut in. Simulated players win in 46 to 59 seconds, 0 to 4 hits taken; slow ones
     (0.6 s to react) often lose. To mend: firing red straight at the violet targets
     wins too, on what the trunks send back. Not
     done from his card: the blue and green trunks as covers, his steps forward,
     his flight at level 9. Values: `HUMBABA_*`, `ROAR_*`.
   - **Ullikummi: done** (level 20), the last of the ten. His new stones burn
     for 9 s then harden for 3 s, a third of their strength mended: too slow, and
     one starts again. Columns rise near the player, up to eight, always with 12
     free cells all round and never before the blades, so nobody is shut in
     (tested). They stop his shards, so his fists strike the ground: standing
     behind one was a perfect shelter; one time in two where the player is going,
     else going round him was another. A stone or a column turns pale before it
     hardens. Simulated players win in 58 to 98 seconds, 1 to 4 hits taken; slow
     ones (0.6 s to react) lose. Not done from his
     card: the sea that pushes, columns before the blades. Values: `ULLIKUMMI_*`,
     `SHARD_*`.
   - **A hundred levels, each with a boss** (user's goal, 2026-12-23, after the
     first players' feedback): about ninety more, to be built from shared blocks
     rather than one program each. The proposal, the blocks and the bosses:
     `docs/HUNDRED_LEVELS.md`. The user's decisions: ten bombs at most; released
     as each is done; enemies on the way after the ten bosses of the odd levels
     (their drawings are accepted); the Ankou, of Breton tradition, at level 30, in place
     of the Labyrinth; larger rooms for some bosses.
   - Shared blocks, so far: zones of any shape for strikes on the ground
     (`arena/strikes.rs`); the kit, a boss told as data, a list of steps
     (`boss/kit.rs`), whose first bosses are the Cracked Bell (level 1) and the Weathercock
     (level 3), about 60 lines each, then the Claw Machine (level 11), which
     leaves the ground, a shadow, and lands (`Do::TakeOff`, `Move::Stalk`, `Do::Land`), and Nian (level 13), which prowls,
     leaps where it aimed and fears red (`Move::Prowl`, `Move::Leap`, `feels`, the first rule
     of its own), and flees at the end instead of breaking (user's decision);
     then the Moth (level 7), drawn by waves (`strongest_wave`) and by lamps, triggers
     of a lock without a door (`LAMPS`), that lands where there is room (`ground_near`);
     then the Hut on Hen's Legs (level 19), which turns its front away (`Move::Hide`): one
     drawing turned is enough, its door is on one side; it comes down far enough from the
     walls (`Do::Aim`'s `apart`) for one to go round it once it sits;
     a boss may be several bodies (`Body`: its place, its turn, on or off the ground), cut
     from one drawing (`Piece::of_body`); its steps are about one of them (`Play::body`);
     `trial::trace` tells whether a change that should change nothing for the bosses does;
     then Talos (level 15), two feet, one always on the ground: a rule of his gives the steps
     to the other one, but for a drained foot, that he drags;
     then the Night Train (level 5), a chain: an engine and three carriages (five would not
     fit in the smallest room) on rails laid ahead of it (`arena/bosses/rails.rs`), from which
     one of the two tightest bends always stays off the walls; only the last body of a chain
     can be hurt; `place_bodies` moves them all at once;
     then the Murmuration (level 17), sixteen bodies that fly to their place in a shape
     (`arena/bosses/flock.rs`), one in two at each tick; what breaks of it sends out its
     color (`Recipe::bursts`), as enemies do; no smoke behind them yet;
     then the Hydra (level 9), the last of the ten: necks of two bodies that turn round
     joints (`Blueprint::pivots`, `arena/bosses/necks.rs`), two more that come later
     (`Spare`); its stages only count the stumps (`Recipe::necks`);
     a recipe only says what is its own, the rest is `PLAIN`; what a step does is in the
     step, no rule reads a step number; what moves the bodies is in
     `arena/bosses/bodies.rs`, what a boss keeps as it does in one field (`Moving`);
     both cannons held do little to the blue and the red parts of these bosses
     (`BLENDED`), else no one would have to understand anything; the trial, simple players
     against any boss, who say where it leaves someone in peace and whether it
     can be beaten, in a few minutes (`BOSS_LEVEL=20 cargo test --release trial -- --ignored
     --nocapture`). `BOSS_LEVEL` also limits `every_boss` to one.
   - Larger rooms (user's request): the last room goes up to half a tile further,
     straight on, for bosses that take much of it (`BossKind::wants_room`:
     Bakunawa, Humbaba, Ullikummi), no larger than what fits in the view.
   - Still water is not computed: only the rows a wave may have reached
     (`Stirred` in `wave.rs`), the same result bit for bit while shots fly; waves too
     faint to show or hurt are forgotten 2 s after the last shot. A quiet tick went
     from 2.6 ms to 0.04, the whole suite from 25 minutes to 8. What limits
     the machine is its memory, not its cores: 2 to 4 games at once. Next, if needed:
     the three solver steps of a tick in one pass.
   - Nor is the inside of the rock (`wave/open.rs`), half of what a boss's room has around it. Each thread
     keeps much the same rows from step to step, and they color the waves too (`fill_rows`): handed out as they
     came, they went from one core's cache to another's. Measured at the pace of the screen, asleep between two
     frames, which is where threads cost most: in front of the Phonograph, both cannons firing, the ticks and the
     colors of a frame took 12 ms on average and up to 35, where the game fell to 20 frames a second; they take
     4.3, and 8 at most. Eight threads do worse there than four (6.4 ms, up to 16), though better in a tight loop.
   - The waves are shock fronts (user's choice, on drawings): a white line, sharp, and the color behind. Behind it
     only, they tear into flames as the fight gets fast (`Soundtrack::tension`: the enemies, a boss, how worn it
     is; one's own fire adds to a fight and makes none), fast to come and slow to go. The graphics card draws
     them (`waves.glsl`) from what passes in each cell; `waves.rs` has the same in Rust for the snapshots, and the
     two must change together. Only the look: what hurts is the same. A setting turns the halo and the tearing off.
   - Mended: a wave caught between the claws of Carcinos grew by itself, ten times
     every 5 s, pushed by its walls that sway; in the hollows of a boss waves now
     lose a little each time it moves (`HOLLOWS_KEEP`).
   - A boss is seen asleep from outside its room, dark and breathing, and wakes up
     for 3 s the first time one comes in: its parts light up in turn, the view glides
     toward it, its name shows (user's request). Then, after a death, it fights at
     once.
   - **The decor: done** (user's request: players found it poor, mirrors and doors ugly;
     drawings chosen from `art/decor`). One theme of rock for each chapter of ten levels:
     the old country (1 to 10), the works (11 to 20), the drowned shore (from 21). Only its
     edge is light, the rest steps back behind the waves. Mirrors are silvered glass, with
     arrows on the side a wave comes back from; doors have a string for each trigger, that
     snaps once it is on; triggers carry the same sign, read without their color; waves
     stir the dust. The gong of the door one shoots and the room before a boss came with
     the first rooms drawn by hand; the marks on the ground are still to come. (Mended on the way: the
     window drew all that is faint as opaque, the light of the bomb first of all.)
   - **Rooms drawn by hand: under way** (user's request: the way to the boss asked for
     nothing). A level is a few rooms from `path_gen/rooms`, each in one of eight positions,
     joined at random; puzzles and fights in turn; the first room teaches what the boss will
     ask for; a detour is worth a hull point; and a room before the boss mends the hull and
     gives the level's bomb. Levels 1 and 2 are done, the second with a well: the action key
     (`E`) takes the violet it holds, and lets it go elsewhere. The user played both, found
     the way too short (seven and eight rooms since) and could not tell whether a trigger
     was set: it now stays lit, and a wave goes from it to its door. Level 3 followed, with a
     gauge (an accumulator: `arena/gauges.rs`) and a small vane (`arena/vanes.rs`). Level 7
     too, with a small moth (`arena/moths.rs`), an eye (`arena/eyes.rs`) and weasels by trios.
     Then the rest of the first ten, each with a small piece of what its boss does: furnaces,
     trains, vats (the user's mixtures), jaws, vines, a bird on its perch (`arena/furnaces.rs`,
     `trains.rs`, `vats.rs`, `jaws.rs`, `vines.rs`, `vanes.rs`). A tester who finished all ten
     found that some rooms came back too often (one of them in six levels, all of one size):
     thirteen more rooms of other sizes and shapes, and a tested rule: a room is in two levels at
     most, never in two that follow each other. The first room and the one before the boss
     have three shapes each, and change from a level to the next.
   - **Levels 11 to 20: done.** The user chose from the designer's plan: every new element
     of it, Koschei's egg as an enemy from level 16, weasels a tenth faster from level 11
     (`WEASELS_HURRY`). A new element for each level, in a file of its own in `arena/`: a
     crane (11, `cranes.rs`), triggers lit in turn (12, `chimes.rs`), a shy lion (13,
     `perches.rs`), a listening post (14, `posts.rs`), hammers (15, `hammers.rs`), moss, that
     absorbs every wave as the user asked (16, `Structure::moss`), a flock (17,
     `sparrows.rs`), a hut (19, `perches.rs`), stones that harden (20, `stones.rs`). Ten rooms
     come back, two levels at most for each. The testers found them right, and liked what is
     new.
   - **The two first lands have a rule of their own** (user's decision, after a tester found
     that the first levels lacked coherence): in the village red lights a lamp and blue blows
     it out, in the forge red softens iron and blue quenches it (`arena/embers.rs`, one thing
     with two tempers). Three rooms each, in place of rooms
     that stay in another level: `first_lamp` (3), `vigil` (6), `gusts` (10), `drawbar` (11),
     `shutter_glass` (14), `twin_bars` (17). What said otherwise was mended: the lamps of small
     moths are red, those of the Moth that are not are night flowers, the blue balls of the
     furnaces and of the Bonnacon are frost. Behind the walls stand
     the houses of the village, whose windows light up from level 1 to level 10, and the hearths of
     the forge (`decor/fittings.rs`, pictures from `art/decor`, laid as the rock is painted).
   - **Levels 21 to 30, the drowned shore: done** (user's decisions). The third part is
     about colors that are made, not picked: bars that sort waves (level 21, the
     Birdcage), currents (22, the Kelpie; `arena/currents.rs`), lanterns whose light draws a
     color halfway to theirs (23, the Sea Urchin; `arena/lanterns.rs`), conches (24, the Kite;
     `arena/conches.rs`), the user's idea of a thing that accumulates and throws back: three
     shots, one wave, whose color says how many were red, and one of its four colors is new,
     yellow (`tuning::YELLOW`), that nothing else makes; then locks in rings, a trigger in a
     trigger (25, the Organ; `arena/rings.rs`), some of which sing their colors instead of
     showing them (26, the Geyser), and the ahuizotl, a beast whose hand holds the ship (27,
     Charybdis; `arena/hands.rs`); then what one knows, harder, with the Hidebehind (28),
     Arachne (29) and the Ankou (30), whose cart brings its own light. All done. The Geyser replaces the Chess Machine at level 26. The ten drawings are
     chosen, the Ankou ends the chapter.
   - **Levels 31 to 40, the Far North: done**, not played by anyone yet (theme chosen by the user, who
     left the rest to be reviewed at once). Blue freezes water, red melts ice (`arena/ice.rs`). Ice is
     a floor, and slow ground for waves: the solver has a speed for each cell (`WaveField::slow_row`),
     solved as `div(c2 grad u)`: the simpler form swells without end when ice comes under a wave.
     It costs nothing without ice, and 40 % more on one core with a third of the view frozen. Two
     small new things in the rooms: machines held still by the ice at their feet, and the aurora, a
     lantern that changes color. Bosses: Skoll and Hati, the Rat King, Naglfar, the Fox of the
     Northern Lights, the World Serpent, the Magnetic Mountain, the Snowman, the Giant without a Heart,
     the Hermit Crab, the Snow Queen. Four of the first plan moved on: the Cadejos, the Caleuche and
     the Dullahan are from other lands, the Sown Phalanx became the Queen's guard. What they share is
     in `arena/bosses/`: `runs.rs` (what runs front first), `waters.rs` (what they ask of the ice).
   - **Levels 41 to 50, the City under the Sand: done**, not played by anyone yet (the user left the
     theme too to be reviewed at once). Sand smothers waves (`WaveField::set_damping`), red melts it to
     glass, blue breaks hot glass (`arena/sand.rs`). A pane takes one color out of a wave: green is a
     blue shot and a red one at once, so that a pane parts it, exactly (`Spectrum::tint_row`), and two
     side by side make it again behind their seam. Measured: 2 blocks of sand stop every color; red
     opens 2 blocks from 8 blocks away in a second. Bosses: the Ant Lion, the Scorpion, the Glass Tear,
     the Magic Lantern, the Colossi of Memnon, the Dung Beetle, the Hourglass, the Mirage, the Simoom,
     the Glassblower. A body may now have as many drawings as it wants (`Recipe::poses`), and a boss
     may hold glass of its own (`arena/panes.rs`). The Prism planned at 66 is too near the panes: to
     change.
   - **Levels 51 to 60, the Storm: done**, not played by anyone yet. A puzzle is a circuit: join with
     rain, cut with heat, call the lightning with both keys on a rod (`arena/storm.rs`, a search over
     the blocks; waves and ships do not mind that ground). Measured: rain is a hose, 6 to 8 blocks wide
     as far as one likes; heat only cuts within 10 blocks; gutters are 2 wide, 3 apart, 8 between a cut
     and what has to stay. An earth is what makes raining everywhere a mistake. Each boss was fought by
     two simulated players, one who knows its trick and one who only fires (`tests/storm_bots.rs`): the
     trick takes about half the time or less in most fights, a third less against the Weather House. The
     Ball Lightning cannot be compared so: shots alone do next to nothing to it, and firing blue wets its
     roads by accident.
   - **Levels 61 to 70, the Fair: done**, not played by anyone yet. By its lamps somebody does again what
     one did, 660 ticks later: places, aims, shots, charges let go (`arena/late.rs`). It is not hurt, hurts
     nobody by touch, and is silent within 5 blocks of the ship, or one would stand still and fire double.
     Puzzles ask for two at once: steps (`arena/steps.rs`), half masks, green out of a red shot and a blue
     one from two places, a great glass with one's image beyond (`arena/glass.rs`). Measured: green from two
     places sets a button off in about a second up to 110 degrees apart, one voice never does; two shots of
     one color in the same place add up or cancel by chance, so one late shot in two is upside down, which
     makes it about twice one shot everywhere; a fight with the late one takes as long as without, with
     fewer hits. Each boss was fought by two simulated players (`tests/fair_bots.rs`), one who knows its
     trick and one who only fires. 78, the Shadow, was this very idea: another boss took its place.
   - **Levels 71 to 80, the Unseen Wood: done**, not played by anyone yet. A wood at night, where a thing is
     only there while a wave higher than 0.10 touches it, and 360 ticks after (`arena/forgotten.rs`). Two hundred
     and sixteen ticks after the last wave was sent nothing is called any more, or echoes between trunks would
     keep a room there for six seconds: with that, all is gone 3.1 s at most after the last shot. Nothing one
     cannot see can stop or hurt one, for it is not there: the night (`game/src/night.rs`) is a veil over the
     rock and the ground alone, and the setting that shows outlines changes no puzzle. Found while drawing the
     rooms: a lantern is never needed for a mere path, since a log bears who stands on it while a hedge at its
     end goes; it is where one has no time to wait. Each boss was fought by two simulated players
     (`tests/wood_bots.rs`).
   - **Levels 81 to 90, the Borrowed Garden: done**, not played by anyone yet. Leaves are drawn on the medium
     (`arena/leaves.rs`, `medium.rs`): a wave in them goes on in the wavelength they wear, but with the step it
     came with, so that it still goes through the holes it went through. In this land waves are counted by
     height and what stands is felt 8 cells deep, or a long wave in a short coat would do nothing. A loose tree
     learns by a quarter of it at a time, from the ship alone; two or three seconds with the key held, more
     from afar. Never needed: to teach red or green from behind yellow leaves, that takes ten seconds. Each
     boss was fought by two simulated players (`tests/garden_bots.rs`).
   - **Levels 91 to 100, the Country of the Silence: done**, not played by anyone yet, and with them the ending,
     that answers the introduction page for page (`game/src/intro.rs`). Its rule is the introduction's own
     sentence: a hush (`arena/hush.rs`) swallows a voice that is alone, then parts for the other one for 360
     ticks. Both keys at once are told by the keys that were down as the wave left, not by its color: at any
     distance they are no answer. The rock is gray until a room is given back (`game/src/returns.rs`), and the
     song has one more layer each time. The dark of level 100 is four hushes, one for each quarter of the room;
     parted, the big voice is fired from across the room (`arena/voices.rs`). Each boss was fought by two
     simulated players (`tests/silence_bots.rs`). A bomb lights the nearest heart of the Silence, never the last
     note. Some ways in are shut by what a boss's room holds: a level says which (`shuns`), and
     `nothing_shuts_the_way_in_to_a_boss` follows them all. To see with a person: whether one finds out, in the last act,
     that the other half is one's own.
   - **Six languages: done** (a tester's request; the user chose English, French, Italian,
     German, Spanish and the Portuguese of Brazil). Every text is in `crates/game/lang`, a
     file for each language, the only place of the repository where one writes in something
     else than English. The game starts in the language of the system; it is changed in the
     settings, or right on the seizure warning, that must be understood. Tested: all
     languages say all of it, in letters the font has. To do: a native speaker's eye on the
     Italian, the German, the Spanish and the Portuguese.
   - **A bestiary: done** (same request): a page for each boss, its picture from
     `art/monsters`, where it comes from, a hint for the fight. The whole page is there as
     soon as one meets the boss (user's decision); before that, a dim outline.
   - **Help for who is stuck: done** (user's decision): after 80 s in a room without anything
     new, what to use next glimmers, within reach, never what to do with it; not while
     enemies are about. In every level.
   - **Enemies on the way** (user's request): the sickle weasels (Kama-itachi, drawn in
     `art/monsters`) are the first, on the first ten levels, as trios
     too from the seventh. They wake as one comes in, never leave their
     room, and keep its door shut. The eye of Balor followed, from level 7, and Koschei's egg, from level 16. One more is
     drawn, the ahuizotl, came with level 27.
     From a tester's word that they are too few kinds: the weasel was drawn again, and looks at the
     ship; sprats, shields, bell toads and ermines came from survival into the levels. Then one of its
     own for each land, chosen by the user on drawings. Done: the jerboa (`arena/dens/jerboa.rs`). To come: the
     lid mouse, the pig of iron, the lantern fish, the narwhal, the rainworm, the balloons, the squirrel, the
     caterpillar, the paired birds.
   - A seizure warning shows each time the game starts, before the menu, and
     must be accepted (user's decision: the game stays as nervous as it is). Its
     picture, a player who did not read the sign, is pixel art drawn by
     `art/warning/draw.py` (user's idea: humor, with a real message); it moves
     slowly and never flashes (tested).
   - Bosses: drawn by the `monster-artist` agent in `art/monsters`; the user
     keeps all ten, two for each pair of levels. They shoot (user's
     decision): small colored bodies, dodged or broken in flight by a wave
     of their color, and big waves that push the ship without wounding it.
     Not waves that wound: they would bounce everywhere, and leave no place
     one can see to be safe.
   - What embodies the player: **done**, Echo (user's choice, from
     `art/player/echo`), two heads for the two cannons, drawn by
     `crates/game/src/echo.rs`. Its muzzles fill as the cannons reload, a
     head that fires closes its eyes, the beads of its tail are the hull
     points. To do with the checkpoints: how it dies and comes back.

### Survival, land by land (user's request, under way)

The user's decisions: one chooses one's land, opened once finished in the adventure;
bosses already beaten come back every ten waves; the best score of each land is kept; the
field is small, to keep the game dynamic. Later: a choice of one upgrade among three, on
the way back from a boss.

- A field is one large room drawn as text (720 by 450 cells, 1.5 by 1.5 views, its corners
  cut), read as the rooms are, in one of four positions. Enemies come from eight burrows.
- A field is one den as large as the room, its packs dealt again at each wave: trios and
  eggs work as they do in the adventure (`arena/dens.rs`, `arena/hunt.rs`).
- A boss needs its walls: it is fought in its own room, a second arena beside the field, that
  waits meanwhile (`survival.rs`). All hundred were seen to wake up there.
- Two enemies were drawn for it (`arena/hunt.rs`), and are in the levels too since then: the bell toad, that rings its color as it
  breaks, and the ermine, that changes its coat.
- Done: two fields for each of the ten lands, one of them drawn for each game. What a land
  has of its own among the packs is in `survival/packs.rs` (`own`).
- Tuned with two bots that play whole games (`survival/tests/bot.rs`): see `HUNT_*` in
  `tuning.rs`.

### The bomb (user's design: done)

"Not a nuclear blast: electricity that spreads, and grows stronger to make the
zone it strikes", on all frequencies, in all colors, flashing a lot. Three at
the start of a game, one more for each boss.

- `arena/bomb.rs`: from where it is dropped, the shortest ways round the rock on
  a coarse grid, each step's length drawn at random, make a tree; arcs run along
  it from ends drawn at random. The same tree says what is reached, and when.
- `crates/game/src/bomb.rs`: its look, shared with `snapshot --bomb T`. On the
  discharge, a white flash, then the four colors wash over the view in turn; since the
  user asked for more brute force, four rings run out of it and the view shakes.
- Ten at most (user's decision, 2026-12-23). A part of a boss loses 30% to the first
  of a fight, sheltered from waves or not, then 15%, then 5% each: the most they do
  together is 85%. The music builds up and drops with it.
- In the survival mode, one is won every five waves (user's
  decision).
- A new adventure starts from the first level, with three (user's decision);
  the menu resumes the last one at its level, with the bombs had there.
- To tune by playing: `BOMB_*`.

### Generated music (user's request; done)

The user asked for a generator, that follows the intensity of the shots, of
the enemies and of the bosses. Having heard the first version: more
electronic, more rhythm, above all with the enemies. Out of three styles
(synthwave, techno and acid, drum and bass), they chose techno and acid.

- 131 to 141 beats a minute, a kick on each beat over a rumble, one chord or
  two, an acid line whose filter opens as enemies press.
- Everything is synthesized live (`crates/music`): no file, no sample. The
  same seed and the same events give the same music.
- Each source has its own layer rather than one common volume. The enemies
  come in five steps (any, one near, two, three, a crowd: `ENEMY_STEPS`), a
  part more each; a boss has a scale, a beat, a voice, a riff and a theme
  dealt by its number, the order they are met in: two that follow each other
  share none of the first three, and no two of the ten share more than one
  (tested). A new boss has its own without any work. What warns of a strike
  has a layer of its own, always at its level.
- In time, and quick: an enemy is heard at the next beat (tested), a step more
  at each beat; what goes, goes at the next bar. Shots are felt at
  once, and sing on the next sixteenth; held, they play a sequence, whatever
  the cannon's pace.
- A strike does not wait for the bar: the beat stops during the warning, and
  the bar starts again with the blow. The same when a boss wakes, a bar later.
- Tones duck under each kick. The second sixteenth of each pair can come late
  (swing). Fills end every four and eight bars.
- In the calm, the sequence changes by a note or two every other bar, motifs
  come back changed, the filters open and close over sixteen bars; the key
  moves with the level, and now and then within it. An hour never plays the
  same eight bars twice (tested).
- The game tells it what goes on in `soundtrack.rs` (rules tested without
  sound), one `Soundtrack` for each game; `audio.rs` hands it over to the
  sound card through `cpal` (Apache-2.0), on a thread of its own, about 20 ms
  ahead. macroquad's own sound only plays whole recordings. No card, or one
  that fails: the game goes on in silence, and tries again, once a minute in
  the end. Without the `sound` feature, no sound library is needed at all.
- A boss is only heard fighting while the player is in its room: thrown out,
  one hears its theme fade, and come back on returning. Paused, the beat goes
  on, muffled.
- Measured, at full volume (`render --check`): calm -21 LUFS, one enemy near
  -15, three -14, a crowd -12, a boss -14, all at once -12; never over -1.4
  dBFS (before the card). Strong attacks a second: 7 in the calm (0.8 in the
  first version), 10 with enemies near (4 to 7). How alike they are a beat
  later, from 0 to 1: 0.6 in the calm (0.2), 0.7 to 0.8 with enemies (0 to
  0.7). Through speakers that play nothing under 200 Hz, three enemies near
  are at least 4 dB louder than the calm (tested).
- What startles: from half a second to the next, enemies that come or a fight
  taken up again rise by 7 dB at most, under 9 in the tests. Left out of them,
  on purpose: the blows, when a boss wakes, strikes and falls (7 to 11 dB).
- Cost: 0.7% of a core in the calm, 1 to 1.5% in a fight, 2% with everything
  at once; about twice as much on a machine busy with other work.
- To listen without playing: `cargo run --release -p music --bin render --
  music.wav`, which tells what is heard when; `--tour` for a longer game, with
  every color, two bosses, a loss; `--only LAYER` for one layer, `--without
  drums`, `--seed N` for another draw.
- **To tune by ear**, in `crates/music/src`:
  - tempo, patterns, lines: `style.rs`; the sound of each instrument:
    `sounds.rs`;
  - when each thing comes in, how loud, echo and hall: `tuning.rs`;
  - how much each enemy weighs, how fast the intensity falls: the constants of
    `crates/game/src/soundtrack.rs`.
- Later, maybe: a theme of the user's own for a boss.

#### What happens, played by the music (to judge by ear)

The user did not want ordinary sound effects on top of the music. So each
event is a gesture of the music itself (`composer/gestures.rs`), in two
halves:

- a touch, at once: 20 to 30 ms, dry, whatever the beat. It leaves the music
  3 ms after the event (tested: under 6); the card adds what waits ahead of it,
  10 to 30 ms (`PERIOD` in `crates/game/src/audio/card.rs`: half of what it
  was; a machine that cannot follow goes back to the old one by itself);
- its body, on the next sixteenth (0.11 s late at worst), in the key.

Some act on the music rather than add to it: the filter closes (a blow, a
door), the beat stutters (a blow, a part of a boss torn off: `Tape` in
`effects.rs`), the lows go (the hull's last point), the chord comes home (a
checkpoint), the tape stops (the ship is lost).

- Never a crowd: things that break in a row wait for their turn, six at most,
  each a step higher; each gesture makes the next ones softer; riffs leave them
  their sixteenth. Seven events a second raise the calm by 1 dB, a fight not at
  all; sixty a second no more on average (tested: under 3).
- What the waves wear out is told as it goes (`Moment::ringing`): of all that
  is hit, the nearest to giving way.
- **The bomb** (`Accent::Bomb { lands_in }`, `composer/bomb.rs`), told when it
  is dropped, with the seconds until it goes off. The slots start again from
  there, as many as fit: it goes off on a first beat, 3 ms after the time given
  (tested: under 6). Meanwhile no beat, the lows sucked away, sparks, the four
  colors' notes piling up from violet to blue; a breath of nothing; then the
  drop, and the whole beat for two bars. A pause holds it back.
- To listen: `cargo run --release -p music --bin render -- sounds.wav --sounds`,
  each event alone, then all together, then the bomb.
- To tune: `tuning.rs` (how muffled, how thin, how many, how long), the sounds
  at the end of `sounds.rs`, the loudness of the layers `accents` and `touch`.
- The mouse on a line of a menu makes no sound: the menu does not tell yet.

### V3: a squad on a larger map

- Several units, selected and moved with the mouse.
- Several unit types (user's decision; which ones is still open).
- A map larger than the screen, the view following the player: done
  (see "Since V2"). With a squad, the window where waves live will have to
  follow the camera or the selected unit rather than the player alone.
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
   stronger than far away, and it arrives at once. (Numbers measured on the
   one-screen V2 map, before the three levels.) On the V2 map, from
   10 cells, one or two matching shots break a structure; from the middle
   of the map, 2 to 6; from the start, 10 to 70 (cover and the patrol get
   in the way). Walking to the middle takes about 7 s, so the map is
   cleared in about 15 s: nothing makes shooting from afar worth it yet.
   Forbidden zone near structures, structures that fight back (V4), or
   accept it?
3. **The burst stays where it was fired** while the player moves on. Keep
   it (a dropped charge) or make it follow the player?
4. **Beam shape, kept as is for now (user's decision).** The narrowest beam
   is about 27° (the blue level; 22° at 8 cells, below the levels), not a
   straight line: narrower would need a finer grid. (The guide lines that
   showed the beam's width are gone, for a light trace of the aim.)
   To revisit when more mechanics are in.

5. ~~Overlapping shots of different frequencies.~~ Settled (user's
   decision): accepted as a mechanic. A structure absorbs according to the
   blend of the waves reaching it, so a short and a long wave together can
   hurt a structure of a color in between that neither hurts alone. Since
   the two-cannon ship, this is how green is made: it is the core of the
   firing rule.

6. **Balance points to settle by playing** (from the V2 review):
   - Firing 2 to 6 cells shorter than a structure's color did a little
     more damage than its exact color (short waves are stronger and
     narrower; the absorption band is ±6 cells around the color). With
     three levels 14 to 20 cells apart, this can no longer happen.
   - Per second, color 10 breaks about 10 times faster than color 44 in
     the open (low frequencies are weaker and reload slower). Give
     low-frequency structures less strength (`with_strength`), or accept
     it.
   - Overlapping frequencies (question 5) now happen all the time: the
     ship's two cannons fire together (see "a ship with two cannons").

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
  [--ticks N] [--fire-at T[:C[:DX:DY]],...] [--hold C] [--no-fire] [--move DX,DY]
  [--aim DX,DY] [--view] [--map FILE] [--generate SEED] [--waves SEED]
  [--path SEED:LEVEL [--boss | --room N]] [--land SEED:LAND [--wave N] [--boss]]
  [--color-blind] [--tension T] [--no-effects]` plays a scripted
  scenario without a window and writes a PNG plus the final state.
- **Windows**: the tests run on Linux; what is only for Windows is at least compiled, with
  `cargo clippy --target x86_64-pc-windows-gnu -p game --bin game`. Left to do there: the names
  of the keys as they are printed, no console (once the crashes and the failures show in the
  game), a first window that fits a small screen, a fire button let go outside of the window.
- **Feel**: the user plays the build; the reviewer can only judge from
  snapshots and numbers.
