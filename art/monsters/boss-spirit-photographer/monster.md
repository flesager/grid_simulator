# The Spirit Photographer

![The Spirit Photographer](concept.png)

## Idea

Be two in the picture.

## Inspiration

William H. Mumler, an engraver of Boston: a first "spirit" on a plate in 1861 or 1862 (both are given), a studio, then New York, and **a trial for fraud there in 1869; he was let go, for nobody could prove how he did it** ([Wikipedia](https://en.wikipedia.org/wiki/William_H._Mumler), [History](https://www.history.com/articles/spirit-photography-civil-war-william-mumler)). *That the plate had served twice is what is generally believed, not what was proved*: to say so in `bosses9.md`. **The tray is of a later time**: powder of magnesium that flashes is from 1887 (Miethe and Gaedicke), the ribbon that burns is older (1860s, from memory; [a history](https://en.wikipedia.org/wiki/Flash_(photography))). We keep the tray: he has gone on for thirty years. **Ours**: no man at all, a camera that walks under its own cloth. No portrait of Mumler, no picture of his redrawn; the dead of others are not joked about.

## Fight

As in `target/design/bosses9.md`. In short:

- **Weak points**: what works it, under the cloth, **green**, then **blue**: from straight behind only. At the end the lens, **red**, from the front.
- *Cloth down*: all shut, the color on it. *Lifted* (it changes a plate): the cloth is thrown forward over the box. *Fallen* (two on one plate): no cloth, a cracked plate across its back.
- **Last stage: the other way round**, one has to stand in front of it, where the frame is.
- The three legs stand right, left, and back to the right; the tray back to the left: *straight behind it the way is free*.

## Letters and colors

- `g`, `b` what works it, `r` the lens, or their marks on the cloth and in the glass; `#` legs, brass, edges, tray; `o` cloth, wood, bellows, lines.
- **Without color**, as in chapters five and six: blue, thin lines; green, three bars; red, two wide bars. Shut things say it too, on a small dark plate 8 high: four thin lines, three bars, two wide ones.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side; sides not named are under 10 %. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 60.

![Cloth down](shape.png) ![Lifted](shape-lifted.png) ![Fallen](shape-fallen.png) ![Blue](shape-blue-lifted.png) ![A leg folded](shape-fold-left.png) ![Lens shut](shape-red.png) ![Lens bare](shape-red-open.png) ![Tray](shape-tray.png) ![It smokes](shape-tray-smokes.png) ![The cloth](shape-cloth.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 81 by 72 | (38, 33) | stage 1, cloth down, 0 % |
| `shape-lifted` | 81 by 72 | (38, 33) | `g` (26, 11, 50, 32), 24 by 21: behind 100 %, else 0 |
| `shape-fallen` | 81 by 72 | (38, 33) | `g` (26, 11, 50, 32): behind 100 %, else 0 |
| `shape-fold-left` | 81 by 72 | (38, 33) | stage 1, the left leg folded |
| `shape-fold-right` | 81 by 72 | (38, 33) | the right leg folded |
| `shape-fold-back` | 81 by 72 | (38, 33) | the leg behind folded |
| `shape-blue` | 81 by 72 | (38, 33) | stage 2, cloth down, 0 % |
| `shape-blue-lifted` | 81 by 72 | (38, 33) | `b` (28, 12, 48, 31), 20 by 19: behind 100 %, else 0 |
| `shape-blue-fallen` | 81 by 72 | (38, 33) | `b` (28, 12, 48, 31): behind 100 %, else 0 |
| `shape-blue-fold-left` | 81 by 72 | (38, 33) | stage 2, left leg |
| `shape-blue-fold-right` | 81 by 72 | (38, 33) | right leg |
| `shape-blue-fold-back` | 81 by 72 | (38, 33) | leg behind |
| `shape-red` | 81 by 72 | (38, 33) | stage 3, lens shut, its back burnt out, 0 % |
| `shape-red-open` | 81 by 72 | (38, 33) | lens bare. `r` (24, 49, 52, 72), 28 by 23: front 100 %, sides 26 % |
| `shape-red-fold-left` | 81 by 72 | (38, 33) | stage 3, left leg |
| `shape-red-fold-right` | 81 by 72 | (38, 33) | right leg |
| `shape-red-fold-back` | 81 by 72 | (38, 33) | leg behind |
| `shape-tray` | 24 by 26 | (12, 18) | its tray, powder in it; a body of its own |
| `shape-tray-smokes` | 24 by 26 | (12, 18) | put down, smoking |
| `shape-cloth` | 40 by 29 | (19, 15) | the cloth on the floor: a picture on the ground, that stops nothing |

## Joints and centers

- **The camera**: turned round its point, 38 from the left, 33 from the top, the middle of its box; the lens looks downward in the files.
- **The tray**: held, its point is on (7, 6) of the camera's file, 31 to the left of the point and 27 behind; it need not turn with the body. Put down, it stays where it is, and the arm is empty.
- **Legs**, for the three lanes, feet as seen in the file: left, 38 to the left and 32 in front; right, the same on the right; behind, 43 to the right and 33 behind. Lanes start at the hips: (-19, 9), (19, 9), (19, -14) from the point, at 128, 52 and -38 degrees (0 is right, 90 in front). *They do not go straight ahead: to aim one at you, it turns first.*
- **To walk**: left, right, behind folded in turn, 0.25 s each.
- **The frame**: 84 wide, white, no body: corners of 9 by 9, 2 thick, a tick of 3 at the middle of each side, inside as good as empty (7 % of white). It starts 38 in front of the point, before the feet.

## To integrate it

- *Lamps*: none drawn on the body. A light that a body gives is white (`#`), never the yellow of a target.
- *Nothing is hollow* but the late one: the gaps in a body (`.`) are places where waves go in, not outlines.
- It has: stalk, lanes, strikes.
- It lacks: a frame that follows, then stops; two in it. The ring on the dotted line is a circle of 3.4 round, 0.8 thick.
- **81 by 72 in place of 60 by 56**, for the legs: the box and its cloth are 48 by 60. Its strikes by the legs then start farther out. Waves pass between box and legs.
- The light of the tray: a white frame that fades in half a second, over the floor inside the frame only.
- *He* in the text is *it* here: nobody is under the cloth. If the user prefers "he", nothing changes in the drawing.
