# The Hermit Crab

![The Hermit Crab](concept.png)

## Idea

Soft behind, it lives in the houses of others. Shut the door before it gets home.

## Inspiration

The animal, and nothing else: hermit crabs do change shells, fight over them, and queue for them; their belly is soft and bent to the right, one claw is larger than the other: all of it is in the drawing. Ours: the worn part of each shell, and the ice at the door.

## Fight

As in `target/design/bosses6.md`. In short:

- **Weak points**: in a shell, its worn part: whelk **blue**, snail **red**, cone **green**; naked, the belly, **green**.
- **Without their colors**: the three shells cannot be taken for one another: a tall spire, a flat spiral, a toothed cone.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay them over it. Cut by the game's own `drawing.rs`, in a private copy: they load, facing the four ways and turned. "Open": the share of a part's rim that a straight line reaches from that side.

![Naked](shape.png) ![Whelk](shape-whelk.png) ![Snail](shape-snail.png) ![Cone](shape-cone.png) ![In the whelk](shape-whelk-crab.png) ![In the snail](shape-snail-crab.png) ![In the cone](shape-cone-crab.png)

| File | Size | Colored part | Open | Point |
|---|---|---|---|---|
| `shape.txt`, the crab, naked | 52 by 70 | belly `g` (12, 0, 44, 29) | behind 100 %, sides 93 % | (26, 31) |
| `shape-whelk.txt` | 62 by 68 | worn `b` (0, 30, 62, 58) | sides 89 %, behind 52 % | (28, 48) |
| `shape-snail.txt` | 72 by 61 | worn `r` (0, 0, 72, 50) | behind 100 %, sides 96 % | (36, 41) |
| `shape-cone.txt` | 62 by 66 | worn `g` (0, 0, 62, 42) | behind 100 %, sides 90 % | (31, 46) |
| `shape-whelk-crab.txt`, `-snail-crab`, `-cone-crab` | 62 by 96, 72 by 89, 62 by 94 | the same cells as the empty shell | the same | the same |

- **Parts**: in every shell, `worn` then `body`; naked, `body` then `belly`. A shell has the same cells with and without its crab: only claws, legs and eyes come out in front. The worn part keeps what it has lost.
- **Into a shell**: lay the point of the crab 9 cells *before* the point of the shell: that is where it is drawn. It comes out forward.
- **The worn part is larger than asked** (34 by 26), and goes right to the edge: inside a white shell, no wave would have reached it.
- **The door**: the dark mouth, 24 wide, in the front of the shell; its middle is 15 cells before the point. Ice on it: a pale slab, 36 by 20, cracked, drawn by the code, as in the concept.
- **From in front, a shell is shut**: 0 to 29 %. One goes round, or waits for it to turn.
- **Changed**: the antennae are only in the concept: too thin for the grid.
