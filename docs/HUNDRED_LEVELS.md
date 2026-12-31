# A hundred levels, a hundred bosses

A catalogue to build from. It follows the bosses' cards (`art/monsters`), the
code of the first ten, and measures of the waves made for it. Units are the game's:
cells, ticks (180 a second).

In short:

- the ten bosses stay where they are, on levels 2 to 20; ninety new ones fill levels 1
  to 19 (odd) and 21 to 100;
- ten chapters of ten levels, a large boss every fifth level, a chapter boss every tenth;
- 24 new blocks, each used by at least five bosses; the first 11 are paid for by the
  first twelve bosses, and are all that 28 of the ninety need;
- of the ninety, 20 are S, 54 M, 16 L, once their blocks are there;
- 42 of the ninety (marked ~) could not exist with plain bullets: the waves
  themselves are the idea. The others use waves by their colors and angles only.

What is measured here is said to be measured. All the rest is design: to be tried.

## 1. The plan of the hundred levels

### Where the ten go

They do not move: 2 Carcinos, 4 the Bonnacon, 6 Ammout, 8 the Ghost Net, 10 the Eagle,
12 the Sampo, 14 the Great Ear, 16 Bakunawa, 18 Humbaba, 20 Ullikummi. Saved games,
tests, `--boss N` and each boss's music keep their numbers. The Eagle and Ullikummi become
the first two chapter bosses, which they are up to: the largest, and the last.

Level 1 gets a boss too, the simplest of all.

### Ten chapters

| Levels | Chapter | What it is about | Threats at once | Shortest warning | Chapter boss |
|---|---|---|---|---|---|
| 1-10 | One part, one color | what breaks to what; what a shadow or a light on the ground means | one | 0.9 s | The Eagle |
| 11-20 | The right moment | open for a while only; violet, and exchangers | one, two at times | 0.9 s | Ullikummi |
| 21-30 | The way in | grates, pipes, gaps, bounces: where a wave can go | two | 0.9 s | The Ankou |
| 31-40 | Company | several bodies, chains, flocks | two | 0.85 s | The Sown Phalanx |
| 41-50 | The beat | in time, or held | two | 0.85 s | The Conductor |
| 51-60 | Ground and tide | the floor pulls, pushes, slopes, closes in | two | 0.8 s | The Gates of Ys |
| 61-70 | Echoes | mirrors, images, repeats, answers | two | 0.8 s | Narcissus |
| 71-80 | What cannot be seen | dark, silence, what is there and what is not | two | 0.9 s | The Boitata |
| 81-90 | Colors that lie | leaves that give waves their color, trees that learn one | two | 0.9 s | Vertumnus |
| 91-100 | Everything | all of it, with twists on the game itself | three | 0.7 s | The Silence |

