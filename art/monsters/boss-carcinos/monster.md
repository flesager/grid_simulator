# Carcinos, the crab of Lerna

![Carcinos, the crab of Lerna](concept.png)

## Idea

A giant crab that hides behind its two blue claws. Without them, its shell opens and shows its green back.

## Inspiration

Greek myth: while Heracles fights the Hydra of Lerna, a huge crab comes out of the marsh and bites his foot; Heracles kills it (Apollodorus, *Library*, 2.5.2). Another tradition adds that Hera places it in the sky: it is the constellation Cancer, whose stars are drawn on its back.

Mine: the claws as a shield, the shell that opens, the colors. The giant crab is a very common motif in games; this one starts from a real crab seen from above and from the myth, not from an existing character.

## Fight

- **Movement**: like a crab, sideways only, always facing the player. Slow, with short bursts of speed.
- **Attack**: it snaps straight ahead when the player is too close; the claws open one second before.
- **Weak points**: the two claws, **blue**; then the back, **green**. The rest is armor that reflects.
- **Stages**:
  1. Two claws: the back is closed in by the armor, nothing reaches it.
  2. One claw less: it guards only the other side, and moves faster.
  3. No claws left: the front edge of the shell falls and the green back is in the open.
- **What the player must understand**: one part, one color; what is closed in by armor is safe until the armor falls.

## Level

Levels 1 and 2. Two colors, a single idea, large targets. It is the lesson all the other bosses build on. At level 2: it snaps faster, or the claws close between two attacks.

## To integrate it

- **Already there**: shapes of any kind, colors, armor (scenery), back-and-forth movement (`patrolling`).
- **Missing**: a monster made of several structures that move together; armor that goes away when other parts are broken; an attack when a part touches the ship.
- **To be cut up**: in `shape.txt`, `#` is a single block. The front edge of the shell (between the two arms), which must fall, has to be separated.
- Shape: 126 by 95 cells, symmetrical.
