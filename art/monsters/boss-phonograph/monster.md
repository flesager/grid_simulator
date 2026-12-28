# The Phonograph

![The Phonograph](concept.png)

## Idea

Let the late one speak, and be quiet at its back.

## Inspiration

Edison, 1877: a machine that says back what one told it. Checked, and **to correct in `bosses9.md`**: *the drum of 1877 was covered with tinfoil, not wax*. A company was set up in January 1878 to show it for money, James Redpath ran the shows ([Edison Papers](https://edison.rutgers.edu/life-of-edison/biographical-essays/tinfoil-phonograph/marketing-the-phonograph)). **Wax came with Bell and Tainter's patents of 1886**, and with Edison's own cylinders after 1887 ([Library of Congress](https://www.loc.gov/collections/edison-company-motion-pictures-and-sound-recordings/articles-and-essays/history-of-edison-sound-recordings/history-of-the-cylinder-phonograph/)). Halls and lectures first; that showmen worked fairs with it is attested for the 1890s, in their own trade press. So: "*born in 1877, on foil; on wax and at the fairs by the 1890s*". That people looked behind it for somebody was not found: keep it as a tale. **Ours**: an alley in its back, a horn that turns to who spoke. No dog, no maker's horn, no name on it.

## Fight

As in `target/design/bosses9.md`. In short:

- **Weak points**: the reed in the throat of the horn, **blue**, from the front only; the wheel of the crank, **green**, from behind only; once both are gone, the drum of wax, **red**, down the same alley, from behind only.
- *Front and back can never be hit from one place*: that is the whole fight.
- The crank that slips is askew, its springs out, its arm hanging aside.
- What it says back are plain shots; the horn swells first.

## Letters and colors

- `b` the reed, `g` the wheel of the crank, `r` the drum, or its marks on the lid; `#` brass, edges; `o` wood, lines. The alley behind and the inside of the horn are **empty** (`.`).
- **Without color**, as in chapters five and six: blue, thin lines; green, three bars; red, two wide bars. Shut things say it too, on a small dark plate 8 high: four thin lines, three bars, two wide ones.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side; sides not named are under 10 %. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 60.

![Crank up](shape.png) ![It slips](shape-slips.png) ![Crank gone](shape-no-crank.png) ![The drum](shape-drum.png) ![The horn](shape-horn.png) ![It swells](shape-horn-swells.png) ![Reed gone](shape-horn-spent.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 76 by 70 | (38, 40) | the case, crank up, lid on. `g` (26, 12, 50, 32), 24 by 20: behind 100 %, else 0 |
| `shape-slips` | 76 by 70 | (38, 40) | the crank has slipped. `g` (25, 10, 50, 34): behind 96 % |
| `shape-no-crank` | 76 by 70 | (38, 40) | crank gone, reed still there: nothing to hit on the case |
| `shape-drum` | 76 by 70 | (38, 40) | both gone, no lid. `r` (24, 33, 52, 58), 28 by 25: behind 100 %, else 0 |
| `shape-horn` | 54 by 72 | (27, 14) | the horn. `b` (17, 22, 37, 38), 20 by 16: front 100 %, else 0 |
| `shape-horn-swells` | 54 by 72 | (27, 14) | about to speak: its mouth 54 wide. `b` (17, 22, 37, 38): front 100 % |
| `shape-horn-spent` | 54 by 72 | (27, 14) | the reed gone: splinters |
| `shape-horn-spent-swells` | 54 by 72 | (27, 14) | the same, about to speak |

## Joints and centers

- **Two bodies.** The case: planted, turned round its point, 38 from the left, 40 from the top. The horn: turned round *its own* point, the pivot of its neck, **15 cells in front of the point of the case**; drawn over the case. They turn as one, but when it swings.
- The mouth is 60 in front of the pivot, 75 from the point of the case; swinging, the horn sweeps 62.
- *The neck draws back*: slide the pivot 5 cells backward in 0.9 s.
- The reed is 16 in front of the pivot, 31 from the point; the wheel of the crank 18 behind it, the drum 6 in front.
- The handle of the crank stands at the right, seen as in the file: it does not hide the wheel.

## To integrate it

- *Lamps*: none drawn on the body. A light that a body gives is white (`#`), never the yellow of a target.
- *Nothing is hollow* but the late one: the gaps in a body (`.`) are places where waves go in, not outlines.
- It has: turns, fans, arms (the horn).
- It lacks: remembers colors; turns to the last shot.
- The drum that turns before it speaks is not drawn (it is under its lid): a tremor of one cell, or the swelling horn alone.
- 76 by 70 for the case, with its handle; 48 by 72 for the horn, 54 when it swells. Reed 20 by 16, 18 to the eye; drum 28 by 25.
- A slow wave in the throat goes round the reed and out again: the walls send it back. Meant.
