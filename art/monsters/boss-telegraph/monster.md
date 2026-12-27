# The Telegraph

![The Telegraph](concept.png)

## Idea

Cut the line while the message runs.

## Inspiration

The machine: Morse's key, wires, glass insulators, a tape. **What is true, and when**: lightning on telegraph lines was studied from the start (Joseph Henry, *On the Relation of Telegraph Lines to Lightning*, June 1846), and a book of the time tells of poles, wires, magnets and "the entire telegraph office" destroyed by it. The offices that wrote *without a battery*, and the shocks to the operators, are known best from another storm, that of the sun: the aurora of **28 August to 2 September 1859**, when Boston and Portland talked for two hours on it, batteries unhooked. `bosses8.md` puts that in the 1840s: say 1859, or say lightning. "Thrown off their chairs" was not found: *stunned* was (Prescott, 1859). **Ours**: the drums, the bays, the desk. No firm, no emblem.

## Fight

As in `target/design/bosses8.md`. In short:

- **Weak points**: what is on the bobbin of each drum: left **blue**, middle **green**, right **red**.
- Shut, each has a shutter of brass with a slit, that shows its color. When its message is burnt back, the shutter bursts and bends over the desk: open in front.
- The key is what is to be watched: up, slanted; down, straight, its knob on the contact.

## Letters and colors

- `b`, `g`, `r` tape; `#` brass, glass, edges; `o` wood. Round a bobbin it is **empty** (`.`).
- **Without color**, as in all this chapter: blue, thin lines; green, three bars; red, two wide bars. Here the lines stand upright, and what is colored has corners: bobbins, not balls.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay a pose over it, turn the body round it; it is written in each file as well. All poses of one body have the same size and the same point, so one replaces another without a jump. "Open": the share of a part's rim that a straight line reaches from that side. **Dark shells** are `o`, solid dark cells, inside a white edge, `#`, as in levels 41 to 50.

![All shut](shape.png) ![Red open](shape-red.png) ![All open](shape-open.png) ![Key up](shape-key.png) ![Key down](shape-key-down.png) ![Message](shape-message.png)

| File | Size | Point | What |
|---|---|---|---|
| `shape` | 174 by 51 | (85, 23) | all shut. Slits 2 high: `b` (19, 32, 37, 34), `g` (74, 32, 96, 34), `r` (128, 31, 156, 33) |
| `shape-blue` | 174 by 51 | (85, 23) | left open. `b` (18, 24, 38, 42), 20 by 18: front 100 % |
| `shape-green` | 174 by 51 | (85, 23) | middle open. `g` (73, 23, 97, 43), 24 by 20: front 100 % |
| `shape-red` | 174 by 51 | (85, 23) | right open. `r` (127, 20, 157, 44), 30 by 24: front 100 % |
| `shape-open` | 174 by 51 | (85, 23) | all three open, as above |
| `shape-key` | 42 by 18 | (21, 10) | the key, up; its own piece |
| `shape-key-down` | 42 by 18 | (21, 10) | the key, down |
| `shape-message` | 4 by 26 | (2, 13) | a dot, a dash, a dot. A light that runs, not a body; in three pieces, downward |

## Joints and centers

- Planted, its back to the wall. Its point: the middle, 85 from the left, 23 from the top.
- **The key** is laid over the desk with its point (the pivot) at (85, 8): 15 cells behind the point of the desk. Two files, one point: swap them to tap.
- **Lines** leave in front of each bay, at 57 to the left, 0 and 57 to the right of the point, 28 cells in front of it.
- The message is 4 wide and 26 long; turn it along the line.

## To integrate it

- It has: planted, lanes, strikes, fans.
- It lacks: something that runs along a line and comes back. The message is to be drawn as a light, on the ground.
- To have two open at once: `shape-open`, and keep the third sheltered by the rules.
- 174 by 51 in place of 170 by 44: three bays bulge in front, else the red drum had no room under the key.
