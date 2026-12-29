# The Bat

![The Bat](concept.png)

## Idea

Be behind a tree when it cries.

## Inspiration

The animal. Checked: **1793 is right** for Spallanzani, whose blinded bats flew as well as before; but *the ears* are Jurine's, Geneva, 1794, printed in English in 1798; nobody believed them until Griffin, from 1938 on. The leaf on the nose is true of horseshoe and leaf-nosed bats, *which mostly call through their nostrils*; others call with their mouth open, and some do both. Ours has the leaf and opens its mouth: a liberty, for the cry to be seen. Horseshoe bats do hang on a branch, wait, and listen for a moth that rustles: that is its rest on the trunk. **Ours**: ears that are laid back, held forward or wide open; eyes shut, for it never saw anything. No emblem, no spread wings on a disc, no cape, no blood.

## Fight

As in `target/design/bosses10.md`. In short:

- **Aloft, nothing to hit**: its ears are laid back, their dark side out.
- **It cries** (`shape-cries`): mouth wide open, ears held forward.
- **It hangs** on the trunk you hid behind (`shape-hangs`), head down, toward the front: both ears, its nose, its chest. Bare in front and from the sides, *never through the trunk*.
- **After a dive** it clings to the wall (`shape-clings`), its wings spread along it, its face to the room: the next part alone.
- *Ears gone*: two crumpled ends. *Nose gone*: a flat snout. They stay so in flight.

## Level

74: to call a trunk is known by now; to stand in its shade is new.

## Letters and colors

- `b` both ears, `g` the leaf, `r` its chest; `#` edges, fingers of the wings, teeth, feet; `o` fur, skin.
- **Without color**, as in the last chapters: blue, thin lines; green, three bars; red, two wide bars.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 70.

![It flies](shape.png) ![Stage 2](shape-green.png) ![Stage 3](shape-red.png) ![It cries](shape-cries.png) ![Wings up](shape-beats.png) ![It clings](shape-clings.png) ![Its nose](shape-clings-green.png) ![It hangs](shape-hangs.png) ![Its chest](shape-hangs-red.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 84 by 66 | (42, 33) | it flies, aloft; stage 1 |
| `shape-green` | 84 by 66 | (42, 33) | stage 2, no ears |
| `shape-red` | 84 by 66 | (42, 33) | stage 3, no ears, no leaf |
| `shape-cries` | 84 by 66 | (42, 33) | its mouth open: the ring comes |
| `shape-cries-green` | 84 by 66 | (42, 33) | stage 2 |
| `shape-cries-red` | 84 by 66 | (42, 33) | stage 3 |
| `shape-beats` | 84 by 66 | (42, 33) | wings up, cupped to the front: wind comes |
| `shape-beats-green` | 84 by 66 | (42, 33) | stage 2 |
| `shape-beats-red` | 84 by 66 | (42, 33) | stage 3 |
| `shape-clings` | 84 by 66 | (42, 33) | on the wall, which is behind it: both ears. `b` (13, 37, 33, 54), 20 by 17: front right 58 %, front 95 %, front left 100 %, left 82 %, behind left 26 %. `b` (51, 37, 71, 54), 20 by 17: behind right 25 %, right 82 %, front right 100 %, front 95 %, front left 55 % |
| `shape-clings-green` | 84 by 66 | (42, 33) | the same, its nose. `g` (31, 42, 53, 62), 22 by 20: behind right 24 %, right 60 %, front right 100 %, front 100 %, front left 100 %, left 65 %, behind left 25 % |
| `shape-clings-red` | 84 by 66 | (42, 33) | the same, its head aside: its chest. `r` (28, 13, 57, 38), 29 by 25: right 44 %, front right 84 %, front 66 % |
| `shape-hangs` | 84 by 66 | (42, 33) | on a trunk, which is behind it, head down: all bare. `r` (27, 13, 57, 41), 30 by 28: right 46 %, left 43 %. `b` (13, 37, 33, 54), 20 by 17: front right 32 %, front 90 %, front left 100 %, left 82 %, behind left 26 %. `b` (51, 37, 71, 54), 20 by 17: behind right 25 %, right 82 %, front right 100 %, front 90 %, front left 30 %. `g` (31, 41, 53, 62), 22 by 21: right 38 %, front right 95 %, front 100 %, front left 95 %, left 38 % |
| `shape-hangs-green` | 84 by 66 | (42, 33) | stage 2. `r` (27, 13, 57, 41), 30 by 28: right 54 %, front right 42 %, front left 39 %, left 50 %. `g` (31, 41, 53, 62), 22 by 21: behind right 24 %, right 57 %, front right 100 %, front 100 %, front left 100 %, left 62 %, behind left 25 % |
| `shape-hangs-red` | 84 by 66 | (42, 33) | stage 3, its head aside. `r` (28, 13, 57, 38), 29 by 25: right 68 %, front right 91 %, front 66 % |
| `shape-moth` | 14 by 9 | (7, 5) | a moth, blown along |

## Joints and centers

- One body; its point is the middle of its back.
- **Hanging**: its claws are 27 cells behind the point. The middle of the trunk of 24 is 39 behind it, straight.
- **Clinging**: the wall is 32 cells behind the point; its thumbs touch it.
- The ring starts from its mouth, 26 cells in front of the point; the moths from its wings.

## To integrate it

- It has: stalks, dashes, strikes, wind, shade as for eyes.
- It lacks: a ring that touches one or not; hanging on a trunk.
- **Its face is to the front, also when it hangs and clings**: turn it so that its *behind* is at the trunk or the wall. It dives front first: as it lands it turns by half.
- *Hanging, turn it round the trunk toward the middle of the room*, so that the player comes round the trunk and finds it.
- Hanging, 60 by 62 (46 by 56 said the text): its open ears.
- In stage 1 the chest is behind the ears and the leaf: from straight in front nothing reaches it, from the sides 43 %.
- `shape-*-red` of hanging and clinging are not symmetrical: the head is on the left of the drawing; mirror them if the player comes from there.
- The trunk's shade on the ground, and the ring that breaks on it, as in the picture.
