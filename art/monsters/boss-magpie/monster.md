# The Magpie

![The Magpie](concept.png)

## Idea

Let her have one of your voices, and use the other.

## Inspiration

The bird, and what villages say of her. Checked: that she steals what shines is told all over Europe; in 64 trials at Exeter, with shiny and blue screws, foil rings and foil, wild magpies touched a shiny thing *twice*, dropped it at once, and were wary of all of them, blue ones too (Shephard, Lea and Hempel de Ibarra, 2014). **To correct in `bosses11.md`, the page**: "she knows herself in a mirror" is no longer sure. Two of five hand-raised birds scratched off a mark they could only see in the glass (Prior, Schwarz and Guentuerkuen, 2008); a repeat with more, wild-caught birds found nothing (Soler and others, 2020). Say *"some say that she knows herself in a mirror"*. **Ours**: the voice as a bead with the sign of its color; she carries it with her head high. After no opera and no character: black and white as she is, no jewel on her, no clothes.

## Fight

As in `target/design/bosses11.md`. In short:

- **Aloft** (`shape`, `flies-2`): wings up, wings down. `shape-swoops`: wings back, claws out. `shape-drops`: claws open.
- **She missed**: `shape-looks`, on the ground, the next part bare in front: a wing let down, then her tail brought round, then her breast. The same as she preens after 7 s.
- **She has a voice**: `struts-blue-bead`, `struts-red-bead` and their `-2`. *Only the bead can be hit*, by the color it is; it hangs out of her beak in front of her.
- **Her beak falls open**: `shape-sits`, all that is left bare in front; `shape-bead-blue` or `-red` rolls back to you, a body of its own.
- `shape-scolds`, on the ground, tail and wings up. `shape-walks`, on the ground with nothing in her beak.
- *Wing gone*: a sewn one, right of the drawing. *Tail gone*: two quills, in every pose, and one sees it from afar.

## Level

89, the longest: every color with one voice.

## Letters and colors

- `b` wing, or the blue bead; `g` tail; `r` breast, or the red bead; `#` edges, shoulders, quills, beak, what she drops; `o` her black.
- The beads carry the same signs as the parts: *thin lines, she has the small voice; two wide bars, the big one*.
- **Without color**: blue, thin lines; green, three bars; red, two wide bars; what is gone, a sewn or mended place, that stays in every pose. No dashes and no hollow outline: they mean other things.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 70.

