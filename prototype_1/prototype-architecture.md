# Prototype Architecture (Draft)

> Status: draft. Covers the first prototype only: a fixed set of soldiers simulated in `sim` and rendered by `app`. Most of this is expected to be thrown away; the **sim/app boundary** is the part meant to survive.

## 1. Scope

- A fixed number of soldiers, created at startup. No spawning or removal.
- Each soldier has a **position** and a **facing**. There's no movement yet, so there's no velocity or heading.
- Sim and app run on **one thread**. The design must not block a later move to separate threads (see §6).

## 2. Crates

| Crate | Kind | Responsibility |
|-------|------|----------------|
| `sim` | library | Owns and advances the simulation state. Publishes finished ticks. Knows nothing about rendering or real time. |
| `app` | binary | Owns the window, the real-time clock and the main loop. Drives `sim`, reads published ticks, and interpolates and renders them. |

`app` depends on `sim` (path dependency). `sim` never depends on `app`. Per ADR-0001, `app` uses only `sim`'s public interface.

## 3. Data in `sim`

`sim` holds two separate kinds of data:

1. **Working state.** Everything the simulation needs to compute the next tick, stored as a struct of arrays (index *i* = soldier *i* in every array). It is private to `sim`, and its layout (including a later hot/cold split) is an internal performance concern.
2. **Published tick.** A single buffer holding the last *finished* tick, containing only what an observer (the app) needs:
   - tick number
   - position per soldier
   - facing per soldier

The published tick is defined by **what the app needs**, not by the sim's hot/cold split. The two happen to contain the same fields today, and they are expected to drift apart.

At the end of each tick, `sim` copies the relevant parts of its working state into the published tick. The app never sees working state, and never sees a half-finished tick.

`app` gets read-only access to the published tick, through slices or similar views. No public fields: this keeps the struct-of-arrays invariant (equal lengths, same index = same soldier) enforced inside `sim`.

## 4. Time

- `sim` advances in **fixed ticks** and identifies them by a **tick number**. No wall-clock time enters `sim` state.
- `app` owns real time. It decides when to step `sim` (accumulator loop) and records, for its own use, when it received each tick.

## 5. Rendering and interpolation

`app` keeps two buffers of its own: **old** and **new**.

Each frame:

1. Step `sim` zero or more times, depending on elapsed real time.
2. Compare the published tick number with the tick number in **new**.
   - **Newer:** move **new** → **old**, then copy the published tick into **new**. Reuse the buffers' memory rather than allocating each time.
   - **Not newer:** do nothing.
3. Compute an interpolation fraction from the app's real-time records and the fixed tick length.
4. Render every soldier interpolated between **old** and **new**.

Consequences:

- **Skipped ticks** (the app was slow and the sim advanced several ticks between frames) are harmless: the app just interpolates between the two ticks it has.
- **Late ticks:** if no new tick arrives in time, the fraction exceeds 1. Default behavior: **clamp**, i.e. hold at **new**. No extrapolation.
- **Display latency:** what you see is between the last two ticks, so about one tick behind the sim. This is accepted.

## 6. Threading (deferred)

Single-threaded for now. The rule that keeps the upgrade cheap is that **`app` only ever reads the published tick, never working state**. With threads, the only part that changes is how the published tick is handed over (a short lock, or swapping buffers). The app's code for reading ticks stays the same. To be decided when it's needed.

## 7. Determinism

Decisions are deterministic: a soldier in the same state with the same inputs makes the same choice (for example, always paths the same way). Bit-exact floating-point results across machines are **not** a goal.

- No randomized iteration order in decision logic (no default-hashed `HashMap` iteration).
- Near-ties need explicit tie-breaking rules (e.g. lowest soldier index wins), because tiny float differences can otherwise flip a comparison.

*The vision document's determinism section needs amending to match this.*

## 8. Assumptions

- **Stable indices:** index *i* refers to the same soldier in every tick, published or not. Interpolation depends on this. It holds because the set of soldiers is fixed. Any future removal or reordering (e.g. `swap_remove`) breaks it, and then needs stable IDs or a no-reorder guarantee.
- The soldier count is small (dozens to ~100), so per-tick copies are negligible.

## 9. Open questions

- **Facing representation:** unit vector or angle? A vector suits neighbor math. An angle can't become non-unit, and interpolates correctly through large turns (about-face). Linear interpolation of vectors produces non-unit vectors and takes a poor path near 180°.
- **Math types:** own `Vec2` or a crate such as `glam`? An external crate's types become part of `sim`'s public interface.
- **Ownership of the published buffer** once threads exist: owned by sim and borrowed by app, written into an app-owned buffer, or owned buffers swapped back and forth.
- **Cross-crate inlining:** small accessors in `sim` may need `#[inline]` or LTO (see ADR-0001, Consequences).