The warnings are for new bosses: the ten keep theirs (the shortest is the Eagle's peck, 0.72 s).

A chapter's subject shows in about half of its bosses; the others come from
elsewhere, so that neighbors stay unlike. What a chapter teaches is first met on its paths
(a grate across a passage in chapter 3, a belt in chapter 6), harmless, then in its bosses.

### Where it goes

Decided on 2026-12-26, after a tester found that the first levels lacked coherence: each chapter is a land, with a
rule of its own, and each level a place in it (`chapter.N` and `boss.N.place` in `crates/game/lang`). The page of each boss says why it is there.
One rule all along: red is heat, blue is cold.

| Levels | Land | Its rule |
|---|---|---|
| 1-10 | The village without light | red lights a lamp, blue or a gust blows it out (rooms in 3, 6 and 10) |
| 11-20 | The forge under the mountain | red softens iron, blue quenches it (rooms in 11, 14 and 17) |
| 21-30 | The drowned shore | the sea mixes colors: lanterns, conches |
| 31-40 | The Far North | blue freezes water, red melts ice; ice carries waves |
| 41-50 | The City under the Sand | sand smothers, red melts it to glass, blue breaks hot glass; a pane parts green |
| 51-60 | The Storm | blue wets hollow ground, red dries it, both on a rod call the lightning; wet ground conducts, an earth drinks it |
| 61-70 | The Fair | by its lamps, somebody does again what one did, 3.7 s late: steps for two, half masks, great glasses |
| 71-80 | The Unseen Wood | by night a thing is only there while a wave touches it, and two seconds after: call, or be quiet |
| 81-90 | The Borrowed Garden | a wave takes the color of the leaves it goes through and keeps its own step; a loose tree learns the color sung to it |
| 91-100 | The Country of the Silence | gray, quiet; a hush swallows a voice that is alone, then lets the other one by; each level recalls a land and gives it back |

The introduction, before the first level of a new adventure, says who goes through them (`intro.rs`, user's idea). Echo was two
voices, a small high one from the ice of the North, a big low one from the fire of the forge, each the color of its land. The Silence
swallows songs, lamps and colors; the two found each other in the dark and became one, and it could not take what answers itself.
Kept for level 100, the Silence: to be rid of Echo, it only has to part the two.

Levels 31 to 40 changed with their land, and are built: Skoll and Hati, the Rat King, Naglfar, the Fox of the Northern Lights (from 85), the World
Serpent, the Magnetic Mountain, the Snowman, the Giant without a Heart, the Hermit Crab, the Snow Queen. The Cadejos, the Caleuche, the Storm Cloud, the
Anthill, the Dullahan and the Sown Phalanx of the table below are spares, the Storm Cloud for the storm. Levels 41 to 50 changed too: the Ant Lion, the Scorpion, the Glass Tear, the Magic Lantern, the Colossi of Memnon, the Dung Beetle, the
Hourglass, the Mirage, the Simoom, the Glassblower. The Metronome, the Crystal Goblet, the Conductor, the Grootslang and the Tarasque are spares.
Levels 51 to 60 changed as well: the Blasted Oak, the Raiju, the Telegraph, the Ball Lightning, the Kraken, the Weather House, the Wild Hunt, the Leyden Jar, the Gates of Ys, the Storm
Cloud. The Sorting Floor, Namazu, the Tornado, the Mandrake, the Boulder of Sisyphus, Antero Vipunen, the Oil Slick and the Scrap Press are spares, and so is Galvani's frog.
Levels 61 to 70 changed too: the Shooting Gallery, the Dodgems, the Phonograph, the Shadow Hands, the Looking Glass, the Love Tester, the Knife Thrower, the Spirit Photographer, the
Carousel, Narcissus. The Lyrebird, the Copier, the Ninki Nanka, the Tuning Forks, the Fencing Master, the Snail and the Rumor are spares; the Prism is dropped, too near the panes of the
city. **78, the Shadow**, was the very idea of this chapter, and is used up. 
Levels 71 to 80 changed as well: the Tree that Fell, the Huldra, Diogenes, the Bat, the Leshy, the Dahu, the Star-nosed Mole, the Firefly, the Log Driver, the
Boitata. The Anglerfish, the Haar, Argus, the Librarian and the Lighthouse are spares, and so is a King under the Hill, bare as long as he sleeps; the Chameleon is
one for 81 to 90, for it is about color. The Shadow and the Blackout are dropped: the Fair has the first one's idea, level 100 the second's.
Levels 81 to 90 changed too: the Chameleon, the Wolf in Sheep's Clothing, the Bowerbird, the Strangler Fig, the Two Dyers, the Teakettle, the Hive, the Pied
Piper, the Magpie, Vertumnus. The Transformer, the White Noise and the others of that chapter below are spares.

### How it breathes

Inside each chapter:

- first level: the new thing, alone and slow;
- 2 to 4: it goes up;
- 5: a large boss;
- 6: relief, a short path, an odd or funny boss;
- 7 to 9: up again, the longest path at 9;
- 10: a short path, and the chapter boss.

Then the next chapter starts lower than the last one ended.

**What makes a boss harder**: more to watch at once, shorter rests, a rule that asks for more
steps. **Never**: more strength (a fight stays 40 to 60 s, 60 to 90 for the large ones), more than
one point a hit, a warning under 0.7 s, a faster player asked for.

Aim, on simulated players who react in 0.45 s, 10 fights each: 10 wins and 0 to 1 hits in
chapter 1; 9 wins, 1 to 3 hits in the middle; 7 or 8 wins, 2 to 4 hits in chapter 10.

### What must stop growing

| Today | At level 100 as it is | Proposed |
|---|---|---|
| Path difficulty: level / 2, 10 at most | the hardest and longest path 82 times in a row | a pattern for each chapter (below) |
| Doors: 1 to 4 | 4 | as it is: they follow the path's difficulty |
| Bombs: 3, one more a boss | 102 in hand; three nearly beat a boss | 5 in hand at most, weaker on the same boss each time (decision 4) |
| Hull: 5 | 5 | as it is |
| Colors | all from level 5 | as it is; violet in 7 new bosses only, in their last stage |
| Map: 24 tiles of path at most | same | as it is; the last room can be two tiles for chapter bosses |

(The random paths this table was made for are gone: levels are made of rooms drawn by hand, and a
level is harder by its rooms and its packs. Its rhythm still holds: a rise, a rest at x6, a rise.)

Path difficulty, level by level:

| Chapter | x1 | x2 | x3 | x4 | x5 | x6 | x7 | x8 | x9 | x0 |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 | 1 | 2 | 2 | 3 | 2 | 3 | 3 | 4 | 3 |
| 2 | 4 | 4 | 5 | 5 | 6 | 4 | 5 | 6 | 7 | 5 |
| 3 to 5 | 4 | 5 | 5 | 6 | 7 | 4 | 6 | 7 | 8 | 5 |
| 6 to 8 | 5 | 6 | 6 | 7 | 8 | 4 | 6 | 7 | 9 | 5 |
| 9 and 10 | 6 | 7 | 7 | 8 | 9 | 4 | 7 | 8 | 10 | 6 |

Flown at full speed without a stop, the hundred paths take 39 minutes this way, against 56
if today's rule went on (from the 9 s and 36 s measured at difficulties 1 and 10). Doors and
triggers come on top.

It changes the paths of levels 1 to 20 a little. Violet triggers start at difficulty 5, so
from level 13: before the Great Ear, which needs them known.

### Ship it by chapters

`LEVELS` grows by ten as each chapter is whole: 100 today, all of them. No level is ever
without its boss, and players' feedback on one chapter serves the next. The first
step needs no new level at all: the ten bosses of the odd levels.

### The user's decisions

Decided on 2026-12-23: 3, by chapters; 4, ten bombs at most, 30, 15 then 5 % each on one boss;
12, after the ten bosses of the odd levels; 13, the ten first drawings are accepted; larger rooms
for some of the existing bosses too; and the Ankou at level 30, in place of the Labyrinth, now a spare.

Each with what I recommend.

1. **The ten bosses stay on their levels.** Yes. The other way, spreading them over the hundred,
   breaks saved games and leaves long gaps until the rest is built.
2. **A boss at level 1.** Yes, a very simple one.
3. **Ship by chapters, or all at once.** By chapters.
4. **Bombs.** Keep one more for each boss (the user's rule), but 5 in hand at most, and on the
   same boss a second bomb takes 15 % instead of 30, the next ones 5. Five then take 60 %, where
   today they would beat any boss without a fight. Other ways: 3 again at the start of each chapter;
   or no limit, and bosses that bombs do not hurt.
5. **Paths stop growing**, on the pattern above. Yes.
6. **Violet in few bosses**, 50, 97, 98, 100. Yes: it costs the most to compute, and is the most down to luck.
7. **Does Echo get anything new in a hundred levels?** Not for now: what is new is before it, not in its hands.
   To ask again after chapter 4, when players have been through 40.
8. **Chapters in the menu**, each one reached can be played again from its start. Yes: at a hundred levels,
   "resume" alone is not enough. Playing one again gives no bomb.
9. **Bosses one does not destroy**: a candle to outlast (94), a tree to free (87), a boulder to push back (56). Yes, a few.
10. **Dark rooms** (from level 71). Yes, with a setting that keeps a faint outline: done, the ten levels of the wood.
11. **Rooms of two tiles for some chapter bosses.** Yes: 40, 60, 80, 82, 90, 100. The others fit in today's room.
12. **Enemies on the way** (next on the roadmap): before or after? After the ten bosses of the odd levels, before chapter 3:
    paths that are walked a hundred times need them more than the bosses do.
13. **Who chooses the pictures.** The user, ten at a time, on a sheet, before any code.
14. **Is ninety a promise?** I would keep the goal and not the count: a chapter ships with ten bosses that are
    each worth it, and one that is dull in play is replaced from the spares (part 5), not kept to fill a level.

## 2. The building blocks

### What there is

| Kind | Block | Seen in |
|---|---|---|
| Hurt when | limbs, then a plate falls, then the core | Carcinos, the Bonnacon |
| | from one side only | the Eagle, Ammout's belly, the net's bag |
| | lit in turn, the rest reflects | the Sampo, Humbaba |
| | burning, then hard, a part mended | Ullikummi |
| | two limbs in balance; one grows back | Ammout |
| | violet only, by an exchanger | the Great Ear, Bakunawa, Humbaba, Ullikummi |
| Bodies | walks and turns by quarters; flees; glides and falls | Carcinos, Ammout; the Bonnacon; the Eagle |
| | planted; ring that turns cell by cell; wings that slant shut | the Sampo and others; Bakunawa; the Ghost Net |
| | what hangs on a limb falls with it; parts that come later | the Great Ear; Humbaba, Ullikummi |
| Does | rushes, with a wall that stuns; pecks; bites in passing | Carcinos, Ammout; the Eagle; Bakunawa |
| | shots: fans, rings; straight, swaying, curving, bouncing once, hanging first | all but Carcinos and Ammout |
| | strikes the ground: where one is, where one goes, where one fired | Humbaba, Ullikummi, the Great Ear |
| | wind; drag; shoves who leans on it | the Eagle; the Ghost Net; all |
| Room | exchangers on the walls or fallen; trunks; columns that leave a way | the Great Ear, Humbaba, Ullikummi |

Each of the ten is a program of its own: about 260 lines of rules, and 200 of tests.

### Three things to build before any of them

- **The kit** (L, for all ninety). A boss described as data: its pieces, its stages, and for each stage what is
  open, how it moves, and a list of acts (warn, do, rest) taken from a shared shelf. One new kind of act runs that list;
  the ten bosses stay as they are, their moves lent to the shelf where they can be (rush, fan, ring, strike, landing).
  An S boss is then a drawing, a table and its trial; an M adds a rule of its own in a file.
- **The trial** (M, for all ninety). One test, given any boss: bots that stand still, that stay in each corner, that go round
  both ways, that lean on it, and one that plays with 0.45 s of reaction. It says: who is hit within 10 s, whether every free cell
  still reaches the way in, how long the fight lasts, how many hits, and the slowest tick. This is where the ten lost the
  most time: each one had a safe place at first. A quick form (one seed a boss) for every build, the long one before a chapter ships:
  the tests of a hundred levels cannot all run each time.
- **The lair** (M, for all ninety, and above all 25, 30, 40, 51, 57, 59, 60, 74, 80, 90). The room given with the boss: its size, one tile or two,
  bare or not, and its furniture by a small map as text, the format of `maps/`. Today it is bare, of the size the level asks for (`path_gen/drawn/levels.rs`).

### The new blocks

S: up to about 150 lines with tests. M: up to 400. L: more, or touches what other bosses stand on.

| Built with | Block | What it allows | How | Cost | Bosses |
|---|---|---|---|---|---|
| first twelve | **Senses** | What a boss knows of the player: noise, movement, silence, color fired, where they look, where waves are strong. | The Great Ear's `noise` made general, and the waves read on a coarse grid every 6 ticks. | M | 21: 7, 13, 19, 28, 29, 31, 38, 42, 44, 61, 64, 70, 71, 73, 74, 77, 79, 84, 86, 96, 99 |
| first twelve | **Ground** | Strikes on the ground in any shape: lane, ring, cone, half of the room, squares, all but a shadow; one after the other. | `Strike` gets a shape instead of a radius; the rest stays. | S | 18: 3, 11, 15, 24, 25, 26, 33, 34, 40, 45, 47, 52, 54, 68, 73, 75, 83, 92 |
| first twelve | **Traces** | What stays on the ground a while: fire, dust, slime, ink, rails. Harmless, slowing, or hurting after 0.9 s. | A coarse grid (12 cells) with a kind and an end tick; `flight` reads it for the drag. | M | 14: 5, 7, 22, 30, 35, 46, 57, 58, 67, 68, 82, 85, 87, 94 |
| first twelve | **Arms** | A piece on a joint: swings, sweeps, bends, follows. Clock hands, necks, tentacles, pendulums. | `turned_by` (Bakunawa) for one part round its joint, poses drawn ahead of time. | M | 12: 1, 9, 30, 32, 41, 45, 53, 55, 66, 75, 81, 91 |
| first twelve | **Several** | Two to six bodies, each with its place, its facing and its act; one fight, one strength to beat. | `Boss` has one corner and one facing: they go to a `Body`, a boss has a list of them. | L | 10: 15, 24, 31, 36, 38, 49, 50, 69, 95, 98 |
| first twelve | **Under** | Goes under the ground or up in the air, out of the waves' reach; a shadow shows where it comes back. | `drop_from_above` and `coming_later`, for a whole body. | S | 10: 11, 15, 33, 35, 52, 54, 55, 72, 79, 84 |
| first twelve | **Poses** | Several drawings for one part: open, shut, crouched, grown. | `place_parts` exists; `shape-2.txt` beside `shape.txt`. | S | 9: 19, 23, 32, 39, 42, 58, 80, 92, 95 |
| first twelve | **Wall-bound** | A body along a wall, longer than 130 cells, that slides on it and never turns. | The room is dug to fit (Lair); `is_planted` made a kind of footing. | S | 7: 25, 47, 50, 51, 60, 88, 97 |
| first twelve | **Swarm** | Up to 16 small bodies that hold a formation, or go about their work. | The enemies' ships, with a place to hold instead of a player to ram. | M | 6: 17, 37, 40, 53, 82, 93 |
| first twelve | **Grates** | Gaps and pipes that sort colors. | No code in the waves: a rule for the drawings, and a test that measures each one. | S | 6: 21, 25, 30, 67, 87, 90 |
| first twelve | **Chain** | Bodies that follow the path of the one before: trains, serpents, strings. | A list of past places; 16 directions drawn ahead of time. | M | 5: 5, 35, 44, 61, 88 |
| chapter 3 | **Moving walls** | Walls that slide, close, or are woven, with a way left open always. | Ullikummi's columns made general, with their test. | M | 10: 29, 40, 57, 59, 60, 74, 79, 87, 91, 97 |
| chapter 3 | **Pull** | The ground or the air carries the player: whirlpool, belt, tide, slope, wind from anywhere. | `flight` already returns a push: a field of them instead. | S | 9: 22, 27, 36, 51, 53, 56, 60, 84, 91 |
| chapter 3 | **Plates** | Mirrors that turn: by themselves, or when shot. | Drawn in 16 directions ahead of time. | S | 5: 28, 61, 65, 66, 70 |
| chapter 4 | **Voice** | The boss sends waves, which never wound: a hum that bends the colors near it, a cry, a true answer among lures, a rod that rings. | `Burst` from a part. The held hum needs a source without an end, a dozen lines in the solver's bursts. | M | 13: 34, 48, 49, 62, 63, 70, 77, 80, 81, 85, 90, 96, 100 |
| chapter 4 | **Cunning** | Shots that come back, split, home a little, wait on the ground, or grow. | Four more `with_` in `Projectile`. | S | 7: 38, 48, 69, 76, 83, 93, 99 |
| chapter 4 | **Fog** | Patches that eat waves, and drift. | `set_damping` exists for each cell; to be shared with the skins, which write there too. | M | 5: 34, 55, 72, 94, 100 |
| chapter 5 | **Beat** | Parts that open, or strike, on the beat, which the music plays. | The fight sets the tempo, the music follows it: `Moment` gets the beat, never the other way. | M | 8: 41, 45, 47, 50, 57, 88, 89, 98 |
| chapter 5 | **Push** | Waves move a heavy thing: stone, boulder, parcel. | A body that adds up what it feels, with the way it comes from (exchangers read it already). | M | 7: 43, 51, 52, 56, 58, 59, 90 |
| chapter 5 | **Held** | A part that forgets: it breaks only if the note is held, or if two are hit at once. | What triggers do (`RECEIVER_MEMORY`), on a boss's part. | S | 7: 43, 46, 63, 73, 78, 97, 98 |
| chapter 6 | **Tint** | A part changes color: with time, with the ground, with what hits it. | `turn_into` with another color, damage kept. | S | 7: 56, 64, 69, 76, 85, 89, 100 |
| chapter 7 | **Replay** | What the player did is played again, by a body: moves, aim, shots. | Built (`arena/late.rs`): 660 ticks of places, aims and shots, not of `Input`, so that it passes through what was not there. | M | 5: 62, 65, 68, 78, 99 |
| chapter 8 | **Dark** | Nothing shows but waves, what they touch, and lamps. | In the frontend only. A setting to keep a faint outline. | M | 6: 71, 75, 77, 80, 94, 100 |
| chapter 8 | **Muffle** | One cannon falls silent for some seconds, or is taken away. | A tick on each `Cannon`; its muzzle shows it. | S | 5: 74, 86, 89, 92, 100 |

### In which order

1. **With the first twelve bosses**: the kit and the trial with the Cracked Bell and the Weathercock (which also bring Arms and
   Ground), then each boss brings one or two blocks, never more:
   the Birdcage (Grates), the Moth (Senses, Traces), Nian (nothing new: the proof that the kit pays), the Claw Machine (Under), the Hydra
   (nothing new), the Night Train (Chain), the Murmuration (Swarm), the Hut (Poses), Talos (Several), the Organ (Wall-bound, and the lair).
   After them, 28 of the ninety need no other block: 1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 24, 25, 26, 30, 31, 32, 33, 35, 37, 39, 42, 44, 54, 67, 82, 95.
2. **Then two or three with each chapter**, as its bosses need them: chapter 3: Pull, Moving walls, Plates; chapter 4: Cunning, Voice, Fog; chapter 5: Beat, Push, Held; chapter 6: Tint; chapter 7: Replay; chapter 8: Dark, Muffle.
   Chapters 9 and 10 need no new block: they are made of all the others.

After each chapter, look again at this list: a block that was a pain to use is dropped, and its bosses redone.

### What the waves really do (measured for this catalogue)

On the game's own solver, one shot, energy against open ground; the program is in `target/design/probe`.

| Through | Blue | Green | Red | Violet |
|---|---|---|---|---|
| A grate, gaps of 10 between posts of 6 | 0.62 | 0.05 | 0.01 | 0.00 |
| gaps of 14 | 0.29 | 0.39 | 0.04 | 0.02 |
| gaps of 18 | 0.30 | 1.03 | 0.14 | 0.05 |
| gaps of 32 | 1.26 | 0.76 | 0.57 | 0.39 |
| A pipe 40 deep and 10 wide, near its bottom | 5.0 | 0.01 | 0.00 | 0.00 |
| 20 wide | 4.1 | 11.8 | 0.03 | 0.00 |
| 40 wide | 4.1 | 6.1 | 8.2 | 1.1 |
| 60 cells of fog, damping 0.01 a step | 0.29 | 0.30 | 0.30 | 0.31 |
| Behind a round post 9 wide, 25 cells away | 0.23 | 0.25 | 0.26 | 0.26 |
| behind one 25 wide | 0.02 | 0.04 | 0.05 | 0.07 |
| Best place before a flat wall 80 wide | 2.0 | 3.1 | 3.5 | 3.5 |
| before a hollow one, 80 wide | 7.6 | 6.7 | 6.3 | 5.5 |

What follows for the drawings:

- **Grates and pipes sort colors, one way only**: they stop what is longer than about twice their gap. Nothing stops blue and lets red through.
- **A post close by shadows red as much as blue.** "Red goes round it" does not hold just behind an obstacle: no boss here relies on it.
- **Fog takes the same from every color**: it asks to come near, not to change color.
- **A dish gathers**: two to four times what a flat wall does, at 10 to 40 cells before it, for every color. The Great Ear's card feared less.
- **A hum bends colors, but only near it.** A red source of height 2 (a blue shot: 1.5) held 12 to 25 cells behind a target: blue shots there read as green, and
  do 22 to 27 to a green target, 5 to 10 to a blue one (without the hum: 0.1 and 21). At 90 cells: 6 and 13. So a humming boss must carry its hum next to its own parts;
  it cannot fill a room. The white noise (90) will need several sources.
- **Two gaps side by side** make bands, clear in green (from 100 to 17 within 16 cells), muddy in blue. Too fine to be a boss's one idea: left out.

### How far one gets

What a player who reacts in 0.45 s covers from a standstill, with the ship's inertia, before the blow. A strike's half width,
plus 3 for the ship, must stay under it. One line of the trial checks it for every strike.

| Warning | 0.7 s | 0.8 s | 0.85 s | 0.9 s | 1.0 s | 1.2 s | 1.5 s |
|---|---|---|---|---|---|---|---|
| Cells | 19 | 33 | 40 | 47 | 63 | 94 | 143 |

So at 0.7 s only narrow things can fall (lanes of 32 at most); today's circles, 22 of radius, ask for 0.8 s. A strike on "all but a shelter"
(the Mandrake, 54) needs 1.5 s and a shelter within 140 cells.

### Smallest targets

Blue 13 cells, green 18, red 28 (or several side by side), violet 34 by 15 at close range, 50 wide if it moves. Every opening before a target: at least
10 for blue, 20 for green, 40 for red; for violet, nothing before it.

## 3. The ninety bosses

How to read them: **~** the waves themselves are the idea. Colors: b, g, r, v, in about the order they are broken. Blocks: the new ones first, then
those there are. The cost is the boss's own, once its blocks are there. Levels in **bold** are large (every fifth) or chapter bosses (every tenth).

The second table of each chapter says how it reaches who stands still, who hides, and who goes round it.

### Chapter 1, levels 1 to 10: One part, one color

| Level | Name | From | The idea | Body | Colors | Blocks | THE thing to understand | Cost |
|---|---|---|---|---|---|---|---|---|
| 1 | **The Cracked Bell** | object: a bell that cracks when rung at its own note | A great bell swings along its beam; one band for each cannon. | hangs, swings from side to side | b r | Arms; shots in rings | One band, one button: left for blue, right for red. | S |
| 2 | *Carcinos* | | *there already* | walks sideways | b g | | | |
| 3 | **The Weathercock** | object: vanes on roofs | Its arrow points where the squall will come through; its tail then lies open. | planted, turns | g b | Ground; wind, strikes | Off the arrow, round to the tail. | S |
| 4 | *The Bonnacon* | | *there already* | runs away | b g | | | |
| **5** | **The Night Train** | ghost trains, told of wherever there are rails | It runs on rails that light up before it; only its last carriage can be uncoupled. | chain on rails | b g r | Chain, Traces; rush | Cross behind it, and work from the tail. | M |
| 6 | *Ammout* | | *there already* | walks, charges | g r b | | | |
| 7 | **The Moth** ~ | animal | It flies to the last waves it felt: your shots call it, onto a lamp, or onto you. | flies | g b | Senses, Traces; shots that sway | It comes to your shots: choose where they land. | M |
| 8 | *The Ghost Net* | | *there already* | drifts | b g r | | | |
| 9 | **The Hydra of Lerna** | Greece, the same marsh as Carcinos | Blue cuts a neck; red must close the stump, or two grow. | planted, long necks | b r | Arms; grows back, lanes | One color cuts, the other closes. | M |
| 10 | *The Eagle* | | *there already* | flies, falls | b g r | | | |

| Level | Who stands still | Who hides | Who goes round |
|---|---|---|---|
| 1 The Cracked Bell | one body of each toll flies straight at them | the room is bare | the swing crosses their circle, wall to wall |
| 3 The Weathercock | the arrow comes round to them | a squall crosses the whole room | one squall in two is called ahead of them |
| 5 The Night Train | the next loop is drawn through where they stand | rails run along the walls too | one loop in two is run the other way |
| 7 The Moth | after 3 s of silence it comes to them | its dust falls wherever it passes | it cuts across to where they are going |
| 9 The Hydra of Lerna | the nearest head strikes along its lane | a neck reaches round any corner | the next head waits ahead of them |

### Chapter 2, levels 11 to 20: The right moment

| Level | Name | From | The idea | Body | Colors | Blocks | THE thing to understand | Cost |
|---|---|---|---|---|---|---|---|---|
| 11 | **The Claw Machine** | fairground | A claw hangs over the room; its shadow says where it will drop, and it only breaks on the ground. | hangs, drops | b g | Under, Ground; parts later | Watch the shadow, not the claw. | M |
| 12 | *The Sampo* | | *there already* | planted | b g r | | | |
| 13 | **Nian** ~ | China, the New Year's beast that fears red and noise | Red does not hurt it: it drives it off, its back turned. | runs, leaps | g b | Senses; rush | Red frightens it: use it to see its back. | M |
| 14 | *The Great Ear* | | *there already* | planted, turns | b g r v | | | |
| **15** | **Talos** | Greece, the man of bronze who walks round Crete | Too tall for the screen: all one sees is his two feet, stepping. | several: two feet | b r | Several, Under, Ground; plate, strikes | The foot that bears his weight is the one to hit. | L |
| 16 | *Bakunawa* | | *there already* | ring | b g r v | | | |
| 17 | **The Murmuration** ~ | animal: starlings at dusk | Sixteen birds fly as one shape, and the shape tells the attack; they break each other when they are close. | swarm | b g r | Swarm; blast of what breaks | Fire when they draw together. | M |
| 18 | *Humbaba* | | *there already* | planted | b g r v | | | |
| 19 | **The Hut on Hen's Legs** | Slavic tales | It always turns its back to who looks at it; a leg broken, one can outrun its turn. | walks, sits | b r | Poses, Senses; strikes | Break a leg, then be quicker than its turn. | M |
| 20 | *Ullikummi* | | *there already* | planted, grows | r v | | | |

| Level | Who stands still | Who hides | Who goes round |
|---|---|---|---|
| 11 The Claw Machine | the shadow follows them | it comes from above: nothing shelters | one drop in two is ahead of them |
| 13 Nian | it pounces on them | it goes round, the room is bare | it leaps to where they are going |
| 15 Talos | the next step lands on them | a step lands anywhere, walls or not | he steps ahead of them, then across |
| 17 The Murmuration | the arrow shape dives at them | the ring shape closes round them, with a gap | the wall shape sweeps the room |
| 19 The Hut on Hen's Legs | it hops onto them | it stamps a ring of ground, all round | it kicks behind it, where they come from |

### Chapter 3, levels 21 to 30: The way in

| Level | Name | From | The idea | Body | Colors | Blocks | THE thing to understand | Cost |
|---|---|---|---|---|---|---|---|---|
| 21 | **The Birdcage** ~ | object | A bird behind bars: only blue gets through the fine ones, green needs the wide side. | hangs, turns | b g | Grates; shots, lit | The finer the bars, the shorter the wave that passes. | S |
| 22 | **The Kelpie** | Scotland, the water horse | Who touches it is carried off to its pool; its bridle can only be reached from its back. | runs | b g | Pull, Traces; rush, drag | Let it take you, and break the bridle before the water. | M |
| 23 | **The Sea Urchin** | animal | All spines, which reflect; once it has shot them, it is bare until they grow. | rolls | g b | Poses; ring of shots, hardens | After the spines comes your turn. | S |
| 24 | **The Kite and its Reel** | object: fighting kites | What flies cannot be hurt; what holds it can, knot after knot. | several: a kite, a reel, a string | b g | Several, Ground; glides, lanes | Follow the string down. | M |
| **25** | **The Organ** ~ | instrument, and what pipes do to waves | A wall of pipes of three widths: each lets in its own color and shorter ones, and blows its lane. | wall | b g r | Wall-bound, Grates, Ground; lit in turn | The width of the mouth says the color. | M |
| 26 | **The Chess Machine** | the automaton of 1770, which hid a man | The floor is a board; the piece it lifts says which squares are struck. | planted at the far end | b g r | Ground; opens part by part | Read the piece, then find a square it cannot reach. | S |
| 27 | **Charybdis** | Greece | It swallows the sea, then gives it back: its throat only opens while it pulls. | whirlpool in the middle | g r | Pull; shots that curve | Go round with the water, never against it. | S |
| 28 | **The Hidebehind** ~ | lumberjacks' tales, North America | It keeps a tree between you and it, always: bounce a shot, or fell the trees. | walks, slips from tree to tree | b g | Senses, Plates; rush | It is never where you look: use the mirrors. | M |
| 29 | **Arachne** | Greece, the weaver | She only walks on her threads: cut the one she is on, and she falls on her back. | hangs on her web | b r | Moving walls, Senses; shots, plate | Cut the thread under her. | M |
| **30** | **The Ankou** | Brittany, the servant of death and his cart | The last dead becomes the Ankou: die here, and the next one drives with your ship on his cart, and fires as you did. | cart, two men beside it, then a man on foot | b g r | Several, Ground, Voice, Replay; lanes, sweeps | You hear the axle before you see the cart: off its way, then its wheels. | L |

| Level | Who stands still | Who hides | Who goes round |
|---|---|---|---|
| 21 The Birdcage | the bird spits at them through any side | the room is bare | the cage swings across their way |
| 22 The Kelpie | it gallops through them | its pools spread to the corners | it cuts their circle |
| 23 The Sea Urchin | it rolls onto them | spines bounce once off the walls | it rolls ahead of them |
| 24 The Kite and its Reel | the kite dives along a lane at them | the dive crosses the whole room | the string sweeps round and shoves them back |
| 25 The Organ | the lane they stand in blows next | no corner is out of the lanes | one goes back and forth: lanes light in both ways |
| 26 The Chess Machine | their square is always one of the squares | the board covers the room | a knight's move lands ahead of them |
| 27 Charybdis | the pull takes them in | the pull is felt everywhere | with the water, bodies come faster; against it, one slows down |
| 28 The Hidebehind | it comes one tree nearer each time | it is the one that hides; the trees are too thin for two | it changes sides, and leaps from the next tree |
| 29 Arachne | she lands on them from the next thread | she weaves across the corners first | a thread is laid across their way |
| 30 The Ankou | the cart comes through them | the scythe sweeps the walls too | he drives round the other way |

### Chapter 4, levels 31 to 40: Company

| Level | Name | From | The idea | Body | Colors | Blocks | THE thing to understand | Cost |
|---|---|---|---|---|---|---|---|---|
| 31 | **The Cadejos** | Guatemala and its neighbours, the two dogs of the night road | The black dog hunts; the white one walks beside you and stops what it fires, and what you fire. | several: two dogs | g b | Several, Senses; rush, shots | Stay near the white one, but not behind him. | M |
| 32 | **The Rat King** | Germany, rats tied by their tails | Six rats pull each its way: it goes where most of them pull, so choose whom to cut. | star of six, dragged | b g r | Arms, Poses; stunned by walls | Unbalance it, and it runs itself into the wall. | M |
| 33 | **The Caleuche** | Chiloé, Chile, the lit ship that sails under the sea | Its guns are on its sides, and it cannot turn on the spot; it sinks, and comes up elsewhere. | sails | b g | Under, Ground; fans | Stay ahead or astern, never abeam. | S |
| 34 | **The Storm Cloud** ~ | weather | It swallows waves; lightning takes the tallest thing near, and a rod that is struck rings. | flies, drifts | b g r | Voice, Fog, Ground; strikes | Bring the lightning to a rod under the cloud. | M |
| **35** | **The World Serpent** | Norse lands | Longer than the room: its coils rise and sink, and one never sees it whole. | chain, in and out of the ground | b g r | Chain, Under, Traces; shots, plate | The coils rise in order: be at the next one. | L |
| 36 | **The Magnets** | physics | Two halves that pull at each other through you; stuck together, they are open. | several: two halves | b r | Several, Pull; rush | Stand so that they meet: they stick. | M |
| 37 | **The Anthill** | animal | The ants bring back what you break, piece by piece, each in its color. | planted, with porters | b g r | Swarm; heals | Stop the porters, not the queen. | M |
| 38 | **The Dullahan** | Ireland, the rider who carries his head | He throws his head, which sees for him: meanwhile the body is blind, and open. | rides, head and body apart | b g | Several, Cunning, Senses; rush | When the head flies, go for the body. | M |
| 39 | **The Hermit Crab** | animal | Soft and naked between two shells: leave it none to go to. | walks, from shell to shell | b g r | Poses; rush, hangs on | Break the homes, not the guest. | M |
| **40** | **The Sown Phalanx** | Greece, the warriors of the dragon's teeth | A wall of shields walks the room; each covers the one on his left. | ranks of eight | b g r | Swarm, Moving walls, Ground; rush, plates | Begin at the end that nobody covers. | L |

| Level | Who stands still | Who hides | Who goes round |
|---|---|---|---|
| 31 The Cadejos | the black dog pounces | the white dog moves on, the shelter goes with him | the black dog waits ahead |
| 32 The Rat King | it is always dragged toward them | the rats at the rim bite round corners | cut unevenly, it spins into their way |
| 33 The Caleuche | it comes up beside them, guns first | broadsides sweep the room by lanes | it dives and crosses their circle |
| 34 The Storm Cloud | lightning falls on them | a rod draws the lightning: near it is no shelter | the cloud drifts across, one bolt in two ahead |
| 35 The World Serpent | a coil rises under them | venom runs along the walls | the head comes up on the far side of their circle |
| 36 The Magnets | both rush at them | the pull brings them out | the halves turn round them, one each way |
| 37 The Anthill | soldiers come for them | ants go everywhere | the lines of ants cross their circle |
| 38 The Dullahan | the head comes back through them | the head sees round corners | it curves round, ahead of them |
| 39 The Hermit Crab | it drags its shell over them | it throws its shell's spines everywhere | it runs to the shell ahead of them |
| 40 The Sown Phalanx | the line marches on them | the line is as wide as the room, but for one way round | the line wheels to meet them |

### Chapter 5, levels 41 to 50: The beat

| Level | Name | From | The idea | Body | Colors | Blocks | THE thing to understand | Cost |
|---|---|---|---|---|---|---|---|---|
| 41 | **The Metronome** ~ | object | It can only be hurt on the beat, and its weight sets the beat. | planted, one long arm | b g | Beat, Arms; sweeps, strikes | Fire in time. | M |
| 42 | **The Bulgasari** | Korea, the beast that eats iron | Each block of iron it eats becomes a plate on its back: starve it. | walks, grows | r g b | Poses, Senses; rush, plates | Break the iron before it gets there. | M |
| 43 | **The Crystal Goblet** ~ | object: the glass broken by a voice | It forgets every blow unless the note is held. | slides on the ground, shoved by what it hears | b g | Held, Push; rings of shots | Never let the note drop. | S |
| 44 | **The Grootslang** | South Africa, half elephant, half snake, in its cave of gems | Hit, it drops gems, and goes back for each one of them. | chain behind an elephant's head | g b | Chain, Senses; rush, stunned | Its greed turns its head: strike then. | M |
| **45** | **The Great Clock** | object | Two hands sweep the whole room and never stop; the hour that is lit is the one to hit. | planted, two hands | b g r | Arms, Beat, Ground; lit in turn | Go round with the hands. | L |
| 46 | **The Tarasque** ~ | Provence, tamed by a voice | Red calms it, blue wounds it, and both at once do neither. | walks, six legs | r b | Held, Traces; rush | Calm it, then strike, in turn. | S |
| 47 | **The Telegraph** ~ | machine of the 19th century | A light runs along the wires: the post it reaches opens for a beat, and strikes on the next. | planted posts and wires | b g | Beat, Wall-bound, Ground; lit | Be there before the message. | M |
| 48 | **The Fireworks Barge** ~ | river festivals | Its shells hang over it before they fly: broken there, they burst on it. | drifts | b g r | Cunning, Voice; shots that wait | Break its shells before they leave. | S |
| 49 | **The Cicada** ~ | animal | It leaves empty shells that look like it; the true one is where the waves come from. | several that look alike | b g | Voice, Several; glides, shots | The one that sings is the one. | M |
| **50** | **The Conductor** ~ | music | Four desks play round the room; he points before they do, and they only break as they play. | planted among his desks | b g r v | Beat, Several, Wall-bound; lit, exchangers | Look at the baton, not at the desks. | L |

| Level | Who stands still | Who hides | Who goes round |
|---|---|---|---|
| 41 The Metronome | the arm comes over them every other beat | the arm reaches every wall | the arm goes both ways |
| 42 The Bulgasari | between two meals it charges them | it eats what one hides behind | it charges ahead of them |
| 43 The Crystal Goblet | it slides to them, singing | the room is bare | held shots need a steady aim: the rings make them weave |
| 44 The Grootslang | the trunk strikes along a lane | its tail comes in behind them | head and tail shut the circle, one gap left |
| 45 The Great Clock | a hand comes every few seconds | the hands reach every wall | the two hands go at two paces: one is caught up |
| 46 The Tarasque | it charges | its burning breath stays on the ground, corners first | it turns within its own length |
| 47 The Telegraph | the message ends where they stand | lanes between posts cover the room | messages run both ways round |
| 48 The Fireworks Barge | a shell bursts over them | shells burst past any cover | it drifts to the middle of their circle |
| 49 The Cicada | all of them dive at them in turn | an empty shell falls on hiding places | the true one goes against their way |
| 50 The Conductor | the desk nearest to them plays next | four sides fire | he points ahead of them |

### Chapter 6, levels 51 to 60: Ground and tide

| Level | Name | From | The idea | Body | Colors | Blocks | THE thing to understand | Cost |
|---|---|---|---|---|---|---|---|---|
| 51 | **The Sorting Floor** | warehouses | The floor carries everything to its mouth: a switch turns the belt, and sends its parcels back. | wall, with a belt for a tongue | b g | Pull, Push, Wall-bound; shots, plate | Send it what it sends you. | M |
| 52 | **Namazu** ~ | Japan, the catfish under the earthquakes | It swims under the floor; a stone, pushed by waves onto its head, holds it still. | under the floor | g b | Under, Push, Ground; strikes | Push the stone where it will come up. | M |
| 53 | **The Tornado** | weather | It wears a ring of wreckage of three colors, and its eye is calm. | wanders, turning | b g r | Pull, Swarm, Arms; shots that curve | The safe place is the middle. | M |
| 54 | **The Mandrake** | Europe, the root that screams when pulled up | It draws breath, then screams at all it sees: be behind a stone. | planted, pulls itself up | g r | Ground, Under; strikes, hangs on | When it draws breath, put a stone between you. | S |
| **55** | **The Kraken** | Nordic seas | Eight arms come up through the floor, and all of them point to where it is. | arms, the body unseen | b g r | Under, Arms, Fog; sweeps, plate | The arms give it away. | L |
| 56 | **The Boulder of Sisyphus** ~ | Greece | The room slopes, and it rolls down at you: push it back up, three times. | rolls | b g r | Push, Pull, Tint; rush, stunned | It is not broken, it is pushed. | M |
| 57 | **Antero Vipunen** | Finland, the giant one is swallowed by | One is inside him: the room breathes, and the ribs open as it swells. | room, alive | g r | Moving walls, Traces, Beat; opens and shuts | Fire as he breathes in. | M |
| 58 | **The Oil Slick** ~ | pollution of the seas | It is only a puddle that spreads: cut it into pieces, the small ones dry up. | spreads on the ground | r g | Traces, Push, Poses; drag, grows | Cut it, do not chip at it. | L |
| 59 | **The Scrap Press** | machine | Two jaws close on the room, block by block; scrap in the right place jams them. | jaws, two walls that close | b g r | Moving walls, Push; later, stunned | Jam it with its own scrap. | M |
| **60** | **The Gates of Ys** | Brittany, the drowned city | The sea stands behind three gates, and comes through in turn: hit a gate while it holds the water. | wall, as long as two rooms | b g r | Wall-bound, Pull, Moving walls; wind, lit | High ground first, then the gate that strains. | L |

| Level | Who stands still | Who hides | Who goes round |
|---|---|---|---|
| 51 The Sorting Floor | the belt takes them in | the belts run along the walls too | belts go opposite ways: one is always against |
| 52 Namazu | cracks open under them | cracks run to the walls | it comes up ahead of them |
| 53 The Tornado | it wanders toward them | the pull brings them out | its wreckage turns against them |
| 54 The Mandrake | in the open, the scream always lands | the stone one hid behind cracks: another next time | roots come up on the way from stone to stone |
| 55 The Kraken | an arm falls where they stand | arms come up along the walls | two arms sweep to meet each other, a gap between |
| 56 The Boulder of Sisyphus | it rolls at them | it breaks the ledges | it bounces off the walls ahead of them |
| 57 Antero Vipunen | the walls come to them | bile runs down to the hollows | the tide of bile goes round the other way |
| 58 The Oil Slick | it spreads toward them | it fills the corners first | it closes the circle unless it is cut |
| 59 The Scrap Press | the jaws come | each jaw leaves its gaps in the open, not in the corners | the way round is shut half of the time |
| 60 The Gates of Ys | the tide sweeps the low ground | the tide goes round everything but the high ground | the tide turns |

### Chapter 7, levels 61 to 70: Echoes

| Level | Name | From | The idea | Body | Colors | Blocks | THE thing to understand | Cost |
|---|---|---|---|---|---|---|---|---|
| 61 | **The Ninki Nanka** ~ | the Gambia river | Who meets its eyes is struck; its image in a mirror does no harm. | crawls, long | b g | Chain, Senses, Plates; strikes | Look at it in the mirrors. | M |
| 62 | **The Lyrebird** ~ | animal, Australia, which copies any sound | It plays back your last shots: their colors, and their rhythm. | walks, dances | b g r | Replay, Voice; shots | Fire little, before it sings. | M |
| 63 | **The Tuning Forks** ~ | physics | Two forks: hit the one within reach, and the other answers. | planted, two of them | b g r | Voice, Held; lit, rings | Things of one note answer each other. | M |
| 64 | **The Fencing Master** ~ | sport | He parries the last color he saw: change it, then lunge. | walks, lunges | b g r | Tint, Senses; rush, reflects | Never the same color twice. | S |
| **65** | **The Looking Glass** ~ | an old idea: the world on the other side | A mirror cuts the room; your reflection moves and fires as you do, from behind the boss. | slides along the glass | g r | Replay, Plates; rush, armor in front | Put it between you and your reflection. | L |
| 66 | **The Prism** ~ | optics | Blue in, green out; green in, red out; red in, violet out: feed each face with what the last one gives. | planted, turns | b g r v | Plates, Arms; exchangers, turns | One face feeds the next. | M |
| 67 | **The Snail of the Margins** ~ | medieval books, where knights lose to snails | So slow, and all shell: the waves must go in by the mouth and round to its heart. | crawls, very slowly | b g | Grates, Traces; shots, drag | Fire into the shell's mouth. | S |
| 68 | **The Copier** | office machine | It scans the room, then prints what you did there, three times. | planted against a wall | b g | Replay, Ground, Traces; shots, plate | Be still, or be elsewhere, when the light goes by. | M |
| 69 | **The Rumor** | abstract | It goes from mouth to mouth, and grows each time it is told. | several heads round the room | b g r | Cunning, Several, Tint; shots | Stop it while it is small. | M |
| **70** | **Narcissus** ~ | Greece, and Echo is who you play | He calls a color; repeat it at once, as Echo does, and he turns from the pool. | walks round his pool | b g r v | Senses, Voice, Plates; exchangers, shots | Be Echo: repeat what he says. | L |

| Level | Who stands still | Who hides | Who goes round |
|---|---|---|---|
| 61 The Ninki Nanka | its look comes round to them | it follows any noise into a corner | its tail shuts the way behind |
| 62 The Lyrebird | what it plays back flies at them | it comes and dances in front of them | it plays back shots where they were going |
| 63 The Tuning Forks | the free fork strikes the ground at them | the two of them see the whole room | between them runs a lane that lights up |
| 64 The Fencing Master | he lunges at them | he comes; the room is bare | he steps in to cut them off |
| 65 The Looking Glass | it charges along the glass | no cover on either side | its charge crosses both halves |
| 66 The Prism | light sweeps over them | the beams bounce off the walls | it turns faster than they do, then the other way |
| 67 The Snail of the Margins | it gets there in the end, and its slime before it | its slime runs along the walls | slime shuts the circle a little more each turn |
| 68 The Copier | the light, then a print, falls on them | the light goes over the whole room | the prints run their circle after them |
| 69 The Rumor | the last mouth tells it to them | the heads are on every side | it is told ahead of them |
| 70 Narcissus | his reflection comes out at them | he sees the whole room in the pool | he goes round against them |

### Chapter 8, levels 71 to 80: What cannot be seen

| Level | Name | From | The idea | Body | Colors | Blocks | THE thing to understand | Cost |
|---|---|---|---|---|---|---|---|---|
| 71 | **The Anglerfish** ~ | animal of the deep | In the dark, only waves show it; the light one sees is its bait. | swims in the dark | b g | Dark, Senses; rush | The light is the bait: look for the teeth with your shots. | M |
| 72 | **The Haar** ~ | sea fog of the North Sea coast | The fog eats waves: go in, close, to be heard. | drifts, fog around a core | g r | Fog, Under; drag, strikes | In fog, only what is near counts. | M |
| 73 | **Argus** ~ | Greece, the giant of a hundred eyes | Awake, an eye strikes and can be hurt; a long note sends the others to sleep. | planted, eyes all over | b g r | Held, Senses, Ground; lit, lanes | Put some to sleep, hurt the others. | M |
| 74 | **The Librarian** | libraries | Every shot makes noise, and she only bears so much of it. | walks between her shelves | b r | Senses, Moving walls, Muffle; strikes | Count your shots. | M |
| **75** | **The Lighthouse** | sea | The room is dark but for its beam; the lamp only opens toward whom it lights. | planted, a beam that turns | b g r | Dark, Arms, Ground; strikes, plate | Be seen, fire, and be gone. | M |
| 76 | **The Chameleon** | animal | It takes the color of the ground it stands on: lead it onto yours. | walks, darts its tongue | b g r | Tint, Cunning; lanes | It has the color of where it is. | S |
| 77 | **The Bat** ~ | animal | It sees by its cries: a ring goes out, and what it touches is struck; noise of your own blinds it. | flies in the dark | b g | Dark, Voice, Senses; strikes | Answer its cry with yours. | M |
| 78 | **The Shadow** ~ | one's own | It does what you did three seconds ago: use it to be in two places at once. | mimics the player | b g r | Replay, Held; shots, parts on two sides | Fire here, then there: both at once. | M |
| 79 | **The Star-nosed Mole** | animal | It feels you move through the ground: move, then be elsewhere. | under the ground, comes up | r b | Under, Senses, Moving walls; strikes, stunned | It comes up where you last moved. | S |
| **80** | **The Blackout** ~ | power cuts | What is dark is its own; what is lit can be hurt: keep the lamps on. | shapeless, in the dark of two rooms | b g r v | Dark, Poses, Voice; lit, exchangers | Hold the light. | L |

| Level | Who stands still | Who hides | Who goes round |
|---|---|---|---|
| 71 The Anglerfish | it comes for who stands still | the dark hides nobody from it | a second light, ahead of them |
| 72 The Haar | the fog settles on them | fog fills the corners | hooks come out of the fog ahead |
| 73 Argus | every open eye draws a lane to them | eyes are on all sides | eyes open one after the other, ahead of them |
| 74 The Librarian | she comes to who loiters | she moves the shelves | a shelf slides across the way |
| 75 The Lighthouse | the beam stops on them, then strikes | rocks cast a shadow, and crumble | the beam turns back |
| 76 The Chameleon | the tongue takes a lane to them | the tongue bounces off one wall | it stays ahead, on the wrong color |
| 77 The Bat | the ring always reaches them | behind a post the ring is broken, but it flies on | the ring is faster than they are |
| 78 The Shadow | it catches them up | it knows the way | it runs their circle behind them |
| 79 The Star-nosed Mole | quiet for 2 s, it sniffs them out | its mounds rise in the corners | it digs ahead of the noise |
| 80 The Blackout | the lamp above them goes out | the dark begins in the corners | lamps go out ahead of them |

### Chapter 9, levels 81 to 90: Colors that lie

| Level | Name | From | The idea | Body | Colors | Blocks | THE thing to understand | Cost |
|---|---|---|---|---|---|---|---|---|
| 81 | **The Transformer** ~ | machine | It hums in red: near it, blue makes green, and green makes nothing. | planted, arcs | g b | Voice, Arms; lanes, plate | Its hum mixes with your shots: count it in. | M |
| 82 | **Twrch Trwyth** | Wales, the boar hunted across a whole country | It never fights, it runs, over two rooms; its seven piglets cover it. | runs across two rooms | b g r | Swarm, Traces; flees, rush | Do not follow it, cut it off. | M |
| 83 | **The Mantis Shrimp** | animal, the fastest blow there is | Each blow lands twice: the fist, then the bubble. | darts | b g | Ground, Cunning; rush, strikes | Do not go back where it has just struck. | S |
| 84 | **The Roc** | sailors' tales of the Arabian Nights | Out of reach in the sky; threaten its egg and it lands. | flies high, lands | b g | Under, Senses, Pull; strikes, wind | It lands for its egg. | S |
| **85** | **The Fox of the Northern Lights** ~ | Finland, whose tail sweeps up the sky's fires | Its tail leaves curtains of color, and a shot changes as it goes through. | runs, leaving curtains | b g r | Voice, Traces, Tint; glides, rush | Fire through its own colors. | L |
| 86 | **The Magpie** | folklore of thieves | It flies off with one of your two voices: get it back. | flies, steals | b g r | Muffle, Senses; glides, shots | One cannon left: hunt it with that one. | M |
| 87 | **The Strangler Fig** ~ | plant | It holds a living tree: free it, without hurting it. | planted, wraps a host | b | Moving walls, Grates, Traces; grows, heals | Hurt only what holds, not what is held. | M |
| 88 | **The Standing Wave** ~ | abstract: a string between two walls | It swings all across the room, but for its nodes: stand there, hit the bellies. | string from wall to wall | g b | Chain, Beat, Wall-bound; sweeps | It never moves at its nodes. | M |
| 89 | **The Slot Machine** | fairground | Three reels: you are the one who stops them, and so chooses what comes. | planted against a wall | b g r | Tint, Beat, Muffle; shots, lanes | Three of a kind opens it. | S |
| **90** | **The White Noise** ~ | abstract | It hisses in all colors at once, and nothing reads right: put a grate between it and your target. | fills the room | b g r | Voice, Grates, Push; rings, grows | Make yourself a quiet place. | L |

| Level | Who stands still | Who hides | Who goes round |
|---|---|---|---|
| 81 The Transformer | an arc finds the nearest thing | arcs jump from wall to wall | arcs turn both ways |
| 82 Twrch Trwyth | the piglets come for them | piglets find a way anywhere | it turns back at the end of the room, head down |
| 83 The Mantis Shrimp | the fist lands on them | the bubble goes round corners | fist where they are, bubble where they go |
| 84 The Roc | its shadow stops over them | it drops rocks over any cover | its wings blow against them |
| 85 The Fox of the Northern Lights | it runs through them | curtains close off the corners, and drift | it doubles back |
| 86 The Magpie | it swoops on them | it finds what shines anywhere | it cuts in from the side |
| 87 The Strangler Fig | roots come up under them | roots grow along the walls | roots grow across the way, and are cut |
| 88 The Standing Wave | nodes shift with each new note | it reaches from wall to wall | there is no way round, only through a node |
| 89 The Slot Machine | a bad line always strikes them | coins bounce | coins come from both sides |
| 90 The White Noise | the hiss grows where they are | behind a grate is quiet, not safe | the quiet places move |

### Chapter 10, levels 91 to 100: Everything

| Level | Name | From | The idea | Body | Colors | Blocks | THE thing to understand | Cost |
|---|---|---|---|---|---|---|---|---|
| 91 | **The Washing Machine** | machine | When the room spins, all goes to the wall; when it stops, all falls back. | room that spins | b g | Pull, Arms, Moving walls; shots that curve | Go in when it stops, out when it spins. | M |
| 92 | **The Sphinx** | Greece | It asks about the bosses you have beaten; the ground is the answer. | sits, leaps | b g r | Poses, Muffle, Ground; rush, strikes | What did you learn on the way? | S |
| 93 | **The Debris Ring** | orbits crowded with wreckage | All you break stays up there, and comes round again. | ring of satellites | b g r | Swarm, Cunning; ring of shots | Break little, break in the right order. | M |
| 94 | **The Candle** | object | Nothing beats it, it burns down: last as long as it does, and keep its flame low. | planted, burning down | r b | Dark, Traces, Fog; wind, strikes | Outlast it. | M |
| **95** | **The Ship of Theseus** | an old riddle, told by Plutarch | Each plank you break is nailed onto a second ship. | two ships, planks from one to the other | b g r | Several, Poses; fans, balance | Never finish one before the other. | L |
| 96 | **The Mosquito** ~ | animal | The smallest of all, and nothing hits it in flight: stand still, let it land, then be quick. | flies, tiny | b | Senses, Voice; stings | Be the bait. | S |
| 97 | **The Door** ~ | the game itself | The last door of a hundred, and it bites: its lights are its life. | wall, goes from side to side | b g r v | Wall-bound, Held, Moving walls; triggers, exchangers | You have opened a hundred of them. | M |
| 98 | **The Chord** ~ | abstract | Four voices, four colors: all of them within the same breath. | several voices | b g r v | Held, Beat, Several; lit, exchangers, rings | Leave none ringing alone. | M |
| 99 | **The Other Echo** ~ | who you are | It has your two cannons, your speed, your five points, and your habits. | flies as the player does | b g r | Replay, Senses, Cunning; shots | Its heads close their eyes when they reload. | M |
| **100** | **The Silence** ~ | abstract | It swallows every wave, and has taken a color from each part of the way: give them back, all at once. | fog that fills two rooms | b g r v | Fog, Voice, Muffle, Dark, Tint; lit, exchangers, all sorts | It cannot be fought in silence. | L |

| Level | Who stands still | Who hides | Who goes round |
|---|---|---|---|
| 91 The Washing Machine | the spin takes them | the wall is where the washing lands | it spins the other way |
| 92 The Sphinx | no answer is a wrong answer | the wrong answers cover all but one place | answers move as they are given |
| 93 The Debris Ring | the ring draws in on them | what flies comes from all sides | it turns against them |
| 94 The Candle | wax runs toward them | smoke fills the corners, and hides the wax | wax falls ahead of them |
| 95 The Ship of Theseus | both ships fire at them | one on each side | they sail opposite ways |
| 96 The Mosquito | it lands, then bites: that is the moment | one hears it everywhere | it never lands on who moves, and grows bolder |
| 97 The Door | its two leaves shut on them | it opens in any wall | it comes out ahead of them |
| 98 The Chord | each voice sends its ring in turn | rings come from four sides | voices change places |
| 99 The Other Echo | it aims at them | it comes round to them | it circles the other way |
| 100 The Silence | it closes on them | it is thickest in the corners | it is everywhere but where there is noise |

### Notes on some of them

- **31, the Cadejos.** The white dog is a friend: a white body that walks 40 cells from the player, on the black dog's side. It must never hem the player in.
- **34, the Storm Cloud.** The rods are the weapon: struck, a rod sends out its color all around, and the cloud's core above it takes it. Shots alone do nothing: the cloud eats them.
- **50, the Conductor.** The violet desk is the great drum: it opens last, before two exchangers fixed to the walls, as in the Great Ear's room.
- **54, the Mandrake.** The only boss where hiding is asked for. It is fair only if a stone is always within 140 cells, and if the ground shows the shadows that are safe.
- **65, the Looking Glass.** The reflection fires real waves, from the mirrored place: a second player driven by the same inputs. On the glass itself both add up.
- **70, Narcissus.** Who one plays is called Echo: this is her fight. He calls with a wave of a color and a sign (for color-blind players); one has 1.2 s to answer.
- **78, the Shadow.** Two targets on two sides, that both must be hit within half a second: first fire at one, be at the other three seconds later.
- **81, the Transformer.** It must have no red part in the open: its own hum would wear it. Its green ones are guarded from both cannons together by the hum itself, which pulls them past green.
- **87, the Strangler Fig.** The tree is green, the fig is blue: holding both buttons hurts the tree. If the tree breaks, the fig wins back half its strength, and a new one stands. Nobody loses for it.
- **92, the Sphinx.** Three outlines on the ground, one question: "which one broke to red last?" It only asks about bosses this player has met.
- **94, the Candle.** The hardest to get right: 75 s without a target is long. Blue breaks the drops of wax, red blown at the flame lowers it, and a low flame burns down faster.
- **96, the Mosquito.** The only one where standing still is the way. Its bite comes 0.9 s after it lands, and it lands beside, never on, the player.
- **100, the Silence.** Fog that fills two rooms; four hearts, one of each color, hum when they are found. Each one lit clears a quarter of the fog, for a while. All four within ten seconds,
  and the music, which this fight began without, comes back a layer at a time.

### Kept out, on purpose

- **Gods and spirits people pray to or fear today**: Hindu gods and their mounts, Shinto kami, the orisha, the taniwha of the Maori, the Rainbow Serpent, the wendigo and the
  skinwalkers, the Virgin's or the saints' own figures (the Tarasque is the beast of the feast, without the saint), Leviathan, and the golem, whose word is a holy one.
- **Creatures that are more recent than they look, or known by one work**: the giant skeleton of Japanese picture books (1960s), statues that move when one looks away, a centipede that splits in two when it is shot.
- **To check by the artist before drawing**: the Ninki Nanka's mirror (told by travelers' reports; I give it from memory), the Cadejos (many versions, some of them religious), the Caleuche (still told in Chiloe). All
  sources given here are from memory: the artist checks each one, as for the first ten.


## 4. The first twelve, in full

They are the ten empty levels of today's adventure (1, 3, 5 ... 19), then two of
the third chapter. Built in the order given in part 2, they pay for eleven new
blocks; the ten first alone give every one of today's twenty levels its boss.

Common to all: a hull of 5, a win in 40 to 90 s, every warning within the table
of "How far one gets" (part 2). Strengths are left out: they are set by the trial
bots, so that a fight lasts as long as said, not guessed here. "Front" is the side
toward the way in. Speeds are in cells a tick (the player: 0.9).

### Level 1. The Cracked Bell

- **Idea.** A great bell swings along its beam. Its lip is blue, its shoulder red:
  one band for each cannon.
- **Inspiration.** Real bells do crack when they are struck too hard on their own
  note, which is this game in one object. Mine: the two bands, and the crack that
  runs from one to the other.
- **Fight.** It swings along the long side of the room, as a pendulum: slow at both
  ends, 0.4 at the middle, 6 s there and back. It shoves whoever is in its way,
  without wounding. At each end it tolls: a ring of 10 bodies, blue, that hang for
  0.5 s then fly at 0.5, one of them straight at the player.
- **Stages.** 1: both bands whole; either can be first. 2: one broken, the crack
  shows, it swings a quarter faster. The second band broken, it splits and falls.
- **Weak points.** Lip, blue, 78 x 14, from the front and the sides. Shoulder,
  red, 60 x 28, from behind and the sides. Both show from the start.
- **To understand.** One band, one button. Holding both buttons is not better:
  on red it ruins the shot.
- **Stands still / hides / circles.** One body of each ring is for them; the room
  is bare; the swing covers the room's width but for a 20-cell way at each end.
- **Shape.** 78 x 84, seen from the side as if it swung toward us, symmetrical.
  The beam is drawn on the ground only.
- **Exists.** Ring of shots (Humbaba's roar), moving parts pushing the player.
- **Missing.** The kit; Arms in its simplest form, a body on a set swing.
- **To measure.** That a player who only holds the left button does not win (the
  lesson would be lost), and that a ring of 10 is dodged by 9 beginners' bots of
  10 (reaction 0.6 s, here only). Cost: **S**.

### Level 3. The Weathercock

- **Idea.** Its arrow points where the squall will come through; at that moment its
  tail is still, and open.
- **Inspiration.** The cocks on roofs, that turn to face the wind. Mine: the one
  that calls it instead of obeying it.
- **Fight.** Planted in the middle, it turns after the player at 0.009 radians a
  tick (4 s a turn). Then it stops, creaks for 1 s, and a squall goes down the
  lane the arrow points at, 44 cells wide, wall to wall: it pushes for 1 s, and what
  it carries strikes at its first instant. It stays still for 2 s more. Every other
  squall, it stops ahead of where the player is going.
- **Stages.** 1: arrow and tail. 2: the tail fan broken, the comb is bare, and two
  squalls cross at right angles.
- **Weak points.** Tail fan, green, 40 x 36. Then the comb, blue, 24 x 18, over
  the hub.
- **To understand.** Off the arrow, round to the tail. Green asks for both
  buttons, as the back of Carcinos did a level before.
- **Stands still / hides / circles.** The arrow comes to them; a squall crosses the
  whole room; at 70 cells a player goes round faster than it turns, so one squall in
  two is called ahead, and the tail drops a feather (blue, slow) every 0.8 s on who
  follows it.
- **Shape.** 118 x 40 (arrow white 40 long, body 36, tail 40), turned as Bakunawa
  is, cell by cell.
- **Exists.** Turning drawings (`turned_by`), wind (the Eagle's), strikes in
  circles, feathers.
- **Missing.** Ground: a strike shaped as a lane. Its half width, 22 and the player's
  3, is well under the 60 cells one gets away in 1 s.
- **To measure.** That going from the lane to the tail (half a turn at 70 cells: 220
  cells, 1.4 s) leaves a second of fire. Cost: **S**.

### Level 5. The Night Train (large)

- **Idea.** It runs on rails that light up before it. Only its last carriage can be
  uncoupled.
- **Inspiration.** Phantom trains are told of wherever there are railways; no one
  in particular. Mine: the rails that draw themselves, the fight from tail to head.
- **Fight.** Rails appear on the ground, a loop in the room, 1.2 s ahead of the
  engine. The engine wounds in front; the carriages shove. Two loops, then it slows
  for 3 s, as in a station: the time to fire. Then new rails, through where the
  player is.
- **Stages.** Five carriages: blue, green, red, blue, green, from the tail. Each one
  gone, it is shorter and goes faster, 0.6 to 1.0. The last gone, the engine runs
  backward: its firebox, red, comes first.
- **Weak points.** The last carriage only; the others reflect (sheltered). Then
  the firebox, red, 30 x 28.
- **To understand.** Cross behind it, and work from the tail.
- **Stands still / hides / circles.** The next loop goes through them; rails run 20
  cells from the walls, so along them too; one loop in two is run the other way.
- **Shape.** An engine 28 x 46, five carriages 26 x 36, 16 cells apart: the ship
  passes between two of them. 300 cells long in all.
- **Exists.** Rushes, sheltered parts.
- **Missing.** Chain (each body follows the path of the one before, 16 directions
  drawn ahead of time), Traces (rails: drawn, harmless).
- **To measure.** Never shut in: inside a closed loop, the gaps between carriages
  are the way out, and it never stops as a ring. Ticks: 5,600 cells of wall that
  shift nearly every tick, when Bakunawa shifts as many every tenth: the first thing to
  time. Too slow, it goes two cells every other tick. Cost: **M**.

### Level 7. The Moth

- **Idea.** It flies to the last waves it felt. One's shots call it: onto a lamp,
  or onto oneself.
- **Inspiration.** Moths and lamps. Nothing else.
- **Fight.** Three lamps stand in the room. It flutters at 0.6 toward the place it
  last felt a strong wave, which is mostly where a shot lands. It sheds dust as it
  goes: yellow patches 30 cells across, that burn who stays in them after 0.9 s,
  and are gone after 5 s. Fire at a lamp, of its color: it lights for 6 s, and the
  moth settles on it for 4, wings flat.
- **Stages.** 1: two green wings, open to fire from above all along, twice as weak
  when it is settled. 2: no wings, it crawls, quicker to turn; its body, blue, is
  bare only on a lamp. Each lamp can be lit twice.
- **Weak points.** Wings, green, 44 x 50 each. Body, blue, 16 x 44.
- **To understand.** It comes to your shots: choose where they land.
- **Stands still / hides / circles.** After 3 s without a wave it comes to the
  player; dust falls everywhere it goes; it cuts across a circle, straight at where
  the last shot landed, which is ahead.
- **Shape.** 104 x 58, symmetrical, two poses: open and shut.
- **Exists.** Lamps are triggers that go off again; swaying flight as the net's.
- **Missing.** Senses: where the strongest wave was felt in the last second, read
  every 6 ticks on a grid of 12 cells. Traces: ground that burns.
- **To measure.** That it can be led on purpose: 8 bots of 10 bring it to a lamp
  within 6 s. If it reads the player's own muzzle instead of the shot's end, ignore
  60 cells round the ship. Cost: **M**.

### Level 9. The Hydra of Lerna

- **Idea.** Blue cuts a neck. Red must close the stump, or two heads grow.
- **Inspiration.** Apollodorus, *Library*, 2.5.2, the same page as Carcinos: Iolaus
  burns the stumps while Heracles cuts. Mine: one cannon for each of them.
- **Fight.** Planted against the far wall. Three necks swing in front of it over
  120 degrees. The head nearest to the player draws back for 0.9 s, then strikes a
  lane 24 cells wide, 130 long. A neck cut leaves a stump that glows; after 6 s it
  splits into two thinner necks. Five at most.
- **Stages.** One for each stump closed. The last neck strikes twice in a row.
- **Weak points.** Necks, blue, 16 cells wide. Stumps, red, 30 x 28, set forward on
  the body so that a long wave finds them.
- **To understand.** One color cuts, the other closes. Cutting all three at once
  is how one loses.
- **Stands still / hides / circles.** The head strikes at them; a neck bends at two
  joints and reaches both front corners; there is no going round it (it holds the
  wall), and from side to side the next head waits ahead.
- **Shape.** Body 120 x 50 on the wall; necks 16 x 84 in two pieces, head 26 x 28,
  white. All within 120 x 134 at full reach.
- **Exists.** A part that comes later or grows back (Ammout), part under another.
- **Missing.** Arms: a piece hung on a joint, that turns; lanes from Ground.
- **To measure.** Red on a stump at 60 to 100 cells: closed in about 3 s of held
  fire, half of the time given. Too slow, the fight cannot be won: the first thing to
  try. Cost: **M**.

### Level 11. The Claw Machine

- **Idea.** A claw hangs over the room. Its shadow says where it drops, and it only
  breaks on the ground.
- **Inspiration.** The fairground machine that never lets go of anything. Mine: the
  player is the toy.
- **Fight.** The shadow slides after the player at 0.7, on two axes, one after the
  other, with the machine's jerks. It stops, the ring under it fills for 1 s, the
  claw drops. On the ground it is stuck for 2.5 s. Missed, it takes a plush or a
  gift box from the pile instead: next time it drops that first, which rolls and
  bounces once (green).
- **Stages.** 1: three prongs, blue; each one broken leaves a side of the ring
  open. 2: no prongs, the motor hangs low, green; it drops twice in a row.
- **Weak points.** Prongs, blue, 16 x 34 each. Motor, green, 34 x 34.
- **To understand.** Watch the shadow, not the claw.
- **Stands still / hides / circles.** The shadow stops on them; it comes from
  above; one drop in two is ahead.
- **Shape.** 84 x 84 on the ground, prongs open; in the air, only its shadow and its
  cable, which waves cross.
- **Exists.** `drop_from_above` (Humbaba's trunks) nearly does it.
- **Missing.** Under, in its simplest form: a body out of the waves' reach, a
  shadow, a landing.
- **To measure.** The zone it drops on: 32 cells of radius and the player's 3, against
  60 in 1 s. Whoever is caught between the prongs has a way out as wide as a side.
  Cost: **M**.

### Level 13. Nian

- **Idea.** Red does not hurt it: it drives it off, its back turned.
- **Inspiration.** The beast of the Chinese New Year, that fears red, light and
  noise. A tale of a feast, with a beast that is chased away in it: the fight does
  just that. Drawn from the old descriptions, not from a dance troupe's costume.
- **Fight.** It prowls at 60 to 90 cells, crouches (0.9 s), leaps on the player.
  A red wave it feels makes it bolt to the far side, its back open, for 1.8 s.
  Three times within 10 s and it gets used to it: it shakes its head, and the
  next one does nothing.
- **Stages.** 1: tail, blue, then back, green. 2: under half its strength, two leaps
  in a row; red still works, but only as it crouches.
- **Weak points.** Tail, blue, 14 x 34. Back, green, 46 x 44. The head and mane are
  white, with red drawn on them as a detail only, no red part: nothing to break.
- **To understand.** Red frightens it: use it to see its back.
- **Stands still / hides / circles.** It leaps on them; the room is bare; it leaps
  where they are going one time in two.
- **Shape.** 62 x 104, head down, symmetrical. Turns as Ammout does.
- **Exists.** Ammout's walk and charge, a landing as a strike.
- **Missing.** Senses: which color a boss feels, and how strongly.
- **To measure.** That red, wide as it is, does not make it bolt by accident all
  the time: it must take in as much as an exchanger does to charge. Cost: **M**, and
  S once the Moth is done.

### Level 15. Talos (large)

- **Idea.** He is too tall for the screen: all one sees of him is two feet of bronze,
  stepping. Only the foot that bears his weight can be hurt.
- **Inspiration.** Apollonius of Rhodes, *Argonautica*, book 4, and Apollodorus: the
  man of bronze who walks round Crete three times a day; a single vein, closed by a
  nail at the ankle. Mine: seen from right above, only his feet matter.
- **Fight.** He walks. The shadow of the raised foot grows for 1.1 s, the foot comes
  down (its whole surface strikes) and the ground cracks round it. Then all his
  weight is on it for 2.5 s, while the other one rises: out of reach.
- **Stages.** 1: the bronze plate over each heel, blue. 2: the vein, red, on both
  heels in turn: hot bronze runs out and stays on the ground, 4 s. 3: one foot
  drained, he drags it: it no longer rises, the other one comes down twice as often.
- **Weak points.** Plates, blue, 26 x 20. Veins, red, 32 x 28.
- **To understand.** The foot that bears the weight is the one to hit. Not the one
  that threatens.
- **Stands still / hides / circles.** The next step lands on them; walls stop
  nothing that comes from above; he steps ahead, then across their way.
- **Shape.** Two feet of 58 x 96, white, with the nail and the vein at the back.
  They never land nearer than 16 cells to each other or to a wall.
- **Exists.** Plates, strikes, landing (Claw Machine).
- **Missing.** Several: two bodies, each with its place and its state, one fight.
- **To measure.** Shutting in: a foot lands only if the player's cells still
  reach the way in (the flow field knows). The half width, 29 and 3, against 78
  cells in 1.1 s. Cost: **L**, for the block; the boss itself is an M.

### Level 17. The Murmuration

- **Idea.** Sixteen birds fly as one shape. The shape tells the attack, and they
  break each other when they are close.
- **Inspiration.** Starlings at dusk. Mine: reading a flock as one reads a face.
- **Fight.** Three shapes, shown 0.9 s before they move. An arrow: it dives across
  the room. A ring round the player, 70 cells wide, that closes in 2.5 s with a gap
  of 30 that turns slowly. A wall that sweeps the room, with a hole. Between two, a
  tight ball that turns in the middle for 3 s.
- **Stages.** 16, 10, then 5 birds: fewer, faster. The last three scatter and dive
  one by one.
- **Weak points.** Every bird, 13 cells: six blue, six green, four red (three red ones
  always fly side by side). One that breaks sends out its color, as enemies do: a
  neighbor at 15 cells takes 13 % if blue, 29 % if green, 55 % if red (measured on small
  ships, in the roadmap).
- **To understand.** Fire when they draw together: one bird brings down three.
- **Stands still / hides / circles.** Arrow; ring; wall. Each shape is chosen for
  what the player has done for 2 s.
- **Shape.** 13 x 13, two poses of wings; the shapes of the flock are lists of places.
- **Exists.** Small ships, the wave of what breaks, circles round the player.
- **Missing.** Swarm: up to 16 bodies that hold a formation and count as one boss.
- **To measure.** Whether the chain goes off too well with red (55 %): then two reds,
  not four. Ticks with 16 bodies
  in flight and the waves of three that break. Cost: **M**.

### Level 19. The Hut on Hen's Legs

- **Idea.** It always turns its back to who looks at it. A leg broken, one can
  outrun its turn, and see its door.
- **Inspiration.** Slavic tales: "Little hut, turn your back to the forest, your
  front to me." Afanasyev's collection, 1855 to 1863. Mine: the hut that does the
  contrary. The witch stays out of it: it is the house one fights.
- **Fight.** It stands on two legs and hops at the player: 1.2 s of crouch, a landing
  that strikes 20 cells round it (69 cells to get away from, 91 within reach). Between hops it turns so that its blind wall faces
  them: a quarter of a turn in 0.35 s. Someone close behind its wall for 1.5 s gets a
  kick, along a lane.
- **Stages.** 1: two legs, blue. 2: one leg left, it limps: a quarter in 1.1 s; at 60
  cells the player gains on it, and sees the door after 2.5 s of circling. 3: no legs, it sits, spins on itself
  every 5 s, and the stove spits embers (red) by the door.
- **Weak points.** Legs, blue, 14 x 30, that stick out in front and behind. Door, red,
  34 x 28, on its front; sheltered until a leg is gone.
- **To understand.** Break a leg, then be quicker than its turn.
- **Stands still / hides / circles.** It hops on them; the landing strikes all round;
  circling is the solution, so it costs: it kicks behind it, and hops ahead.
- **Shape.** 92 x 92, square, so that quarter turns are cheap; two poses: standing,
  sitting.
- **Exists.** Quarter turns, landings.
- **Missing.** Poses (standing, sitting, one leg gone), Senses for "who looks".
- **To measure.** The race at stage 2, on bots: door seen 1.5 s out of 4. Under 1 s it
  is a chore; over 2.5 it is no race. Cost: **M**.

### Level 21. The Birdcage

- **Idea.** A bird behind bars. Blue gets through the fine ones; green needs the wide
  side.
- **Inspiration.** An object, and what a grate does to waves: it lets through
  those shorter than about twice its gaps. Mine: a cage as a lesson.
- **Fight.** The cage hangs, and swings across the room. It has fine bars on two
  sides (gaps of 10) and wide ones on the two others (gaps of 18). It turns a
  quarter every 4 s, bars rattling 0.7 s before. The bird spits seeds, blue, by fans
  of three, through any side.
- **Stages.** 1: the bird is blue: any side will do; one learns nothing yet but the
  place. 2: it turns green: only the wide sides. 3: it is red: no side will do; the
  bars' hinges, blue, have to go first, then a whole side falls and is open.
- **Weak points.** Bird, 30 x 30, blue, green, then red. Four hinges, blue, 13 x 13.
- **To understand.** The finer the bars, the shorter the wave that passes.
- **Stands still / hides / circles.** Seeds come at them through any side; the room
  is bare; the cage swings across.
- **Shape.** 86 x 86, bars of 6 x 6 cells, a bird in the middle that never touches
  them (20 cells of air).
- **Exists.** All of it, but turning by quarters with something inside.
- **Missing.** Grates, which is a rule of drawing and a test, more than code.
- **Measured, on a flat row of bars.** Energy left behind, against open ground: gaps
  of 10: blue 0.62, green 0.05, red 0.01. Gaps of 18: blue 0.30, green 1.03, red 0.14.
- **To measure.** The same in a closed cage, where waves come back; and that both
  buttons held through the fine side read as blue inside, not as noise. Cost: **S**.

### Level 25. The Organ (large)

- **Idea.** A wall of pipes, of three widths. Each one lets in its own color and
  shorter ones, and blows down its lane.
- **Inspiration.** The instrument, and pipes as they are. Mine: reading the color in
  the width of a mouth.
- **Fight.** It holds the long wall, 250 cells of it. Seven pipes: three narrow (10
  wide), two middle ones (20), two broad (40). It plays short tunes: the pipes about
  to blow glow in turn, 0.9 s ahead, then a lane of 36 cells is struck, wall to wall.
  After it blew, a pipe stays open for 3 s: at its bottom is its reed.
- **Stages.** 1: tunes of three notes, one lane at a time. 2: two reeds of each color
  gone, chords: two lanes at once, never the player's and both its neighbors. 3: the
  broad pipes have a blue lip that narrows their mouths to 20: red does not go in
  until the lip is broken.
- **Weak points.** Seven reeds at the bottom of the pipes, 30 deep: blue 10 wide, green
  20, red 40.
- **To understand.** The width of the mouth says the color.
- **Stands still / hides / circles.** Their lane is always in the tune; the lanes cover
  the room; it holds the wall, so there is no way round, and the tune goes left to
  right then back.
- **Shape.** 250 x 56, drawn by a script; walls between pipes of 8 cells.
- **Exists.** Lit parts (the Sampo), lanes (Weathercock).
- **Missing.** Wall-bound: a body along a wall, longer than 130 cells, that never
  turns; the room dug to fit (Lair).
- **Measured.** Energy at 28 cells down a pipe 40 deep, against open ground there: 10
  wide: blue 5.0, green 0.01, red 0. 20 wide: blue 4.1, green 11.8, red 0.03. 40 wide:
  blue 4.1, green 6.1, red 8.2. So a pipe is a true lock, and a strong ear.
- **To measure.** The blue reeds, 10 wide, under the 13 cells of the smallest target so
  far: the pipe gathers the wave for them, but one has to stand nearly in line. Four
  bots of ten must find that line; else 14 wide (which lets green in too, 2.4).
  Cost: **M**.


## 5. How to build them, and spares

### For each boss

1. The artist draws ten at a time; the user keeps, or not.
2. The drawing's check, before any code: size, smallest targets, openings, every part drawn on its own cells.
3. The table of the boss, in the kit; its own rule, if it has one.
4. The trial. Not before: tuning by hand what a bot refuses is time lost.
5. The two reviewers, then the commit, as today.

What stays by hand: the look in the game, and the one thing to understand. A bot says that a boss can be won, never that it is fun. After each five, the user
plays them in a row, without being told the trick. If they cannot say it after two tries, the boss changes.

### What else a hundred bosses touch

- `BossKind` is matched in full in about ten places: the kit's bosses must go through one table instead, or each boss costs ten edits.
- The music deals scale, beat and voice by the boss's number: the same three come back together after 60 bosses only. It asks for nothing, but its test covers the first ten.
- `--boss N` and the snapshots work as they are.
- `Adventure::new` cuts the boss's drawing four ways, for those that turn: fine for one boss at a time, not for tests that go through all of them.

### Spares

One-line ideas to replace a boss that falls flat:

- **The Fire Salamander** (bestiaries): it heals in its own fires; lead it off them.
- **The Geyser**: vents that go off in an order that repeats, one longer each time.
- **The Nesting Dolls**: what one opens stays in the room, as cover. Close to Koschei's egg, an enemy already drawn.
- **The Hoop Snake** (American tall tales): it rolls, and bounces off walls at the angle light would.
- **The Roundabout**: wooden animals go round; the one that faces you is the one that acts.
- **The Swing Bridge**: the room is cut in two, and only opens on its side.
- **The Woodpecker**: it taps where it will strike, as many times as it will.
- **The Glacier**: it melts as it is fought; the less one fires, the more is left. For a level that is not about winning.
- **The Labyrinth** (Crete), first planned at level 30: three rings of walls turn round a heart, each
  with a gap; its studs broken, a ring stops where one wants it.
