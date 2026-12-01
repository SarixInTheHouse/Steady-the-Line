---
status: proposed
superseded-by:
date: 2026-12-01
---
# ADR-0002 Prototype sim/app split

## Context
The first prototype simulates a fixed set of soldiers (position, facing) and renders them.
The vision requires sim and rendering to be separate (§3.1) and determinism (§4), and ADR-0001 limits modules to public interfaces.
The sim runs at a fixed tick rate while the app renders at a variable frame rate, so rendering must interpolate between ticks.
Both run on one thread for now, but moving to threads later must not need a rewrite.

## Decision
- `sim` (library) keeps its working state private, as a struct of arrays.
- After each tick, `sim` copies what the app needs (tick number, positions, facings) into one read-only **published tick**.
- Ticks are identified by tick number. Real time lives only in `app`.
- `app` keeps old/new buffers. When the published tick is newer, it shifts new → old, copies the published tick in, and interpolates between the two (clamped when a tick is late).

## Alternatives considered
+ `app` borrows working state directly: no copies, but couples rendering to the sim's layout and breaks with threads.
+ Public struct-of-arrays fields: anyone could break the equal-length / same-index invariant.

## Consequences
- Two cheap copies per tick. Revisit when scaling.
- What's displayed is about one tick behind the sim.
- Assumes stable indices; removing soldiers later needs stable IDs.
- Threading still needs a lock or buffer swap at the published tick.