![Aloft](shape.png) ![Wings down](shape-flies-2.png) ![Stage 3](shape-red.png) ![She swoops](shape-swoops.png) ![She drops](shape-drops.png) ![She scolds](shape-scolds.png) ![She walks](shape-walks.png) ![The small voice](shape-struts-blue-bead.png) ![The big one](shape-struts-red-bead.png) ![Her wing](shape-looks.png) ![Her tail](shape-looks-green.png) ![Her breast](shape-looks-red.png) ![She sits](shape-sits.png) ![Stage 3](shape-sits-red.png) ![A bead](shape-bead-blue.png) ![Her nest](shape-nest.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 69 by 94 | (34, 46) | she flies, wings up; stage 1 |
| `shape-green` | 69 by 94 | (34, 46) | stage 2, a sewn wing |
| `shape-red` | 69 by 94 | (34, 46) | stage 3, no tail |
| `shape-flies-2` | 69 by 94 | (34, 46) | wings down |
| `shape-flies-2-green` | 69 by 94 | (34, 46) | stage 2 |
| `shape-flies-2-red` | 69 by 94 | (34, 46) | stage 3 |
| `shape-swoops` | 69 by 94 | (34, 46) | she swoops |
| `shape-swoops-green` | 69 by 94 | (34, 46) | stage 2 |
| `shape-swoops-red` | 69 by 94 | (34, 46) | stage 3 |
| `shape-drops` | 69 by 94 | (34, 46) | she drops what she has got |
| `shape-drops-green` | 69 by 94 | (34, 46) | stage 2 |
| `shape-drops-red` | 69 by 94 | (34, 46) | stage 3 |
| `shape-scolds` | 69 by 94 | (34, 46) | she scolds |
| `shape-scolds-green` | 69 by 94 | (34, 46) | stage 2 |
| `shape-scolds-red` | 69 by 94 | (34, 46) | stage 3 |
| `shape-walks` | 69 by 94 | (34, 46) | she walks, step 1 |
| `shape-walks-green` | 69 by 94 | (34, 46) | stage 2 |
| `shape-walks-red` | 69 by 94 | (34, 46) | stage 3 |
| `shape-walks-2` | 69 by 94 | (34, 46) | step 2 |
| `shape-walks-2-green` | 69 by 94 | (34, 46) | stage 2 |
| `shape-walks-2-red` | 69 by 94 | (34, 46) | stage 3 |
| `shape-struts-blue-bead` | 69 by 94 | (34, 46) | she struts with the small voice, step 1. `b` (26, 75, 42, 89), 16 by 14: behind right 33 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 56 % |
| `shape-struts-blue-bead-green` | 69 by 94 | (34, 46) | stage 2. `b` (26, 75, 42, 89), 16 by 14: behind right 33 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 56 % |
| `shape-struts-blue-bead-red` | 69 by 94 | (34, 46) | stage 3. `b` (26, 75, 42, 89), 16 by 14: behind right 33 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 56 % |
| `shape-struts-blue-bead-2` | 69 by 94 | (34, 46) | step 2. `b` (26, 75, 42, 89), 16 by 14: behind right 56 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 33 % |
| `shape-struts-blue-bead-2-green` | 69 by 94 | (34, 46) | stage 2. `b` (26, 75, 42, 89), 16 by 14: behind right 56 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 33 % |
| `shape-struts-blue-bead-2-red` | 69 by 94 | (34, 46) | stage 3. `b` (26, 75, 42, 89), 16 by 14: behind right 56 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 33 % |
| `shape-struts-red-bead` | 69 by 94 | (34, 46) | she struts with the big voice, step 1. `r` (23, 74, 45, 94), 22 by 20: behind right 43 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 59 % |
| `shape-struts-red-bead-green` | 69 by 94 | (34, 46) | stage 2. `r` (23, 74, 45, 94), 22 by 20: behind right 43 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 59 % |
| `shape-struts-red-bead-red` | 69 by 94 | (34, 46) | stage 3. `r` (23, 74, 45, 94), 22 by 20: behind right 43 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 59 % |
| `shape-struts-red-bead-2` | 69 by 94 | (34, 46) | step 2. `r` (23, 74, 45, 94), 22 by 20: behind right 61 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 41 % |
| `shape-struts-red-bead-2-green` | 69 by 94 | (34, 46) | stage 2. `r` (23, 74, 45, 94), 22 by 20: behind right 61 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 41 % |
| `shape-struts-red-bead-2-red` | 69 by 94 | (34, 46) | stage 3. `r` (23, 74, 45, 94), 22 by 20: behind right 61 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 41 % |
| `shape-looks` | 69 by 94 | (34, 46) | she looks on the ground: her wing. `b` (31, 48, 47, 70), 16 by 22: right 45 %, front right 89 %, front 100 %, front left 71 % |
| `shape-looks-green` | 69 by 94 | (34, 46) | her tail. `g` (23, 48, 45, 68), 22 by 20: right 65 %, front right 91 %, front 100 %, front left 100 %, left 50 % |
| `shape-looks-red` | 69 by 94 | (34, 46) | her breast. `r` (19, 49, 49, 70), 30 by 21: right 57 %, front right 90 %, front 100 %, front left 93 %, left 57 % |
| `shape-sits` | 69 by 94 | (34, 46) | she sits: all bare. `g` (46, 32, 69, 51), 23 by 19: behind 43 %, behind right 71 %, right 95 %, front right 100 %, front 61 %. `b` (3, 36, 22, 54), 19 by 18: behind 84 %, behind right 33 %, front 53 %, front left 100 %, left 100 %, behind left 100 %. `r` (19, 53, 49, 74), 30 by 21: right 57 %, front right 70 %, front 80 %, front left 67 %, left 57 % |
| `shape-sits-green` | 69 by 94 | (34, 46) | stage 2. `g` (46, 32, 69, 51), 23 by 19: behind 43 %, behind right 71 %, right 95 %, front right 100 %, front 61 %. `r` (19, 53, 49, 74), 30 by 21: right 57 %, front right 70 %, front 80 %, front left 67 %, left 57 %, behind left 37 % |
| `shape-sits-red` | 69 by 94 | (34, 46) | stage 3. `r` (19, 53, 49, 74), 30 by 21: behind right 37 %, right 57 %, front right 70 %, front 80 %, front left 67 %, left 57 %, behind left 37 % |
| `shape-bead-blue` | 16 by 17 | (8, 9) | the small voice. `b` (0, 0, 16, 17), 16 by 17: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-bead-red` | 22 by 22 | (11, 11) | the big voice. `r` (0, 0, 22, 22), 22 by 22: behind 100 %, behind right 100 %, right 100 %, front right 100 %, front 100 %, front left 100 %, left 100 %, behind left 100 % |
| `shape-spoon` | 8 by 21 | (4, 11) | a spoon, that falls |
| `shape-key` | 11 by 22 | (5, 11) | a key, that falls |
| `shape-ring` | 14 by 17 | (7, 8) | a ring, that falls |
| `shape-nest` | 41 by 38 | (20, 20) | her nest on its pole; drawn only |

## Joints and centers

- Her point is the middle of her back, between the wings; the same aloft and on the ground.
- **The bead's point in her beak**: (0, 35) from hers for the blue one, (0, 37) for the red one. It starts to roll from there.
- The end of her beak 34 in front of the point; her claws, for what she drops, 16.

## To integrate it

- It has: stalks, dashes, strikes, fans.
- It lacks: *Muffle*; the bead; the orange tree in a boss's room (`garden/tub-*`).
- **Sizes**: aloft 68 across and 76 long (66 by 44 said the text, without the tail); on the ground 32 across, 76 long; sitting 66 by 49. One box of 69 by 94, the bead in it.
- **The bead is 16 across for blue and 22 for red, not 12**: at 12 neither could be hit from across the room, and red wants 20.
- While she struts, *her front to the player*: the bead covers nothing of her, but her body shuts it from behind.
- `looks` and `sits`: front to the player too.
- Pecked bare, a clipped tree is its edge and its shade alone (letters `*` of the rim and `-` of `garden/tree-clipped-*`), *no leaf and no tag*: it gives no color.
- Echo's side: the empty muzzle and the head that looks aside are not drawn here.
