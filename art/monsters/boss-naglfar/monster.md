# Naglfar

![Naglfar](concept.png)

## Idea

A ship made of the nails of the dead. Never beside her; and shut the water before her bow.

## Inspiration

The *Edda*: Snorri (*Gylfaginning*) says she is made of the nails of the dead, who must not be buried with their nails uncut, or she will be ready the sooner; she comes loose in the great flood at the end of the world, and Hrym steers her. The older poem (*Voluspa*) names her, and has Loki at the helm. Some scholars doubt that the name meant nails at first. So `bosses6.md` is right. **Ours**: ice that holds her, the shields that fall, her nails as shots. No crew, no skull, no head of a dragon at the bow, no sail: she is known by her scales.

## Fight

As in `target/design/bosses6.md`. In short:

- **Weak points**: the steering oar, **blue**, at the stern; two planks on each side, **green**, bare while she is caught; then the hold, **red**.
- **Without its colors**: the oar is a blade that stands out; the planks run along her; the hold is cut across by ribs.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them. The *point* is the same place of the body in each file: lay them over it. Cut by the game's own `drawing.rs`, in a private copy: they load, facing the four ways and turned. "Open": the share of a part's rim that a straight line reaches from that side.

![Under sail](shape.png) ![Caught](shape-caught.png) ![The hold](shape-hold.png)

One body, three states, bow downward.

| | Letter | `shape.txt`, under sail, 58 by 145 | `-caught`, 54 by 145 | `-hold`, 52 by 145 | Role |
|---|---|---|---|---|---|
| hull | `#` | the rest, shields too | the rest | the rest | armor |
| left back | `g` | (11, 53, 23, 82), shut in | (0, 52, 19, 82), 18 by 30: left 100 % | | limb |
| left front | `g` | (12, 82, 23, 108), shut in | (0, 82, 19, 108), 18 by 26: left 100 % | | limb |
| hold | `r` | (22, 53, 30, 108), shut in | (18, 53, 26, 108), shut in | (7, 56, 33, 104), 26 by 47: sides 100 % | core |
| right back, right front | `g` | (30, 53, 41, 82), (30, 82, 41, 108) | (26, 52, 44, 82), (26, 82, 44, 108): right 100 % | | limb |
| oar | `b` | (37, 0, 58, 23), 21 by 22: behind and right 100 % | (33, 0, 54, 23) | (31, 0, 52, 23) | limb |

- **Same names, same order** in the three (hull, left back, left front, hold, right back, right front, oar); in `-hold` the planks are no more. Point, the middle of the ship: (26, 78), (22, 78), (20, 78).
- **To cut the planks**: left back (0, 0, 26, 82), left front (0, 82, 26, 145), right back (26, 0, 80, 82), right front, all; 22 in place of 26 for `-caught`.
- **Red glows between the planks from the start**: one sees what they hide. A plank gone, the hold can be hit through the gap: leave its strength whole until `-hold`, or let it count, as you like.
- **She sinks**: any state, drawn as a shadow.
