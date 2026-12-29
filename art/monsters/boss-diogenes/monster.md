# Diogenes

![Diogenes](concept.png)

## Idea

Take his lamp: his jar goes with it.

## Inspiration

Diogenes of Sinope, 4th century BC, as Diogenes Laertius tells him (*Lives of the Eminent Philosophers*, book VI, read in Yonge's translation, 1853, public domain). Checked: a great jar in the temple of the Mother of the Gods for a house; a lamp lit by day, *"I am looking for a man"* (not "an honest man", that came later); *"cease to shade me from the sun"*; the plucked cock, and Plato's answer, "with broad flat nails". He was the first to **fold his cloak double, and slept in it** (his blanket), carried a wallet with his food (his satchel), took a staff after an illness. **To correct in `bosses10.md`**: his cup, he *threw it away* when he saw a child drink from its hands, he did not break it; another child, eating lentils from a crust of bread, cost him his bowl or spoon. A youth once broke his jar, and Athens gave him a new one. **Ours**: the jar cracked and held with three staples of lead, as the Greeks did mend them; *all he owns, in his arms*. After no painting: the known ones show him seated, half bare; ours has a coat, or a shirt.

## Fight

As in `target/design/bosses10.md`. In short:

- **In his jar** (`shape`, with `shape-jar` over his back): elbows on the ground, nothing to hit.
- **He looks for a man** (`shape-lifts`): one eye shut, the lamp on his open hand. Then he leans out (`shape-leans`) and holds out the next part, bare in front, his jar behind him.
- **He rolls his jar**: `shape-pushes`, and before him `shape-jar-rolls` and `-rolls-2` in turn.
- **Robbed** (`shape-robbed`): no lamp, no jar; he hugs his three things and grumbles. *All that is left is bare in front and at the sides; his back shuts the rest.* What is broken: an empty hand held up.
- *Satchel gone*: none on his hip. *Blanket gone*: no coat, a patched shirt. They stay so in every pose.
- The chicken is all target.

## Level

73, with the lantern: who has carried one across a room knows what goes with it.

## Letters and colors

- `b` satchel, `g` blanket, rolled up, `r` bowl; the chicken is `g`; `#` edges, skin, hair, stick; `o` cloth, clay.
- **Without color**, as in the last chapters: blue, thin lines; green, three bars; red, two wide bars.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 70.

![At home](shape.png) ![In his shirt](shape-red.png) ![He looks for a man](shape-lifts.png) ![He pushes](shape-pushes.png) ![His stick](shape-strikes.png) ![His satchel](shape-leans.png) ![His blanket](shape-leans-green.png) ![His bowl](shape-leans-red.png) ![Robbed](shape-robbed.png) ![Robbed, stage 3](shape-robbed-red.png) ![The jar](shape-jar.png) ![It rolls](shape-jar-rolls.png) ![His lamp](shape-lamp.png) ![The chicken](shape-chicken.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 70 by 69 | (35, 30) | in his jar, or standing; stage 1 |
| `shape-green` | 70 by 69 | (35, 30) | stage 2, no satchel |
| `shape-red` | 70 by 69 | (35, 30) | stage 3, in his shirt |
| `shape-lifts` | 70 by 69 | (35, 30) | an open hand, the lamp on it |
| `shape-lifts-green` | 70 by 69 | (35, 30) | stage 2 |
| `shape-lifts-red` | 70 by 69 | (35, 30) | stage 3 |
| `shape-pushes` | 70 by 69 | (35, 30) | both hands flat, head down |
| `shape-pushes-green` | 70 by 69 | (35, 30) | stage 2 |
| `shape-pushes-red` | 70 by 69 | (35, 30) | stage 3 |
| `shape-strikes` | 70 by 69 | (35, 30) | his stick over his shoulder |
| `shape-strikes-green` | 70 by 69 | (35, 30) | stage 2 |
| `shape-strikes-red` | 70 by 69 | (35, 30) | stage 3 |
| `shape-leans` | 70 by 69 | (35, 30) | he holds out his satchel. `b` (25, 49, 44, 65), 19 by 16: right 38 %, front right 76 %, front 100 %, front left 73 %, left 38 % |
| `shape-leans-green` | 70 by 69 | (35, 30) | his blanket. `g` (25, 47, 45, 67), 20 by 20: right 40 %, front right 71 %, front 100 %, front left 75 %, left 40 % |
| `shape-leans-red` | 70 by 69 | (35, 30) | his bowl. `r` (21, 48, 49, 69), 28 by 21: right 48 %, front right 85 %, front 100 %, front left 81 %, left 48 % |
| `shape-robbed` | 70 by 69 | (35, 30) | robbed: all bare. `g` (46, 27, 67, 46), 21 by 19: behind 71 %, behind right 91 %, right 100 %, front right 100 %, front 71 %. `b` (4, 29, 24, 45), 20 by 16: behind 20 %, front 70 %, front left 95 %, left 100 %, behind left 62 %. `r` (21, 44, 49, 65), 28 by 21: right 57 %, front right 88 %, front 100 %, front left 85 %, left 52 % |
| `shape-robbed-green` | 70 by 69 | (35, 30) | stage 2. `g` (46, 27, 67, 46), 21 by 19: behind 71 %, behind right 91 %, right 100 %, front right 100 %, front 71 %. `r` (21, 44, 49, 65), 28 by 21: right 57 %, front right 88 %, front 100 %, front left 85 %, left 62 % |
| `shape-robbed-red` | 70 by 69 | (35, 30) | stage 3, two empty hands. `r` (21, 44, 49, 65), 28 by 21: right 62 %, front right 88 %, front 100 %, front left 85 %, left 62 % |
| `shape-jar` | 76 by 64 | (38, 33) | the jar, its mouth to the front; armor |
| `shape-jar-rolls` | 64 by 76 | (31, 38) | it rolls to the front, its axis across: 64 wide, 76 long; armor |
| `shape-jar-rolls-2` | 64 by 76 | (31, 38) | the same, the crack further round |
| `shape-lamp` | 12 by 18 | (6, 8) | his lamp, lit, the flame to the front; no body |
| `shape-chicken` | 32 by 42 | (16, 20) | the plucked chicken, running to the front. `g` (0, 9, 32, 37), 32 by 28: behind 50 %, behind right 48 %, right 68 %, front right 66 %, front 56 %, front left 66 %, left 68 %, behind left 38 % |

## Joints and centers

- His point is the middle of his chest; the jar's, the middle of its belly.
- **In the jar**: his point 37 cells in front of the jar's; draw him first, *the jar over him*. The lamp beside it, 48 or less from the jar's point.
- **Pushing**: the jar's point 66 in front of his. `jar-rolls` lies as it rolls: do not turn it by a quarter again.
- **The lamp on his hand**: its point at (27, 22) from his.
- His stick reaches 39 from his point.

## To integrate it

- It has: lives in a shell, settles and rolls, lanes, the thing that follows.
- It lacks: a lamp one takes and that goes back; the jar there by its light.
- He is 53 by 42 in his coat, 63 by 51 with his arms full (32 by 34 said the text): three parts of the least size side by side need that. The jar is 76 by 64 (74 by 62): *it rolls in a lane of 64*.
- **He must face the player while he is robbed**: he follows, so he does. From behind there is nothing.
- *The lamp in the player's hand must stay more than 20 cells from him*, or it lights what is bare: he walks 0.5, one flies 0.9.
- No outline in dashes was made for the jar: by the rule nobody sees it. If you want one with the outlines on, `dashed()` in `t71.py` makes it from `shape-jar`.
- One pose more than asked: `strikes`, for his stick.
