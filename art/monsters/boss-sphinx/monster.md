# The Sphinx

![The Sphinx](concept.png)

## Idea

She asks. Stand on the right answer.

## Inspiration

Greece, Thebes. **Confirmed**, Apollodorus, *Library*, 3.5.8: Hera sent her; a woman's *face*, the breast, feet and tail of a lion, the wings of a bird; she sat on Mount Phicium; who could not answer was eaten; when Oedipus had answered, she threw herself *from the citadel*. **To correct in `bosses12.md`**: he does not say "off her rock". Write *"threw herself from the height"*, or *"from the citadel"*. (The rock is of later books.) His riddle: *what has one voice, and goes on four feet, then two, then three?*

Sources: [Apollodorus and others on the Sphinx, in English](https://www.theoi.com/Ther/Sphinx.html), [the riddle](https://sites.pitt.edu/~edfloyd/Class1130/sphinx.html).

**For the page of the bestiary**: right as it is. *"What walks on four legs, then on two, then on three?"* may keep its form. If there is room, "with one voice" is the older riddle, and fits this game.

**Ours**: cast iron, with a seam and ribs, the two stumps of the casting still on her flat cap; a slate for her riddles; both paws on her head when somebody knows. The beaded locks and the sickle wings are those of the oldest Greek stone figures (6th century before our era), not copied from one. **Kept away from**: the great one of Egypt and its royal cloth; the talking sphinxes of films, of novels for children and of games. *Her breast is an iron plate, no more.* She is no goddess, nobody prays to her.

## Fight

As in `target/design/bosses12.md`. In short:

- **She lies** (`shape`), her slate before her. She asks: a picture on the slate, the same larger on the ground, three answers on the ground.
- **Stage 1**: `answer-*-cut` is right, two whole ones are wrong; `piece-*` is what is missing. *Three of them are made here as a trial*, from the maps of the crab (2), the moth and the eagle, the way the game would do it.
- **Stage 2**: one of sixteen `pair-*`, what was and what became of it; the answers `answer-fine`, `answer-middle`, `answer-broad`.
- **Stage 3**: `echo-hollow`, `echo-turned`, `echo-whole`; the last one is right.
- **Right**: `sits`, both paws on her head, *all that is left bare*. The stone on the left, the wing on the right, the plate in front.
- `paw`: one paw up, for the lane. `leaps`. `beats`: both wings out.
- **After her paw** she `yawns`: the stone of her ring, then a wing that has fallen open, then the plate.
- *What is gone*: a hole on her paw; a stump at her shoulder, without a wing; a hole on her breast. **The end**: `asleep`, on the third answer.

## Level

92, the forge: what did one learn on the way.

## Letters and colors

- `b` the stone of her ring; `g` her wing; `r` the plate on her breast; `#` edges, face, rivets; `o` cast iron, holes.
- When they are not bare: the stone is gray and small, the wing is dark, the plate is two lines under her chin.
- **The answers are white lines, no color**: three waves for blue, two for green, one, broad, for red, as on every sign. *So stage 2 asks for the wave and not for the color.*
- **Without color**: blue, thin lines; green, three bars; red, two wide bars; what is gone, a dark hole with three strokes in it, that stays in every pose. No dashes and no hollow outline: they mean other things.
- Body, floor and things beside it are white, black and gray in the room as well: *only `b`, `g`, `r` have a color*, from the start.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in the bosses since 41.

![She lies](shape.png) ![A paw](shape-paw.png) ![She leaps](shape-leaps.png) ![Her wings](shape-beats.png) ![The stone](shape-yawns.png) ![Her wing](shape-yawns-green.png) ![The plate](shape-yawns-red.png) ![All bare](shape-sits.png) ![Stage 2](shape-sits-green.png) ![Stage 3](shape-sits-red.png) ![Asleep](shape-asleep.png) ![Her slate](shape-slate.png) ![Water, ice](shape-pair-01.png) ![A heap, a window](shape-pair-05.png) ![Fine](shape-answer-fine.png) ![Middle](shape-answer-middle.png) ![Broad](shape-answer-broad.png) ![Cut](shape-answer-crab-cut.png) ![Its claw](shape-piece-crab.png) ![Hollow](shape-echo-hollow.png) ![Turned](shape-echo-turned.png) ![Whole](shape-echo-whole.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 93 by 83 | (46, 49) | she lies |
| `shape-green` | 93 by 83 | (46, 49) | stage 2, the blue part gone |
| `shape-red` | 93 by 83 | (46, 49) | stage 3, blue and green gone |
| `shape-paw` | 93 by 83 | (46, 49) | a paw up |
| `shape-paw-green` | 93 by 83 | (46, 49) | stage 2 |
| `shape-paw-red` | 93 by 83 | (46, 49) | stage 3 |
| `shape-leaps` | 93 by 83 | (46, 49) | she leaps |
| `shape-leaps-green` | 93 by 83 | (46, 49) | stage 2 |
| `shape-leaps-red` | 93 by 83 | (46, 49) | stage 3 |
| `shape-beats` | 93 by 83 | (46, 49) | her wings out |
| `shape-beats-green` | 93 by 83 | (46, 49) | stage 2 |
| `shape-beats-red` | 93 by 83 | (46, 49) | stage 3 |
| `shape-yawns` | 93 by 83 | (46, 49) | she yawns: the stone. `b` (9, 59, 29, 79), 20 by 20: front right 95 %, front 100 %, front left 95 %, left 65 %, behind left 40 % |
| `shape-yawns-green` | 93 by 83 | (46, 49) | her wing. `g` (65, 41, 91, 62), 26 by 21: behind right 67 %, right 90 %, front right 100 %, front 81 % |
| `shape-yawns-red` | 93 by 83 | (46, 49) | the plate. `r` (30, 56, 62, 77), 32 by 21: right 29 %, front right 97 %, front 100 %, front left 100 %, left 29 % |
| `shape-sits` | 93 by 83 | (46, 49) | somebody knew it: all bare. `b` (7, 23, 27, 40), 20 by 17: behind 45 %, front 60 %, front left 86 %, left 100 %, behind left 73 %. `g` (66, 46, 93, 66), 27 by 20: behind 37 %, behind right 84 %, right 100 %, front right 90 %, front 74 %. `r` (31, 56, 62, 76), 31 by 20: front right 46 %, front 65 %, front left 41 % |
| `shape-sits-green` | 93 by 83 | (46, 49) | wing and plate. `g` (66, 46, 93, 66), 27 by 20: behind 37 %, behind right 84 %, right 100 %, front right 90 %, front 74 %. `r` (31, 56, 62, 76), 31 by 20: front right 46 %, front 65 %, front left 41 % |
| `shape-sits-red` | 93 by 83 | (46, 49) | the plate alone. `r` (31, 56, 62, 76), 31 by 20: front right 46 %, front 65 %, front left 41 % |
| `shape-asleep` | 93 by 83 | (46, 49) | at the end |
| `shape-slate` | 46 by 42 | (23, 21) | her slate; drawn only |
| `shape-pair-01` | 40 by 18 | (20, 9) | water, then ice; the answer: *fine* |
| `shape-pair-02` | 40 by 18 | (20, 9) | ice, then water; the answer: *broad* |
| `shape-pair-03` | 40 by 18 | (20, 9) | lamp out, then lamp lit; the answer: *broad* |
| `shape-pair-04` | 40 by 18 | (20, 9) | lamp lit, then lamp out; the answer: *fine* |
| `shape-pair-05` | 40 by 18 | (20, 9) | heap, then window; the answer: *broad* |
| `shape-pair-06` | 40 by 18 | (20, 9) | window, then splinters; the answer: *fine* |
| `shape-pair-07` | 40 by 18 | (20, 9) | dust, then puddle; the answer: *fine* |
| `shape-pair-08` | 40 by 18 | (20, 9) | puddle, then dust; the answer: *broad* |
| `shape-pair-09` | 40 by 18 | (20, 9) | iron, then iron soft; the answer: *broad* |
| `shape-pair-10` | 40 by 18 | (20, 9) | iron soft, then iron set; the answer: *fine* |
| `shape-pair-11` | 40 by 18 | (20, 9) | vine, then vine cut; the answer: *fine* |
| `shape-pair-12` | 40 by 18 | (20, 9) | root, then ash; the answer: *broad* |
| `shape-pair-13` | 40 by 18 | (20, 9) | moss, then bare; the answer: *broad* |
| `shape-pair-14` | 40 by 18 | (20, 9) | hush, then hush wide; the answer: *fine* |
| `shape-pair-15` | 40 by 18 | (20, 9) | hush, then hush fine; the answer: *broad* |
| `shape-pair-16` | 40 by 18 | (20, 9) | mask, then mask open; the answer: *middle* |
| `shape-answer-fine` | 44 by 44 | (22, 22) | an answer of stage 2: blue |
| `shape-answer-middle` | 44 by 44 | (22, 22) | green |
| `shape-answer-broad` | 44 by 44 | (22, 22) | red |
| `shape-answer-crab` | 44 by 33 | (22, 17) | the crab, whole: wrong |
| `shape-answer-crab-cut` | 44 by 33 | (22, 17) | a claw missing: right |
| `shape-piece-crab` | 15 by 12 | (18, -4) | a claw, for the slate |
| `shape-answer-moth` | 44 by 32 | (22, 16) | the moth, whole: wrong |
| `shape-answer-moth-cut` | 44 by 32 | (22, 16) | a wing missing: right |
| `shape-piece-moth` | 18 by 21 | (-4, 14) | a wing, for the slate |
| `shape-answer-eagle` | 44 by 32 | (22, 17) | the eagle, whole: wrong |
| `shape-answer-eagle-cut` | 44 by 32 | (22, 17) | a tail missing: right |
| `shape-piece-eagle` | 8 by 11 | (4, 17) | a tail, for the slate |
| `shape-echo-hollow` | 38 by 45 | (18, 21) | an answer of stage 3: an outline; wrong |
| `shape-echo-turned` | 35 by 43 | (18, 21) | the heads the wrong way round; wrong |
| `shape-echo-whole` | 35 by 43 | (17, 21) | as one is; right |

## Joints and centers

- Her point is the middle of her back; the same in all poses. Lying, she reaches 31 in front of it and 35 behind.
- **The slate**: its point (0, 42) from hers, between her paws. A `pair` lies on it, point on point. *Before she sits up it slides to (0, 54)*: else it lies under her feet.
- A `piece` has the point of its answer: laid point on point it fills the hole. So its point may lie outside its own map.
- On the ground the pictures are the same maps, twice as large.

## To integrate it

- It has: sits, leaps, lanes, rings, darts, the medals.
- It lacks: the slate; outlines cut out; the list of questions.
- **Sizes**: 90 by 66 lying (84 by 62 said the text), 86 by 77 sitting up, for stone and wing beside her, 92 by 83 as she leaps.
- **Pairs**: ten come from the list in `bosses12.md`, six I took from the README (puddle and dust, a hot iron that sets, a root burnt, moss burnt, a hush opened by the big voice, a half mask). *Only the mask has green for an answer*: with the middle wave always there and nearly never right, players will leave it out. **Look for two or three more that green does**, or accept it.
- **Does a cut-out read at 44 cells?** The crab without a claw and the moth without a wing: yes, at once. The eagle without a tail: only if one looks twice. *Cut a limb that sticks out, a quarter of the outline at least.*
- The jigsaw is best with the two wrong ones whole, as here.
- The three answers stop nothing; they lie under everything.
