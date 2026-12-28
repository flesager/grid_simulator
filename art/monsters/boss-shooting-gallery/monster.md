# The Shooting Gallery

![The Shooting Gallery](concept.png)

## Idea

The ducks watch you. They do not watch your late one.

## Inspiration

The fairground stall. Checked: a patent of 1899 ([Jeffers, US 631,720](https://patents.google.com/patent/US631720A/en)) has *ducks hinged on an endless chain, that a shot tips over, and that a guard sets up again* where they come back: that is our rail, and our jam. At Coney Island Mangels sold the same on a chain he called the "Slide" ([Collectors Weekly](https://www.collectorsweekly.com/articles/fun-with-guns-the-art-of-the-arcade-target/)). **To correct in `bosses9.md`**: say *the end of the 19th century*, not the 19th century as a whole; and the ducks that collectors keep are of **cast iron**. Sheet metal is given for English ones by dealers only, so *tin* is a freedom, for the sound. The guns with corks were not checked. **Ours**: the stall is turned round, its guns aim at you; the ducks have learnt. No maker's target was copied, and no figure of a person is among them.

## Fight

As in `target/design/bosses9.md`. In short:

- **Weak points**: the painted side of each duck, two **blue**, two **green**, one **red**; then the key, **red**.
- *Up*: the eye is on you, the side is bare from the front. *Flat*: the same eye on you, wide open, a dark sliver of a duck; nothing to hit. *Back* (hit, or its fellow is): head thrown back, a cross for an eye, over in the chain; bare.
- So a flat one is never taken for a beaten one: **an eye, or a cross**.

## Letters and colors

- `b`, `g`, `r` the painted side of a duck, the key; `#` tin, bill, edges, rail; `o` head, wood, awning, waves, lines.
- **Without color**, as in chapters five and six: blue, thin lines; green, three bars; red, two wide bars. Shut things say it too, on a small dark plate 8 high: four thin lines, three bars, two wide ones.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side; sides not named are under 10 %. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 60.

![The stall](shape.png) ![Barrels up](shape-barrels.png) ![Hatches open](shape-open.png) ![Up](shape-duck-blue.png) ![Flat](shape-duck-blue-flat.png) ![Back](shape-duck-blue-back.png) ![Green](shape-duck-green.png) ![Red](shape-duck-red.png) ![Key](shape-key.png) ![Its edge](shape-key-edge.png) ![Flat](shape-key-flat.png) ![Gun](shape-gun.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 246 by 48 | (123, 24) | the stall. The trough of the ducks, `.`, x 41 to 205, y 36 to 47, open in front; nothing to hit |
| `shape-barrels` | 246 by 48 | (123, 24) | five barrels up, their muzzles at x 63, 93, 123, 153, 183, y 32 |
| `shape-open` | 246 by 48 | (123, 24) | both hatches open: the ducks leave by them |
| `shape-duck-blue` | 44 by 42 | (22, 23) | up. `b` (14, 21, 31, 38), 17 by 17: front 94 %, behind 29 %, sides 18 % |
| `shape-duck-blue-flat` | 44 by 42 | (22, 23) | flat: a sliver, 0 % |
| `shape-duck-blue-back` | 44 by 42 | (22, 23) | tipped back. `b` (13, 22, 31, 39): front 72 %, left 35 %, right 53 % |
| `shape-duck-green` | 44 by 42 | (22, 23) | up. `g` (12, 19, 33, 39), 21 by 20: front 86 %, behind 43 %, sides 20 % |
| `shape-duck-green-flat` | 44 by 42 | (22, 23) | flat, 0 % |
| `shape-duck-green-back` | 44 by 42 | (22, 23) | tipped back. `g` (11, 19, 33, 39): front 68 %, left 40 %, right 50 % |
| `shape-duck-red` | 44 by 42 | (22, 23) | up. `r` (9, 16, 36, 39), 27 by 23: front 81 %, behind 22 %, sides 17 % |
| `shape-duck-red-flat` | 44 by 42 | (22, 23) | flat, 0 % |
| `shape-duck-red-back` | 44 by 42 | (22, 23) | tipped back. `r` (8, 17, 36, 39): front 64 %, behind 25 %, left 41 %, right 55 % |
| `shape-key` | 28 by 29 | (14, 17) | broad side. `r` (0, 7, 28, 28), 28 by 21: front and sides 100 %, behind 57 % |
| `shape-key-edge` | 28 by 29 | (14, 17) | its narrow edge: a line, 0 % |
| `shape-key-flat` | 28 by 29 | (14, 17) | laid flat, 0 % |
| `shape-gun` | 13 by 43 | (6, 23) | the gun, front downward; nothing to hit |

## Joints and centers

- **The stall** is planted: its point is its middle, 123 from the left, 24 from the top.
- **Ducks**: point 8 cells in front of the point of the stall; the belly then stands level with the front edge. Centers between 100 to the left and 100 to the right: *there the duck is all under a post*. Five ducks, **40 apart, a loop of 200**: one goes in on one side as it comes out on the other. **Draw the stall over the ducks at the posts** (or let them fade within 20 cells of the end).
- One duck gone leaves a gap of 44 between two others, as the text asks.
- They are drawn going to the right; going left, the mirrored poses.
- **Key**: point 8 in front as well, in the middle; its stem reaches the rail.
- **Gun**: its point is 19 in front of its ring. The chain is not drawn: links of 4, as in the picture.

## To integrate it

- *Lamps*: none drawn on the body. A light that a body gives is white (`#`), never the yellow of a target.
- *Nothing is hollow* but the late one: the gaps in a body (`.`) are places where waves go in, not outlines.
- It has: wall-bound, fans, lanes, runs, opens part by part.
- It lacks: *lies flat when fired at*. A volley that is seen but not heard would be the late one's: they must ask who fired.
- **Sizes changed**: the stall is 246 by 48, not 210 by 44: with posts that hide a whole duck it cannot be shorter. In a room of 276, 15 are left on each side. Over 130 by 110, meant. Ducks 34 to 42 wide with tail and bill, 28 to 34 high; blue 17 by 17 (18 by 16 asked), key 28 by 21.
- *The rail is one*, not two: the way back is under the waves.
- The bar of the rail is hidden where barrels stand: only in `shape-barrels`.
