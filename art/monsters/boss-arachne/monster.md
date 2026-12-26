# Arachne

![Arachne](concept.png)

## Idea

She only walks on her threads. Cut the one she is on, and she falls on her back.

## Inspiration

Greek myth, in Ovid, *Metamorphoses*, book 6: the best of weavers, changed by Athena: her hair falls, her head grows very small, her fingers become legs, the rest is belly, and she goes on weaving. This religion is no longer practiced in that form. Ours: the threads are fishing nets, with their floats; she holds a netting needle; her back is woven too. Modern games often give her a woman's body on a spider's: Ovid does not, and neither do we.

## Fight

- **Movement**: from knot to knot, on the ropes only.
- **Attack**: she lands on the player from the next rope; she throws nets, that slow down; she lays a new rope across their way.
- **Weak points**: the knots under her legs, **blue**; her belly, **red**.
- **Stages**: 1, two knots under her broken, she falls on her back for 3 s, belly bare. 2, under half, she mends her knots as fast as one breaks them: choose those she stands on. 3, no more net: she walks on the ground, slowly.
- **What the player must understand**: cut the thread under her.

## To integrate it

- **Knots** are bodies of the room, linked by ropes that are drawn only.
- Eight legs, four a side, two joints each. Three white bands cover the red of her back: they are what falls away when she is on her back.

## Shape

Rectangles are (left, top, right, bottom) in cells, right and bottom exclusive, as `Piece::new` takes them.

![On her net](shape.png) ![On her back](shape-back.png) ![A knot](shape-knot.png)

- `shape.txt`: **106 by 106** cells: standing, front downward.
- `shape-back.txt`: **66 by 88**: fallen on her back, legs folded, belly bare.
- `shape-knot.txt`: **20 by 20**: a knot of the net, all **blue**, a body of the room.

The first two cut by the game's own `drawing.rs`, in a private copy: they load, facing the four ways and turned.

| Piece | Letter | Within | Role |
|---|---|---|---|
| belly | `r` | all | core |
| body: legs, bands, head, needle | `#` | all | armor |

- **Belly**: 40 by 46 standing, under three white bands and never open; 44 by 44 on her back, open from behind (77 %) and from both sides (93 %).
- **From one shape to the other**: put the middle of her body, (53, 61) in the first, on (33, 60) in the second. The belly is the same part: keep what it has lost. Both files give body then belly, in that order.
- **Knots**: 20 across, open from everywhere. She stands on four at a time, their middles at (-36, +32), (+36, +32), (-45, -35), (+45, -35) from the middle of her body, front downward: her feet touch them and do not cover them. The net can be laid on a grid of 88 by 67, knots 44 on each side: no leg lies on any, and the front feet are 8 cells short, on the rope.
- **What comes off**: nothing of her. Two knots under her broken, she falls.

**What moves.** From one stand to the next, one knot over: no need to move her legs, a hop of one mesh, 88 or 67 cells, does.

**What is missing in the kit**

- **Bodies of the room that break and come back**: the knots, twelve or so, outside the box of the boss: `Cut::beside` is for what stands apart.
- **Two shapes for one boss**: the same need as the Kelpie, plus parts of another size.
- **The ropes**: lines from knot to knot, drawn by the code, cut when a knot is gone; the mesh behind them, very faint, as decor.
- Nets thrown: a slow shot, white or blue, that slows down who it touches.

**Changed from the concept**: 6 % smaller; plainer bands; the thread from her needle is left out.
