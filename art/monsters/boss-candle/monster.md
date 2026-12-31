# The Candle

![The Candle](concept.png)

## Idea

It burns down by itself. Blow the flame over its thinnest side.

## Inspiration

Any winter night, and Michael Faraday. **Confirmed**: six lectures on one candle, for young people, at the Royal Institution in London, *December 1860 and January 1861*, printed in 1861. He had given them before, in 1848: so "London, 1860" is right for those we have. **And he says the trick of this fight himself**, in the first lecture: *"If I made a current in one direction, my cup would be lop-sided, and the fluid would consequently run over"*. **The word "thief"**: confirmed, in a dictionary of common speech, Grose, 1811: a bit of the wick, burning, that falls on the tallow, melts it, makes it gutter, *"thus steals it away"*. It is an *old* word: write "was called a thief". And it is said of *tallow*, the cheap candles, more than of wax.

Sources: [the lectures, whole](https://www.gutenberg.org/ebooks/14474), [their last year](https://edu.rsc.org/feature/the-chemistry-of-candles/3007566.article), [Grose](https://words.fromoldbooks.org/Grose-VulgarTongue/t/thief-in-a-candle.html).

**For the page of the bestiary**: *nothing to change*.

**Ours**: the dish, its loop, the cup seen from above and its wall that gets shorter. **No face on it, on purpose**: a candle with a face, or a branched one with arms, is a known figure of an animated film. *It is told by its flame only*: that leans, shrinks, stands up. No church candle, no candle of a feast or of a grave.

## Fight

As in `target/design/bosses12.md`. In short:

- **Nothing to hit**: no file has a target. Three drawings for the wax that goes down, `shape`, `shape-half`, `shape-short`: *the wall before its cup gets shorter, the runs on the dish get thicker*. Change at 67 and at 50 parts in 100 of the wax; at 33 it falls over.
- **The flame is a piece of its own**, laid over the wick: `flame`; `flame-tall` as it flares up; `flame-low` after that, and under blue; `flame-leans` for red.
- `notch` on the rim, always seen, its thread hanging. Flame over the notch for 2.2 s: `runs` in its place for 1 s, then the notch elsewhere.
- `drop` and `pool`; `puff` and `puff-2`, in turn, in the spiral.
- **Stage 3**: `lying`, a wick at each end; `dish` stays behind, empty, and is a wall no more. *One stands in line with it and blows*: the flame lies along it, `flame-leans` turned to the other end.
- **The end**: `stub` with `flame-low`; the flame goes out; `window-lit` in the ice.

## Level

94, the Far North: the one warm thing. A rest between two fights: *it cannot be lost by not understanding*.

## Letters and colors

- No `b`, `g`, `r`: nothing on it is a target. `#` wax, flame, edges; `o` dish, melted wax, foot of the flame.
- **The flame is white**, gray at its foot, never yellow. *It lies on white wax*: its file has a dark line round it, and `notch` too: keep them.
- In the room the ice may shine a little, gray, round it: 100 cells, 60 when it is low.
- **Without color**: blue, thin lines; green, three bars; red, two wide bars; what is gone, a dark hole with three strokes in it, that stays in every pose. No dashes and no hollow outline: they mean other things.
- Body, floor and things beside it are white, black and gray in the room as well: *only `b`, `g`, `r` have a color*, from the start.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side (behind left: aslant, 45 degrees); a side not named is under 20 %; front is downward, right and left are those of the drawing. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in the bosses since 41.

![Tall](shape.png) ![Half](shape-half.png) ![Short](shape-short.png) ![Lying](shape-lying.png) ![Its dish](shape-dish.png) ![A stub](shape-stub.png) ![The flame](shape-flame.png) ![Tall](shape-flame-tall.png) ![Low](shape-flame-low.png) ![It leans](shape-flame-leans.png) ![It leans](shape-flame-leans-3.png) ![The notch](shape-notch.png) ![It runs](shape-runs.png) ![A drop](shape-drop.png) ![A pool](shape-pool.png) ![Smoke](shape-puff.png) ![A window](shape-window.png) ![Lit](shape-window-lit.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 108 by 82 | (54, 39) | tall; the wick 12 behind the point |
| `shape-half` | 108 by 82 | (54, 39) | half burnt; the wick 5 behind the point |
| `shape-short` | 108 by 82 | (54, 39) | short; the wick 1 before the point |
| `shape-lying` | 108 by 82 | (54, 39) | stage 3: on its side, a wick at each end |
| `shape-dish` | 108 by 82 | (54, 39) | its dish, empty, when it lies |
| `shape-stub` | 108 by 82 | (54, 39) | at the end; the wick 2 before the point |
| `shape-flame` | 52 by 54 | (18, 19) | the flame, upright, 26 across |
| `shape-flame-tall` | 52 by 54 | (18, 19) | it flares up, 38 across |
| `shape-flame-low` | 52 by 54 | (18, 19) | low, 15 across |
| `shape-flame-leans` | 52 by 54 | (18, 19) | it leans to the front |
| `shape-flame-leans-2` | 52 by 54 | (18, 19) | 22.5 degrees from there, to the right of the drawing |
| `shape-flame-leans-3` | 52 by 54 | (18, 19) | 45 degrees |
| `shape-flame-leans-4` | 52 by 54 | (18, 19) | 67.5 degrees |
| `shape-notch` | 29 by 34 | (15, -17) | the thin place of the rim, to the front, and its thread |
| `shape-runs` | 29 by 34 | (15, -17) | the rim gives way, to the front |
| `shape-drop` | 10 by 14 | (5, 6) | a drop |
| `shape-pool` | 29 by 29 | (14, 15) | hot wax on the ice, for a circle of 28; drawn only |
| `shape-puff` | 16 by 16 | (8, 8) | a puff of smoke |
| `shape-puff-2` | 14 by 14 | (7, 7) | another |
| `shape-window` | 16 by 21 | (8, 11) | a window in the ice, dark; drawn only, at a third of its strength |
| `shape-window-lit` | 14 by 17 | (7, 9) | the same, lit, at the end |

## Joints and centers

- Its point is the middle of the dish, in all six.
- **The wick**, from the point: (0, -12), (0, -5), (0, 1); lying, (-53, 0) and (53, 0); stub, (0, 2). *The point of each flame goes there.*
- **`notch` and `runs`**: their point is the middle of the cup, one cell behind the wick; it lies *outside* the map, 17 above its first row. Turn them round it: the notch is 25 from it.
- **Leaning in 16 ways**: the four files, by quarter turns.
- Lying: the middle of its length on its point.

## To integrate it

- It has: planted, circles, traces that burn, spiral, a strength worn down by its rule, wind.
- It lacks: a flame that leans by the red it feels; lying down, two bodies.
- **Sizes**: dish 84 across with its loop; candle 60 to 70; lying 108 by 46 with its drips, *its straight body 96 by 34*. Give the drips no body.
- The cup is drawn a little from the front, so the candle has a height one can see go. *Its body is the round of the dish*, in all three.
- **What tells the notch**: a dark gap in a white rim, and the only thread that hangs over the dish. If testers miss it: let a small `drop` fall from it every second.
- *No light that flickers*: the flame changes its drawing for a reason, or sways slowly.
