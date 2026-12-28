# Narcissus

![Narcissus](concept.png)

## Idea

He has a late one too.

## Inspiration

Ovid, *Metamorphoses*, book III. Checked, in order: Echo, who can only say again the last words of others, loves him, is turned away, and wastes to a voice; *then* another whom he spurned prays, and Nemesis hears; then comes the pool. He hangs over it **"like a statue carved from Parian marble"**, his tears trouble the water and blur the face in it; he melts like wax; Echo gives him back his "alas" and his "goodbye"; a flower is found, white petals round a yellow heart. All that is in the fight. *One word for `bosses9.md`*: he was not only in love with himself, he first turned everybody away: "he never answered anyone" is right. **Ours**: ears that are two halves of a mask of the theatre, his cloak and its clasp, the hand mirror, and the one who gets up out of the water, late. Dressed, a statue; from no statue or painting in particular.

## Fight

As in `target/design/bosses9.md`. In short:

- **1.** `shape`, his cloak over the clasp. Called: `shape-called`, his chest to who called, his arms and cloak wide: the clasp, **blue**, bare behind.
- **2.** He walks *with his hands over his ears* (`shape-deaf`). He sings (`shape-sings`): the red ear bare on one side, the blue one on the other. Both answered: `shape-heart`, his hands to his heart, all bare.
- **3.** He is only marble (`shape-still`). The other one is hollow and wet, and has the heart, **green**: behind its mirror (`shape-other`), or bare in front too (`shape-other-down`).
- His mirror (`shape-looks`) and his tears (`shape-weeps`) say what comes.

## Letters and colors

- `b` the clasp, the right ear; `r` the left ear; `g` the heart; `m` mirrors; `#` marble, edges, the hollow one; `o` cloak, folds, curls, the mask's eye and laugh.
- **Without color**, as in the last chapter: blue, thin lines; green, three bars; red, two wide bars. **Shut**, what is to come is told by small studs in a pale plate, out of reach: one for blue, three for green, two for red. None here.
- **Hollow**: of all that is drawn for this boss, only the other one is; its lines are 2 cells.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 60.

![He looks at himself](shape.png) ![Called](shape-called.png) ![He sings](shape-sings.png) ![His hands to his heart](shape-heart.png) ![He will not hear](shape-deaf.png) ![One last look](shape-looks.png) ![He weeps](shape-weeps.png) ![The other one](shape-other.png) ![Its mirror down](shape-other-down.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 75 by 85 | (38, 42) | stage 1, he looks at himself; also each time he bends to the pool |
| `shape-called` | 75 by 85 | (38, 42) | `b` (29, 20, 48, 37), 19 by 17: behind 95 %, aslant 60 %, sides 6 %, front 0 |
| `shape-sings` | 75 by 85 | (38, 42) | `r` (6, 28, 27, 57), 21 by 29: left 55 %, front and behind 10 %, right 0; `b` (50, 33, 68, 51), 18 by 18: right 67 %, front and behind 11 %, left 0 |
| `shape-sings-red` | 75 by 85 | (38, 42) | only the red ear left |
| `shape-sings-blue` | 75 by 85 | (38, 42) | only the blue ear left |
| `shape-heart` | 75 by 85 | (38, 42) | `r` (5, 26, 29, 57), 24 by 31: left 97 %, front 75, behind 62; `b` (48, 32, 69, 52), 21 by 20: right 100 %, front 76, behind 62 |
| `shape-heart-red` | 75 by 85 | (38, 42) | only the red ear left |
| `shape-heart-blue` | 75 by 85 | (38, 42) | only the blue ear left |
| `shape-deaf` | 75 by 85 | (38, 42) | stage 2, between two songs |
| `shape-looks` | 75 by 85 | (38, 42) | one last look: the mirror comes |
| `shape-weeps` | 75 by 85 | (38, 42) | his face in his hands: the ring comes |
| `shape-still` | 75 by 85 | (38, 42) | stage 3, marble |
| `shape-other` | 75 by 85 | (38, 42) | the other one, all that is drawn; in several pieces |
| `shape-other-body` | 75 by 85 | (38, 42) | **its body**: arms, mirror, `g` (25, 28, 51, 52), 26 by 24: behind 100 %, aslant behind 84 %, sides 8 %, front 0 |
| `shape-other-down` | 75 by 85 | (38, 42) | its mirror down, drawn |
| `shape-other-down-body` | 75 by 85 | (38, 42) | its body: front 100 % as well |
| `shape-mirror` | 26 by 39 | (13, 26) | the hand mirror, thrown, its handle behind |
| `shape-pool` | 84 by 84 | (42, 42) | the pool, 84 across: a ground, no body |
| `shape-pool-rings` | 84 by 84 | (42, 42) | his tears in it |
| `shape-bud` | 27 by 24 | (14, 12) | a flower to come |
| `shape-flower` | 27 by 24 | (14, 12) | 27 by 24, white, its cup pale, *not yellow* |

## Joints and centers

- He and the other one have one box and one point, the middle of the shoulders: *the late one is laid exactly where he was*.
- The pool's rim is 42 from its middle, his hands 32 in front of his point: when he looks at himself, his point is some 72 from the middle of the pool.
- The mirror in his hand is at (-6, 35) from his point; thrown, it starts there.

## To integrate it

- It has: goes round, masks (the ears are two half masks), runs, rings, strikes.
- It lacks: a boss with a late one, whom he turns to, the pool.
- **The hollow one: load `-body`, draw the other file over it.** Its outline lets waves through; loaded as cells, it would shut its own heart in. So for all the drawn-only files (pool, flowers).
- 66 by 58 said the text; bent over the pool he is 50 by 67, cloak included, and the box of all poses is 75 by 85.
- **His image in the pool**: the pose of the moment, mirrored, dim (a third), full, *never hollow*, only inside the water, 37 round its middle. From stage 3 on there is none: it has got up.
- In stage 2 a wave from straight in front or behind reaches a tenth of an ear: one can wound it a little from there. He is sung to from the sides.
- The end, when he sees Echo: `shape-still`, turned to her.
