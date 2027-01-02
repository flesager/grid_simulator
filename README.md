# game

> **Seizure warning.** This game is full of fast flashes, flickering waves and
> bright patterns. It can trigger very violent seizures, with a high risk of
> death. Do not play if you, or anyone in your family, ever had epilepsy or a
> seizure; stop at once if you feel unwell. In doubt, do not play.

2D game in Rust, built on [macroquad](https://github.com/not-fl3/macroquad):
fire waves at the right frequency to make enemy structures resonate and
break.

## Run

```sh
cargo run --release                     # the game: adventure or survival, from the menu
cargo run --release -- --level 7        # straight to level 7
cargo run --release -- --boss 4         # straight to the boss of level 4
cargo run --release -- --land 4         # straight to the survival mode of the fourth land
cargo run --release -- maps/first.map   # a map drawn as text, in waves of enemies too
cargo run --release -- maps/exchanger.map  # the same, to try exchangers (they reflect in another color)
cargo run --release -- maps/doors.map   # the same, to try triggers and doors
cargo test        # simulation tests
# Headless snapshot of a scripted scenario (PNG + final state):
cargo run --release --bin snapshot -- shot.png --ticks 300 [--hold both] [--view] [--map FILE] \
    [--generate SEED] [--waves SEED] [--land SEED:LAND [--wave N] [--boss]]
# The generated music of a scripted game, as a sound file (nothing is played):
cargo run --release -p music --bin render -- music.wav
```

On Linux, the music needs ALSA's library: its development files to build
(`libasound2-dev` on Debian and Ubuntu), `libasound.so.2` to run, which any
desktop has (`libasound2`). Without them, build a silent game, which needs
neither: `cargo run --release --no-default-features --features gamepad -p game`.

Reading the pads needs udev's library in the same way: `libudev-dev` to build,
`libudev.so.1` to run (`libudev1`). Without it, build a game that knows no pad:
`cargo run --release --no-default-features --features sound -p game`.
With `--no-default-features` alone, it needs neither library.

### Windows

The game builds for 64-bit Windows 10 or later, with a graphics driver that knows OpenGL.
On Windows, with [Rust](https://rustup.rs) and the C++ build tools of Visual Studio (the
game then needs Microsoft's Visual C++ runtime, that most PCs have):

```sh
cargo build --release --locked -p game --bin game   # target\release\game.exe
```

From Linux, a game that needs nothing more than Windows itself (the package is that of
Debian and Ubuntu):

```sh
sudo apt install gcc-mingw-w64-x86-64
rustup target add x86_64-pc-windows-gnu
cargo build --release --locked --target x86_64-pc-windows-gnu -p game --bin game
# target/x86_64-pc-windows-gnu/release/game.exe
```

A console opens beside the game, and says what goes wrong: closing it closes the game. Keys
go by their place on the keyboard, and are named as on an American one: on a French
keyboard, the key of the music, M, is the one of the comma.

On any system, a crash is also written to `crash.txt`, beside the settings (see below).

Roadmap, roles and test strategy: [docs/ROADMAP.md](docs/ROADMAP.md).

## Game controls

The game opens on the seizure warning, to be accepted each time, then on a
welcome menu: Resume adventure (at the level it got to, with the bombs you had
there), New adventure (its introduction, then the first level), Survival (choose
a land, see below), Bestiary (a page for each boss, filled once you have met it),
Settings (language, window size, full screen, color-blind friendly colors, outlines in
the dark, whether the waves shine and tear, the most frames a second, whether their number shows, the music's volume, and
the keys and buttons of each action; saved in
`~/.config/grid_simulator/settings.txt`, or
`%APPDATA%\grid_simulator\settings.txt` on Windows), Quit. Esc in a game goes back to it,
the game waiting, paused (Continue).

The game speaks English, French, Italian, German, Spanish and the Portuguese of Brazil: that
of the system at first, changed in the settings or on the warning.

The keys below are the defaults: each can be changed in Settings, Keys.

| Input | Action |
|---|---|
| ZQSD / WASD / arrows | Move (the ship has some inertia) |
| Mouse | Aim (a light dashed trace shows where) |
| Left mouse button (hold) | The left cannon fires the high level (blue, wavelength 15 cells), continuously |
| Right mouse button (hold) | The right cannon fires the low level (red, 66), continuously |
| Both buttons, or the middle one (hold) | Both cannons: their waves blend into the middle level (green) |
| 1, 2, 3 (hold) | The left cannon, both, the right cannon |
| Space | Drop a bomb |
| E | Take the charge of a well, then let it go where you aim |
| P | Pause |
| R | Survival: start over on the same land. Adventure: back to the last checkpoint |
| M | Music on or off, in the menus too |
| Esc | Back to the menu |
| F3 | Show or hide the frame rate, averaged over the last second (kept for the next time) |

With a pad (the buttons of an Xbox's; the game names those of a PlayStation's or a
Nintendo's as they are printed):

| Input | Action |
|---|---|
| Left stick, or the cross | Move |
| Right stick | Aim; let go, it still aims the same way |
| LT, RT (hold) | The left cannon (blue), the right one (red); together, green |
| A, or LB | Drop a bomb |
| B, or RB | Take the charge of a well, then let it go |
| Start | Pause; it also pauses if the pad is unplugged, or if another window comes in front |
| Y, while paused or once a game is over | As R |
| Select | Back to the menu |

In the menus, the cross or the left stick picks, A chooses, B goes back. Whatever was
used last is what aims, and what the help on the screen names. The buttons can be
changed in Settings, Pad buttons, once a pad is plugged in; the sticks, the cross
and Select cannot.

A burst is 3 oscillations under a smooth envelope, fired as a beam toward
the mouse. Low frequencies fan out wide (about 110° for the red level),
high frequencies go nearly straight (about 27° for the blue level, 61° for
the green one): that is diffraction,
the same source spreads long waves more. Low frequencies are also weaker
(a gameplay choice). A cannon reloads in a few periods of its wave, so
long wavelengths (low frequencies) fire more slowly; red reloads in two
periods, blue in three.

### The bomb

Three at the start of a game, one more on each level (in the room before the boss, or
from the boss beaten where there is no such room yet), and, in the
survival mode, one each time five waves are cleared, or from the boss that comes back;
ten at most. The discs under
the hull show those left, and they are kept from level to level. Electricity of all the
colors crawls out of it for a second, round the rock, brighter and brighter;
then all it reached discharges at once. It strikes on every frequency: whatever
their color, enemies and blocks break, triggers go on, and what bosses fired
burns. A boss loses a good part of its strength, even where waves do nothing to
it for now, but gets used to them: half as much to the second, little to the
next; only a core behind its plate is safe. One that goes off while its boss is gone in
the mist is given back. It does not hurt you.

### Adventure

A hundred levels, each a path of five to nine rooms through solid rock: open its
doors by setting off their triggers (see "Structures"), and reach the last
room. Rings on the ground are checkpoints: dying, or R, takes you back to the
last one passed, the doors staying open. The menu resumes it at the level you
got to; a new one starts from the first level, and takes its place once past
it.

The levels are made of rooms drawn by hand, each in one of eight positions,
joined at random. A small puzzle, then a fight, in turn. After 80 s without anything
new in a room, what to use next glimmers. A trigger that is set stays
lit, and a wave runs from it to the door it opens:

- **ditches** (hatched ground): waves go over them, you do not;
- **weasels** come out of their burrows, by threes, as you come in; they never leave their
  room, and the dead stay dead. The door has a string for each pack, and opens with the
  last of them;
- a **well** holds violet, that no cannon makes: take it with the action key, let it go
  where you aim. One charge at a time, for ten seconds; the well fills again. None goes
  to the boss;
- a **gauge** is a trigger that leaks: fill it past its mark and its door opens, until the
  level falls again. Once you are through, it stays open;
- a **lamp** is lit by red, and blown out by blue or by a gust; it stays as it is until then.
  Its door shows each lamp as it has to be, with a flame or without, and ticks those that
  are. A lamp as it has to be has a white frame;
- an **iron** holds a door shut. Red softens it, and the door goes down for as long as it is
  soft, two seconds and a half after the last red. Blue while it glows: it hardens as it is,
  and the door stays down. Red again undoes it;
- **water** stops you as a ditch does. Blue freezes it, block by block, and ice bears you; red
  melts ice, but never under you. Enemies go round water and over ice, and are heavy: red at
  their feet, and they go down, whatever their color. Waves go slower in ice: it carries them round
  a corner, and gathers them behind a round pond. A machine with ice at its feet stands still: a
  gauge no longer leaks, a bird no longer turns;
- a red trigger in a **thick** frame loses what it takes in as fast as plain red gives it: it asks
  for red carried or gathered by ice;
- a heap of **sand** stops you, and smothers waves. Red melts it to glass, that lets waves by and still
  stops you: a window. Blue breaks glass while it glows, for four seconds, and a crack runs through all
  that is hot: you go through, waves do not, until the wind has heaped it up again, twenty seconds
  after you left. A way for you, or for your waves, never both. What stands in glass stands still, as
  in ice;
- **colored glass** keeps a color back: red glass, with wide bars, lets the red by, blue glass, with
  thin lines, the blue. Green is both of them at once: a pane parts it. Dyed sand shows its bars or its
  lines before it is melted; its color comes as the glass cools, and goes again for four seconds once
  red is held on it, but for old windows;
- **hollow ground** gets wet under blue, and dries under red; it stops neither you nor waves. Wet, it
  conducts, as **wires** do. Both keys at once on a **rod** call the lightning there, a second later; it
  also falls by itself every twelve seconds. It runs through all that conducts and touches, sets off
  any button, whatever its color, and hurts whoever stands in it, you too. But an **earth**, a stake with
  three bars, drinks it: then it takes the shortest way there, and all the rest is dead. A small spark
  shows now and then what a rod is joined to; what crackles is about to be struck;
- a **horn** that lightning reaches sings one ring of its color: a blue one rains, a red one dries. A
  **jar** fills with violet, for you to take. The arrow of a vane, the wagons of a train are iron: they
  lead lightning too;
- by the lamps of the fair, on their strings, **the late one** does again all you did, 3.7 seconds later: it goes
  where you went, aims and fires as you did, and lets go what you let go. The dots on the ground are what
  it is about to do. It is hollow, passes through all, and cannot be hurt, but a blow puts it out for a
  second; it is silent while it is right by you. Enemies go for the nearer of you two. Where lamps stand
  on the floor, there is nobody unless one of them burns;
- in the wood, by night, a **trunk**, a **hedge**, a **log** over a brook or a **mirror** is only there while a
  wave touches it, yours or another's, and for two seconds after. Be quiet, count to three, and you go through
  where it was; so do your waves, and the weasels. It never comes where you are, and a log bears you as long as
  you are on it. Fireflies, that never move, sit where such a thing would be: four for a trunk, three for a
  log, two for a mirror;
- a **lantern** there is taken and put down with the action key: near it all is there, for as long as it burns
  there. It hangs on its hook again once you leave the room;
- a **hollow tree** calls by itself, all round, a second and a half after a wave touched it;
- a tree that **knocks** a few times opens its door to who knocks as often: that many presses of a key, no more,
  and none held;
- **leaves** are no wall: ships, shots and weasels go through them. But a wave that goes through leaves comes out
  in their color, and hurts and opens as that color does. It keeps its own step: the small voice in red leaves
  still goes through a hole that stops the big one;
- a **loose tree**, round, its leaves every way, takes the color one sings to it for two or three seconds, and
  keeps it until you leave the room; a **clipped** one, in rows behind a hard line, never does. Needles are
  blue, ovals green, fans yellow, hands red, and a tag says it once more;
- an **orange tree** in its tub is carried with the action key, and dresses what you fire as you hold it;
- a **cricket** in its cage sings a blue ring every four seconds;
- in the last land, **a hush** is what is left of the Silence: a dark patch, that stops nobody. It swallows a
  voice that is alone, then lets *the other one* by, for two seconds and for as long as that one goes on: blue,
  then red; red, then blue. Both keys at once are no answer. Its strokes stand up to say whom it lets by: many
  thin ones for blue, two or three broad ones for red. Behind two of them, begin with the one you end with;
- that land is **gray, and quiet**: as the door of a room opens, the room has its colors again, and the song one
  more of its instruments;
- a **step** holds its door open for as long as somebody stands on it, you or the late one; its chevrons
  are on its door; one that has no door is a brake, and what turns or rolls there stops. Two steps of a door held at once: it stays open;
- a **half mask** is a trigger that forgets in about a second. Both halves have to laugh at once: one
  from you, one from the late one;
- a **great glass** cuts a room in two. Beyond it your image does at once, the other way round, all that
  you do, and its shots are real; but a charge you let go is not let go twice;
- an **aurora** is a lantern whose light goes from one color to the next, every four seconds;
- a small **vane** turns its arrow to you, creaks, and blows where it points. It hurts
  nobody; its trigger is on its tail;
- a small **moth** sits in the way out, and nothing hurts it: it flies to wherever a shot
  lands, and stays longer by a lamp that is lit; one that sleeps only wakes for a lamp;
- an **eye** in a wall opens, and strikes what it looks at a moment later, but behind a low
  wall. Its red iris can only be hurt while it is open;
- a **furnace** spits balls down its lane, of the colors its mouth shows: break them all in
  a row, and it chokes; one that gets through shoves you, and it starts again;
- a small **train** goes round its rails, and shoves whoever is before it: its trigger is on
  its tail;
- a **vat** drinks blue and red, each in its column. Bring both to their marks, by short
  presses; too much, and it spills all it holds: blue, red, or green if it is mixed;
- **jaws** leave a slit, for you and not for red. Stay behind them, and they spit you out;
- a **vine** is cut by blue; its red root is bare for six seconds then: burn it, or it grows
  back stronger;
- a **bird** on its perch always faces you. Only mirrors see its back;
- a **crane** follows you, a shadow on the ground; it stops, and a stone falls there. It
  shoves you, crushes weasels, stands three seconds, then crumbles. A **pad** waits for one:
  stand on it, and leave in time;
- **chimes** are lit in turn, two seconds each, and only hear their color then;
- a **plate** turns red into violet, and sends it back as a mirror would;
- a shy **lion** always faces you. Red frightens it: it turns its back, and its tail is
  bare. Three times in a row, and it is used to it;
- **hammers** beat by two: the one that is down bars the way, and is the one to hit;
- **moss** soaks up every wave. Red burns it off;
- a **listening post** strikes the ground a shot was fired from, and shoves whoever is still
  there: fire, move, fire;
- a **flock** of sparrows turns round, wide, then tight. A shot startles it while it is wide:
  wait until it draws in, and bring all of them down at once;
- a **hut** turns its back on you, and its door is on its back: break its legs, and run
  round it;
- **basalt** burns red, then hardens, white, and nothing hurts it until it burns again;
- **Koschei's egg** comes out of the burrows from level 16 on: a red chest, a green hare in
  it, a blue egg in the hare, each smaller and faster;
- weasels in a **trio**: the red one shoves you, the blue one wounds, the green one stays
  back and mends the other two;
- **sprats**, small, quick and frail, come four at once, from level 2 on; a **shield** is up while
  who bears it stands still, from level 5 on, and two sprats go with it;
- a **bell toad** walks among weasels of its color, from level 22 on: broken among them, its bell
  breaks them too. **Ermines**, from level 31 on, change their coat every five seconds, and stand
  still while they do;
- **jerboas**, in the city under the sand, come by hops, left, then right. Each third hop kicks up a heap of
  sand they rest behind: red makes a window of it, and blue goes through;
- **bars** sort the waves: only blue goes through the fine ones, green too where they stand
  farther apart, red wants the widest side;
- **currents** run faster than you fly: cross them, go with them, never up them. Shots do not
  feel them;
- a **lantern** lights the ground around it: a wave in its light is halfway between its own
  color and the lantern's. Blue in a red light is green. What worked in the dark still does;
- a **conch** takes three shots, one pearl each, then throws back one wave: three blue make
  blue, one red among them green, two red **yellow**, that nothing else makes, three red red.
  A yellow trigger only minds yellow;
- a lock **in rings**: a trigger in a trigger, the outer one first. Some are gray, and sing
  their colors when you come in, and again after five seconds without a shot;
- the **ahuizotl** stays back and throws the hand at the end of its tail along a line you
  see. It holds you and draws you in: blue at the hand frees you sooner than flight;
- a **detour**, in one of the rooms: behind a door, a hull point more for the level;
- the **room before the boss**: your hull comes back, a bomb waits there, once a level, and
  a medal shows who is behind the door. That one is a gong: fire at it, with anything.

Every level ends with a boss, a monster in several
parts, each breaking to its color; the white ones are armor, and reflect. From outside its room one sees
it asleep, breathing in the dark; the first time you come in, it wakes up for
three seconds, when nothing hurts it nor you. A bar at the bottom shows the strength of
each part you have to break, in its color: edged in white while waves can hurt it, dark otherwise. They are:

- **The Cracked Bell** (level 1): it swings from one end of its room to the other,
  and tolls at each, a ring of blue bodies all around, one of them for you. One
  band, one cannon: blue for its lip, red for its shoulder.

- **The Weathercock** (level 3) turns its arrow to you, or to where you are going,
  stops and creaks: a squall is about to go through the whole room where the
  arrow points. Off the lane, and round to its green tail, which only lies open
  while it is still; then its blue comb.

- **Carcinos** (level 2), a giant crab: break its two blue claws, its shell
  opens on its green back. A claw that blinks is about to strike: get out of
  its way. It turns to face you, mends while you are out of its room, and is
  whole again if you die.

- **The Bonnacon** (level 4), a bull that runs away with its back to you and
  fires balls behind it: dodge them, or break them in flight with a wave of
  their color (the red one in the middle, too). Break its two blue haunches;
  the plate over its green rump falls, and it sits down.

- **The Night Train** (level 5) runs on rails that light up before it, through where you
  are. Stay on them, and the engine wounds you; the carriages only shove. Only the last
  one can be broken: cross behind the train, and work from the tail. It stops now and
  then, as in a station. The engine left alone runs backward, its red firebox first.

- **Ammout** (level 6), the Devourer of the scales: her green jaws, from the
  front, and her red mane, from the side, must be worn evenly. The scales
  over her show which one is ahead; too far ahead, nothing hurts it any more
  and it heals. Broken alone, a limb grows back. She charges straight on: a
  wall she runs into stuns her. Both broken, go round to her blue belly, open
  from behind.

- **The Moth** (level 7) flies over everything, a shadow, out of reach, its dust
  burning where it passes, and where you are going. It comes to the last waves it felt, wherever your shots
  land; keep silent, and it comes to you. Light one of the three lamps with its
  color: it settles by it, its green wings flat, then its blue belly bare.

- **The Ghost Net** (level 8), a lost fishing net that goes on fishing. Its red
  bag only shows through its mouth, which opens wide when you come near. In
  there the mesh slows you down, and the green wings shut on who stays: when
  they blink, get out. They then snap on nothing, and the net stays still for
  three seconds: time to go round and break the three blue floats of a side,
  after which that wing hangs open for good. A wing torn off, the net whirls and spits blue
  buoys and green bottles all around; both break in flight to their color.

- **The Hydra of Lerna** (level 9), three necks on a trunk against the far wall. Blue
  cuts a neck; its red stump is bare then: close it within six seconds, or two grow in
  its place, five at most, once she has blown you off its root. A dial shows the time left. A head draws back, then strikes where the ground shows it; who
  is out of its reach is spat at. Close the three stumps.

- **The Eagle** (level 10): all bone from the front, which reflects; all
  feathers from behind. It stops before you, lowers its head and beats its
  wings: the wind pushes you back, feathers come with it, to dodge or to break.
  Then it glides round the room: follow it, and pluck it from behind, minding
  the feathers it sheds. A wing without its blue tip, it flies askew and its
  gusts are half as strong; without any feather it falls, turns slowly, and
  pecks who is before its beak. Only then can its red body be hurt, from
  behind.

- **The Claw Machine** (level 11) hangs over the room: only its shadow is on the
  ground, and it follows you. When it stops, a circle fills; get out of it, the
  claw drops, and is stuck there for a while: that is the time to break its three
  blue prongs, then its green motor. It gives gifts, that bounce once.

- **The Sampo** (level 12), the mill that no one stops, planted in the middle of
  its room. One of its three millstones grinds at a time: it lights up, and
  throws salt (blue, fast, in bursts), flour (green, slow, in clouds) or money
  (red, it bounces off the walls once). Only that one can be broken; at rest,
  they reflect. What it throws hangs at its edge for an instant, a hollow
  ring, then goes to where you were. The last stone never stops, and is furious: choose the order.

- **Nian** (level 13), the beast of the New Year, always faces you, all white, and
  leaps on you: get out of the circles, and of the ring that shakes a moment after.
  Red does not hurt it, it frightens it: it turns and runs, its blue tail and its
  green back in reach. Three times
  within ten seconds, and it gets used to it, red all over, for a while. Beaten, it runs
  away.

- **The Great Ear** (level 14), a listening station that sees nothing. It hears
  each shot, and strikes the place it was fired from a moment later: a circle
  on the ground fills up, get out of it. Now and then it strikes where you are
  going instead: do not run in circles without a thought. It turns to the last noise, so keep
  quiet to go round it, but not for long. A sensor for each color of your
  cannons: broken, it is deaf to that color, and a third of it falls. Its
  violet heart is left: no cannon makes violet, the exchangers on the walls do,
  when you fire red at them.

- **Talos** (level 15), the man of bronze, is so tall that one only sees his feet. One is
  in the air, a shadow, and comes down on you, hot bronze dripping from it; the other
  bears all his weight. Strike that one at the heel: its blue plate, then the red vein
  under it. A foot whose vein is broken no longer rises; the other steps twice as often.

- **Bakunawa** (level 16), the serpent coiled round the last moon, the six others
  in its belly. It never stops turning, faster and faster: stay away from its
  head, which bites, and break the moons as they go by, each with its color. Its
  crescents go round the moon too, some one way, some the other; one flies
  straight at you. Its belly empty, its body falls and the last moon is whole:
  its flat face turns red into violet. Fire red at it when the violet throat goes
  by; the moon is a mirror, stand on one side when the head is on the other.

- **The Murmuration** (level 17), sixteen birds that fly as one. They draw a shape,
  flash, then attack: an arrow dives at you, a ring closes on you but for a gap, a wall
  sweeps the room but for a hole. Between two they turn in a tight ball: strike then, one
  that breaks sends out its color and wears those of the same color beside it.

- **Humbaba** (level 18), the guardian of the cedar forest, and his seven
  radiances. They light up a pair at a time, blue, green, then red; those that
  are dark reflect. He roars rings of bodies of the color that is lit, and claws
  the ground where you are. A red radiance falls beside him as a trunk that turns
  red into violet: that is what the last radiance, over his head, takes. It falls
  before him in turn, for his mouth, which only opens while he roars: do not be
  in it when it shuts.

- **The Hut on Hen's Legs** (level 19) turns its back to you, wherever you go, and
  hops onto you; then the ground shakes all round. Break its blue legs: it sits, spits
  embers, and turns more slowly than you run. Its red door is on the other side.

- **Ullikummi** (level 20), the deaf giant of basalt that never stops growing. White stone
  feels nothing: only his new stones do, a pair at a time from his fists up, and only while
  they burn red; when they harden, part of the harm is mended. Columns rise round you, red for
  five seconds, then white for good: break them in time, or keep one as a shield from his
  shards. It does not shelter from his fists, that strike the ground where you are, or where
  you are going. His arms gone, the blade of the myth falls in two pieces that turn red into
  violet: cut his feet.

- **The Birdcage** (level 21) swings through its room, rattles, and turns by quarters. Its bird
  is green, and green only gets to it by the wide sides; blue goes through the fine ones, and
  breaks the four hinges: each takes the bars of its corner with it. Fly in, and you are
  pecked.

- **The Kelpie** (level 22), a water horse, gallops through you: its hoofprints say where.
  Touch it, and you are stuck on its back, carried off to one of its pools: the blue knot of
  its bridle is right under you, break it before the water. Without a bridle it holds nobody,
  and tramples; its green back is bare from above.

- **The Sea Urchin** (level 23) rolls where you are going, then shoots the spines of the side
  you are on: white, no wave breaks them, they bounce once. That side is bare until they grow
  again: its shell is green. Then its blue mouth, that still bites.
- **The Kite and its Reel** (level 24): what flies cannot be hurt, but its line can: three blue
  knots that hang from it, then the green reel, held by nobody. It dives along a lane you see.
- **The Organ** (level 25) fills a whole wall. A pipe glows, its lane is struck, and its reed
  is bare for a while; the width of the mouth says its color.
- **The Geyser** (level 26), an old starfish under the hot springs, plays the same tune, a note
  longer each time. Its eyes give the next arm away; the last vent of the tune stays open.
- **Charybdis** (level 27) swallows the sea, and you with it, her red throat open; then she
  gives back the wrecks she took. Go round with the water. A green eddy broken, its crest falls.
- **The Hidebehind** (level 28) keeps a mast between you and it: its hands show, its green
  back only in the mirrors of its room, or once it has leapt past you.
- **Arachne** (level 29) walks on her net, where nothing hurts her. Two of the four knots under
  her broken, she falls on her back, her red belly bare on your side. She mends what you cut.
- **The Ankou** (level 30), the workman of death of Brittany: his cart creaks, its ruts show,
  then it comes. First the two who walk by it, blue and red, then its green wheels, then the man
  on foot, and the light behind his ribs. In the red light of his lantern, blue is green.
  Whoever falls here rides with him the next time.
- **Skoll and Hati** (level 31), the wolves of the sun and the moon. She freezes a road over the
  lake and runs along it: red cuts it at your feet. He is so hot that ice does not bear him for
  long. Who falls in loses its pelt, its heart bare until it climbs out.
- **The Rat King** (level 32): six rats tied by their tails, each pulls its way. Cut two or three
  that are side by side: the others run it into a wall, and the ball of ice cracks over its red
  heart. Two rats come back each time.
- **Naglfar** (level 33), a ship made of nails, fires from her sides, and rams what is ahead. Ice
  before her bow holds her for a while: her shields fall from her green planks, then from her hold.
- **The Fox of the Northern Lights** (level 34) goes round, then cuts through you. On ice she
  cannot turn: she slides to the wall and falls, her red flank bare. The light she drags along
  changes your colors.
- **The World Serpent** (level 35) swims under the ice you stand on. Through ice, one sees it swim
  long before it comes up; through the holes it leaves, nothing but the circle: blue mends them. Its three ridges, then its
  mouth, once it has struck.
- **The Magnetic Mountain** (level 36): two halves that line up on both sides of you, and rush at
  each other. Leave in time, and they stick, their veins bare; in the end, the seam itself.
- **The Snowman** (level 37) stands on an isle, and children of snow bring back what you break, over
  three bridges of ice: red cuts them, a shot of its color undoes a child, never that of the ball. Without his largest
  ball he hops off, and is mended no more.
- **The Giant without a Heart** (level 38): nothing hurts him. A bridge of ice leads to the isles,
  where the duck, the egg, then the heart are, each in a well; he walks on it as well.
- **The Hermit Crab** (level 39) drags the shell of another over you. Wear it out, and it runs
  naked to the next one, its green belly bare: ice before a door shuts it, and it has to knock.
- **The Snow Queen** (level 40), after Andersen: her guard, eight flakes in a rank, each covered by
  the next but the last; then her clasp, between the splinters of the troll's mirror that go round
  her; then her heart, across a lake that you freeze: it gathers red. Over open water, that
  mends her, plain red does nothing.
- **The Ant Lion** (level 41) sits in a hole, a ring of sand round it. Melt a window, and fire through
  it; it digs from hole to hole, and the windows stay. Too near, it throws itself out at you.
- **The Scorpion** (level 42): its sting throws up a heap, and sticks in it. Red makes that heap glass,
  and it is caught: it pulls, all bare. Blue would free it.
- **The Glass Tear** (level 43), a Prince Rupert's drop: no wave harms its head. Break the end of its
  tail, a crack runs up it, and it bursts. Six of them, by one, two, three.
- **The Magic Lantern** (level 44): a slide of colored panes goes by before its three hearts. Each is
  only hit through a pane that lets its color by. Its light falls before each mouth, its pictures run
  across.
- **The Colossi of Memnon** (level 45) sing at each other, in blue and red at once. Between them lie a
  bed of red dust and one of blue: through the glass you make, only one voice goes on, and breaks the
  seal of its color. What is left of one sings on.
- **The Dung Beetle** (level 46) pushes its ball backward, and looks at the sky first. The ball grows.
  Red makes it glass, and its feet slip; blue breaks it while it glows.
- **The Hourglass** (level 47): its sand rains on the half of the room it runs to. Red on its neck sets
  the trickle, and time stands: what flies hangs in the air, its hinges are bare.
- **The Mirage** (level 48): an oasis that walks, among up to three that are not there. Yours is the one
  with a shade, that stops your waves.
- **The Simoom** (level 49) sends a wall of wind across its room: be behind glass, never behind sand,
  or in the gap between its folds. Red on the whirl lays bare what it carries.
- **The Glassblower** (level 50) blows bells over himself, and one over you. Blue breaks a bell while it
  glows; cold, it lets its own color in. The last is half red, half blue: both keys at its seam.
- **The Blasted Oak** (level 51) is shut in its bark. Rain on a gutter up to its roots, then both keys
  on the rod: the bark flies open. In the end its roots drink one gutter dry, then the other.
- **The Raiju** (level 52), a thunder beast, is a glow in the cloud. It comes down by you, or on the rod
  you call the lightning to, and there it is stuck for longer, its back to the outside.
- **The Telegraph** (level 53) taps a message, that runs down one of its lines. Dry a gap in the wire
  before it: it burns back, and its drum bursts open.
- **The Ball Lightning** (level 54), three of them, floats to you. By wet ground a ball is caught, and
  rolls along: where the road ends in an earth, it goes flat.
- **The Kraken** (level 55) has an arm in each of six basins. Rain from one basin to the next, then call:
  one bolt goes through all the arms in that water. Its eye opens once none is left.
- **The Weather House** (level 56): over a wet yard he comes out, over a dry one she does. What hurts one
  of them, fired over the yard, sends that one back in: stand aside.
- **The Wild Hunt** (level 57) rides over the whole room but one road. In the middle of it you are between
  the horses, and every brand faces you; the hounds come down the road, one rut after the other.
- **The Leyden Jar** (level 58) walks after you, its chain behind it, and fills until it bursts out all
  round. With its feet and its chain in the same water, it empties through itself.
- **The Gates of Ys** (level 59): a gate opens, and its water runs down to a rod. Lightning on that rod
  goes up the water, and welds the bar.
- **The Storm Cloud** (level 60) swallows all you fire. Only a horn hurts it, struck while it is above.
  In the end it fills the room, but for a clear eye, and its heart is in it.
- **The Shooting Gallery** (level 61): ducks on a chain, that lie down as soon as you fire. They do not mind
  the late one: what it hits falls back into the chain, that jams.
- **The Dodgems** (level 62) run at the nearer of you two. Stand still, then be far off: they crash into each
  other where the late one is, their lids open. The red one is never fooled, until it is alone.
- **The Phonograph** (level 63) turns its horn to the last sound, and fires back what it heard. Be
  silent: while it listens to the late one, its crank is yours.
- **The Shadow Hands** (level 64): the shadow bites, and the hand is bare as it plays. Blue blows the lamp out,
  and both grope in the dark; red lights it again.
- **The Looking Glass** (level 65) stands across a great glass, its back on the other side, where only your
  image is. In the end the glass is cracked, and your image late.
- **The Love Tester** (level 66) wants red in one palm and blue in the other at the same time: it
  swoons. It only holds out a hand to who is on that side: you on one, the late one on the other.
- **The Knife Thrower** (level 67), without lamps, so without anybody late, outlines who stands still, then
  comes and pulls his knives out, bent over.
- **The Spirit Photographer** (level 68): be two in the picture, you and the late one, and the plate cracks:
  six seconds to fire at his back, in its color alone.
- **The Carousel** (level 69) stops while somebody stands on a brake; from there one hits nothing. Leave it to
  the late one.
- **Narcissus** (level 70) turns to whoever called last, then wants an answer in both ears at once. In the end
  his own late one gets up from the pool, with his heart.
- **The Tree that Fell** (level 71): its pine falls on you, and nothing happens, for nobody heard it. Fire at
  its crown while it lies there: its stump tips over, bare behind.
- **The Huldra** (level 72) always faces you, but what nobody calls is not there: be quiet, go through her,
  and call her from behind.
- **Diogenes** (level 73): his jar is only there by the light of his lamp. He sets it down to roll the jar at
  you: take it, and keep away from him.
- **The Bat** (level 74) dives at whatever its cry touches: be behind a trunk, and it comes and hangs there.
- **The Leshy** (level 75) is as tall as the trees round him. Put his lantern down in the open: he comes to blow
  it out, no taller than the grass.
- **The Dahu** (level 76): quiet, let it pass, and call from behind; it turns round, and rolls down its hill.
- **The Star-nosed Mole** (level 77) digs to the hole nearest to you. Shut it: it backs out by the one it came
  from. Be there.
- **The Firefly** (level 78) flashes a few times: press a key as often, no more, and she comes down.
- **The Log Driver** (level 79) runs out on the logs you call. Be quiet, and there is no log.
- **The Boitata** (level 80) swallows what is only called; a tree by a lamp stands, and it runs into it. Each
  ring that breaks gives its lamp back.
- **The Chameleon** (level 81): up in its tree nothing reaches it. Sing another color at the leaves: it tries to
  follow, and falls out.
- **The Wolf in Sheep's Clothing** (level 82): all bleat in blue, but one of them with a broad step. Fire at him.
- **The Bowerbird** (level 83): turn any tree blue, and he goes and dances for it, his back to you.
- **The Strangler Fig** (level 84): blue at its three knots in one breath, with the big voice through the leaves.
- **The Two Dyers** (level 85): dye one's tree in the other's color, and they quarrel.
- **The Teakettle** (level 86) becomes what its next leaf makes it: turn that tree red.
- **The Hive** (level 87): its hole lets the small voice in alone, and what is at the end wants another color. The
  one who dances at the door says where the others will fly.
- **The Pied Piper** (level 88): his rats go where the tune goes. Have a tree of another color between you and him.
- **The Magpie** (level 89) takes the voice you used last. Sing its color with the other one, through leaves.
- **Vertumnus** (level 90) wears the season that two trees of three wear: turn two of them without him.
- **The Washing Machine** (level 91): dry one of its three heaps with red, from near: it knocks itself over.
- **The Sphinx** (level 92) asks in pictures. Be on the right answer when the time is up.
- **The Debris Ring** (level 93): break a wreck as another of its color goes by on the other ring.
- **The Candle** (level 94) burns down by itself. Red blows its flame away from you: over the thin side.
- **The Ship of Theseus** (level 95): a plank that breaks loose flies to the other ship. Hit it in the air.
- **The Mosquito** (level 96): be still and quiet, it comes and sits by you; then be quick.
- **The Door** (level 97): give its lamps their colors, it opens. Go through.
- **The Chord** (level 98): four frogs, each rings when sung to, the lower the longer. All at once.
- **The Other Echo** (level 99) does what you did 3.7 s ago, across the room. Sing at nobody with both.
- **The Silence** (level 100): answer yourself.

After the last level, a few pages tell what became of it all.

### Survival

Wave after wave on the field of a land, for the highest score. A field is a screen and a
half wide and high, without a quiet corner; each land has two, and a game draws one of
them, as it is, turned or in a mirror. The first land is open from the start, the others
once finished in the adventure; the best score of each is kept, with the wave it was made
at.

- **The village without light**: by a lit lamp, all you hit breaks half again as fast. Red
  lights a lamp; blue blows it out, and so does a blue enemy that comes near.
- **The forge under the mountain**: two trains that never stop, and shove you and enemies alike out of
  their way. They stop waves too: a wall that goes round. Fired red, each of its four plates sends
  violet. From wave 13, one wave in two has a violet weasel, slow, half a wave over it, that no key
  breaks: bring it before a plate.
- **The drowned shore**: by a red lantern, blue breaks green too. Two currents run faster than you fly;
  enemies do not feel them. From wave 8, an ahuizotl may come, whose hand catches you.
- **The Far North**: enemies are heavy. Melt the ice under them and they go down, whatever
  their color. It freezes again twenty seconds later.
- **The City under the Sand**: red turns sand to glass, that your waves go through and enemies
  do not; blue breaks it while it is hot. Once a wave is broken, the wind heaps up again all that
  is far from you. Dig in while there are enemies, and after five seconds the sand round you lies flat.
- **The Storm**: blue wets the hollow ground, both voices on a rod call the lightning. It
  strikes all who stand in the wet, you too.
- **The Fair**: somebody does again all you did, 3.7 s later. Enemies go for the nearer of you
  two, and there are more of them.
- **The Unseen Wood**: your waves call the trees back, and they stop everyone. Count to three
  without a sound, and the wood is open again.
- **The Borrowed Garden**: a wave that goes through leaves takes their color, and hurts as that
  color. Loose trees learn the color you sing to them, and keep it. From wave 6, each wave has a
  yellow weasel, two waves over it: fire through the yellow hedges, or with both keys, longer.
- **The Country of the Silence**: a hush swallows a voice that is alone, then lets the other one
  by, for whoever hides in it. The song comes back layer after layer, as waves go by.

How a game goes:

- Each pack comes out of one of the eight burrows in the rock, that glows in its color
  1.5 s ahead (a hollow arrow points to it from out of view), never near you. Stay in one
  place and packs come running from the nearest ones; hide in a corner, and even the red one of
  a trio wounds.
- **Sprats** (small, quick, four of a color), **weasels** (three of a color, or a trio: red
  shoves, blue wounds, green mends the others), **shielded** ones that only break while they
  move, **eggs** of three layers. From wave 7, **bell toads**: as one breaks, its bell breaks
  those of its color round it, and the weasels that are left run. From wave 8, **ermines**, that
  change their coat every five seconds, one after the other: they stand still a moment and show
  the next one, and keep the harm they took. One that reaches you breaks, and takes a point off
  your hull; at zero the game is over.
- Waves go by fives: a breath, a single color, a puzzle, a mixture, a crowd. Each is larger
  and tougher than the one five before, and faster up to a point.
- Both voices at once make green, and hardly hurt blue nor red.
- **Every ten waves a boss comes back**, one of that land you have beaten in the adventure.
  Its medal lights up in the middle of the field: fly onto it, or wait. The fight is in the
  boss's own room; then you are back on the field, as you left it.
  With none beaten yet, the crowd of that wave counts double instead.
- **The score**: what you break, times the chain: up to five times for what breaks within
  1.5 s of the last. A hit ends the chain, and so does a bomb. A wave without a wound is worth
  twice as much, and gives a hull point back; two more come before a boss.

A map given as a file (see Maps) is played in plain waves instead: ships, shielded ones, and
generators that send out more.

### Structures

- **Scenery** (near-white): reflects waves, never breaks.
- **Mirrors** (silvered glass in a dark frame): scenery too, plates at any
  angle to bounce shots around corners. Arrows light up on the side a wave
  comes back from.
- **Breakable** (colored, with a strength bar above): its color is the
  wavelength it absorbs best. Its skin absorbs part of each wave, much more
  near its color, and what it absorbs damages it; its strength bar shows
  what is left, it shakes while hit, and breaks (with a flash) when its
  strength is gone. The HUD counts the targets left.
- **Exchangers** (a colored band along one side of a body of another color):
  mirrors that change colors. Hit on the band by waves of its color, one
  charges (its arrow lights up) and sends its body's color back, at the
  same angle: where you fire from decides where it goes. The only way to
  make violet waves, which alone break violet structures.
- **Triggers** (a colored block with a diamond, and on it the sign of its
  wave: the shorter, the more bends) and **doors** (a dark slab with strings
  across it): hit long enough by its color, a trigger goes on for good. A
  door has a string for each trigger it waits for, that sings its wave and
  snaps once it is on; it opens when all have.
- Some breakable structures patrol back and forth.
- Structures can have any shape (an L, a U, a ring...), not only
  rectangles.

### Maps

The fields of the survival mode and the rooms of the adventure are drawn as text
(`crates/sim/src/path_gen`). A map of one's own can be played in waves too: a text
file, one character per block of 12 by 12 cells: `.` open ground,
`#` scenery, `m` mirror, `%` rock that absorbs waves, `b` `g` `r` breakable
structures (blue, green, red), `v` a violet one, `e` an exchanger (described
by a line `exchanger COL ROW SIDE IN OUT`), `t` a trigger (`trigger COL ROW
COLOR LOCK`), `d` a door (`door COL ROW LOCK`), `P` the player's start.
Touching characters of the same kind make one structure, of any shape. A
line `patrol COL ROW DX DY` makes the structure at that character patrol DX,
DY characters away and back. See [maps/first.map](maps/first.map), the
game's map, and the doc of `crates/sim/src/map_text.rs` for the details. A
mistake in a map is reported with its line.

The player steers Echo, a creature with two heads on one tail (called "the
ship" below and in the code): the small mouth on the left is the blue
cannon, the big one on the right the red. Each reloads on its own (its
muzzle fills with its color), and a held button fires again as soon as it can.
There is no green cannon: green comes from both together, where the two
waves overlap (see "superposition" below).

Match a structure's color with your shot's (the pause screen recalls
which button fires which color). A larger
structure is stronger: its strength grows with its area. Arrows at the
edge of the view point to the targets out of view, in their color. Every
balance value is in `crates/sim/src/tuning.rs`.

Waves are colored by frequency: blue, green or red at the three levels,
blended where waves of different levels overlap. Each is a shock front, a sharp
white line with its color behind, that tears into flames as the fight gets fast. A palette readable with color blindness (blue, gray, orange)
is in the settings.

The frequency at each cell is exact, by superposition: the wave equation is
linear, so a second field receives only a wavelength-dependent share of
each shot, and its ratio to the real field gives the wavelength passing
there (`crates/sim/src/spectrum.rs`). Where shots of different wavelengths
overlap, the color shows a blend weighted by their strength, not either
shot's own color.

## Music

The game makes its music as it is played: no recording, every note and every
sound is computed, from a seed and from what goes on. It is techno and acid,
and goes by the beat. Exploring has a light one, under a sequence of notes. Then
each danger is heard for itself:

- **Enemies** bring in the drums, at the next beat from the very first one, and
  a part more for each step they press: a bass that runs, sixteenths, a riff,
  chords, a voice. The nearer they are, the wider the sounds open.
- **Your shots** are notes in the key of the moment, high for blue, lower for
  green, then red, then violet; held fire is a sequence in time with the bass.
- **A boss** has its own scale, riff, theme and drums. Asleep, it is a low
  drone that grows as you come near. It wakes: everything stops for a bar,
  then its beat drops. The beat stops again when it is about to strike, and
  falls with the blow; stunned, all goes half as fast.

There are no sound effects over it: what happens is played by the music, in
its key and on its beat. What you do is felt at once, by a tick; the rest of
it comes on the next sixteenth.

- **Waves landing** on something of their color make it ring, higher and
  quicker as it wears: one hears it about to break, or a trigger about to go
  off. Then it breaks, a squeal that falls, longer and lower for a large
  thing.
- **Enemies destroyed** one after the other climb the scale, a step each, in a
  roll if they go together. The riff leaves them its place.
- **A blow on your hull** muffles the music and makes the beat stutter. With one
  point left, the music loses its lows, and the heart is heard. The ship lost,
  it stops like a tape.
- **A door** closes the music's filter, which opens again as the next bar lands;
  a checkpoint brings the chord home; an exchanger slides from a color's note
  to the other's.

The volume is in the settings (0: off). Without a sound card, the game plays
silently, and looks for one now and then.

## How it works

`crates/sim/src/wave.rs` solves the 2D wave equation `u_tt = c² ∇²u` with
explicit finite differences (leapfrog). Walls are cells pinned at `u = 0`,
which makes them perfect reflectors. Absorbing edges are a damping layer
("sponge") along the border that soaks up outgoing waves, ending on a border
that lets what is left pass out (Mur boundary). In the game, the sponge is a
hidden margin around the map, so the whole map behaves like open ground.
The waves move half a cell per solver step, and the game runs three steps
a tick (180 ticks a second): 1.5 cells a tick, faster than the ship
(`WAVE_STEPS_PER_TICK` in `tuning.rs`). A screen is 480 by 300 cells: the
waves are computed per cell, and drawn smoothly between cells; what is
drawn over them (ship, structures, overlay) is drawn per pixel.

A shot is a beam: a line of sources across the aim, doubled by a second
line one cell behind that plays the same signal inverted and delayed by the
time the wave takes to cross that cell. Behind the shooter the two lines
cancel, ahead they add up.

The map can be larger than the screen: the view follows the player (one
screen), and waves only live around it. Past the view's edges a damping
ramp half a screen thick fades them out, so they never travel much more
than about two screens across, and cells beyond it are not computed: the
cost depends on the view, not on the map's size (`WAVE_REACH` in
`tuning.rs`). Only that part of the waves is kept in memory, and it moves
with the view. The solver spreads each tick's rows over several threads (4
by default, at most one per core: `SOLVER_THREADS` in `tuning.rs` or the
`GAME_THREADS` environment variable); the result is the same, bit for bit,
whatever the number.

## Layout

- `crates/sim`: simulation core. Pure logic, deterministic, no graphics dependencies.
  - `wave.rs`: the solver (`WaveField`), borders and absorbing layer.
  - `sources.rs`: what drives the field: emitters, point and beam bursts.
  - `spectrum.rs`: which frequency passes where, by superposition.
  - `weapon.rs`: weapon rules: wavelength range, beam width and strength.
  - `structure.rs`: structures: scenery, mirrors, breakable, exchangers
    (`structure/exchanger.rs`), triggers and doors (`structure/lock.rs`);
    fixed, patrolling or heading for the ship; shields, generators; absorbing
    skin and damage.
  - `footprint.rs`: shapes of structures (any set of cells), their outline
    and skin rings.
  - `tuning.rs`: every gameplay balance value, to tune by playing.
  - `map.rs`: maps as data (size, start, structures), the view rule.
  - `map_text.rs`: maps drawn as text (see `maps/`).
  - `map_gen.rs`: random maps; `rng.rs`: the seeded random numbers.
  - `adventure.rs`: a level of the adventure: checkpoints, coming back, its end.
  - `boss.rs`: what bosses are made of, cut from the drawings of
    `art/monsters` (`boss/drawing.rs`); `arena/bosses.rs`: how they move and
    strike; in both, a file for each boss.
  - `path_gen.rs`: the maps of the levels, dug in solid rock; `path_gen/drawn.rs`: how they
    are put together from rooms drawn as text (`path_gen/rooms`), and what each level
    holds; `arena/dens.rs`: the enemies that live in a room; `arena/charge.rs`: wells, and
    the charge one carries; `arena/embers.rs`: what red heats and blue cools;
    `arena/ice.rs`: water that freezes; `arena/sand.rs`: sand, glass and panes, on the same blocks
    (`arena/blocks.rs`); `arena/panes.rs`: the glass that goes with a boss; `arena/storm.rs`: wet ground,
    wires, rods, and what lightning goes through; `arena/late.rs`: who does again what the ship did;
    `arena/steps.rs`: steps and half masks; `arena/glass.rs`: the great glass and one's image.
  - `survival.rs`: a game of the survival mode: waves, bosses that come back, score;
    `survival/packs.rs`: what each wave brings; `path_gen/drawn/fields.rs`: its fields, drawn
    in `path_gen/fields`, and the room of a boss alone; `arena/hunt.rs`: where packs come from
    on a field, and its own rules.
  - `waves.rs`: waves of enemies on a map from a file: what each wave brings, enemy kinds.
  - `arena.rs`: the game: map, structures, the player unit, a tick of play;
    `arena/medium.rs`: the waves kept around the view; `arena/enemies.rs`:
    generators, waves of enemies, ramming; `arena/flow.rs`: the enemies'
    way to the ship.
- `crates/music`: the music. Pure logic too: no sound card, no dependency.
  - `moment.rs`: what it is told of the game; `composer.rs` and `composer/`:
    what is played, and when, a file for each part; `harmony.rs`, `theme.rs`:
    scales, chords, motifs, the bosses' themes; `pattern.rs`: rhythms and the
    lines that follow them; `synth.rs` and `synth/`: tones and drums;
    `effects.rs`: hall, echo, limiter.
  - to change by ear, data only: `style.rs`, what is played; `sounds.rs`, how
    it sounds; `tuning.rs`, when each thing comes in, how loud.
  - `bin/render`: a scripted game to a sound file, or measured (`--check`).
- `crates/game`: frontend.
  - library (`lib.rs`): what the window and the snapshot tool share:
    `colors.rs`, `waves.rs` and `waves.glsl` (how the waves look, tearing as the fight gets
    fast), `hud.rs`, `echo.rs` (what the player steers), `shapes.rs`
    (what they are drawn with), `night.rs` (the dark of the wood), `decor.rs` and
    `decor/` (the rock in the theme of its chapter, what
    stands in it, mirrors, doors, dust); and the
    music's link to the game: `soundtrack.rs`, what it hears of it,
    `audio.rs`, how it is told, and `audio/card.rs`, the sound card (feature
    `sound`, on by default).
  - `lang.rs` and `lang/`: every text a player reads, a file for each language. To add one:
    a file with the same keys, a line in `Language`.
  - `main.rs`: window and main loop; `arena.rs`: the game view; `menu.rs`, `intro.rs`,
    `lands.rs`, `bestiary.rs`: the other screens, and what the last three share, `page.rs`;
    `backdrop.rs`: the rock, painted square by square on a thread of its own;
    `controls.rs`: mouse, keyboard and pad to commands; `pads.rs`: reads the pads;
    `view.rs`: layout, grid drawing, fixed timestep.
  - `bin/snapshot.rs`: headless snapshots of scripted game scenarios.

## License

Code: [GPL-3.0-or-later](LICENSE).
