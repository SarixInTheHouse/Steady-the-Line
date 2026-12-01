---
status: proposed
superseded-by:
date: 2026-12-01
---
# ADR-0003 Prefer established libraries

## Context
Writing our own `Vec2` raised the question of building things ourselves vs. using existing crates.
Most sub-problems (math, windowing, rendering) are already solved well by others.
But dependencies can leak into module interfaces (ADR-0001), take over the architecture, or bring in nondeterminism (vision §4).

## Decision
Prefer established crates for solved problems, if they:
1. are widely used and maintained, with a compatible license,
2. are libraries we call, not frameworks that own the main loop or data layout,
3. don't introduce nondeterministic decisions into `sim`.

A crate's types appearing in a module's public interface is a deliberate, recorded decision.

## Alternatives considered
+ Write everything ourselves: full control, but slow and distracts from the actual goal.
+ A full engine (e.g. Bevy): would dictate the sim/app split and update loop, conflicts with ADR-0002.

## Consequences
- The hand-written `Vec2` gets replaced (likely `glam`). Whether its type may appear in `sim`'s interface is still open.
- Each new dependency needs a quick check against the criteria.
- Writing something ourselves to learn stays allowed, as a deliberate exception.
- Longer compile times and upgrades to keep up with.