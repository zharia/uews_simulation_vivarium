# M2 implementation record — logical world clock and seeded progression

**Date:** 2026-12-28  
**Milestone:** M2 — Dynamic weather and environmental systems  
**Roadmap task:** Add a world clock with logical time separated from render frame time, plus explicit seeded deterministic progression.

## Delivered

The authoritative time foundation is implemented in two layers:

- `crates/vivarium-core/src/lib.rs` defines an engine-independent `WorldClock`. It owns a saturating simulation tick, elapsed logical nanoseconds, a day fraction, an explicit world seed and a deterministic SplitMix64 stream.
- `apps/vivarium/src/main.rs` installs the clock as a Bevy resource and advances it only from `FixedUpdate`, using the fixed schedule's `Time<Fixed>::delta()`. The render `Update` schedule and frame delta do not advance world time.
- The initial seed is explicit and stable (`0x564956415249554D`). The current time scale is 60 logical seconds per fixed runtime second; at Bevy's default 64 Hz fixed cadence this is approximately one logical day per 22.5 minutes.
- The app now depends on the existing `vivarium-core` workspace crate. No third-party dependency was added.

## Determinism and invariants

- Same seed + same fixed-step sequence => identical clock state and random stream.
- Different seeds => distinct initial random streams.
- Zero time scale pauses logical elapsed time while retaining fixed-step accounting.
- Tick and elapsed-time arithmetic saturate rather than wrap.
- Random float samples are in [0, 1).

Six unit tests cover these properties. The random generator is explicitly non-cryptographic and is intended only for reproducible environmental variation.

## Scope boundary

This increment establishes the authoritative clock and seeded input source. It does not yet implement day/night lighting, wind, atmospheric variables, weather regimes, clouds, precipitation or hydrology. Those remain separate ordered M2 tasks. Persistence of the world seed and clock state remains M6 work.

## Verification status

The code and tests are committed to `main`. Fresh CI is required for formatting, locked compilation, Clippy, tests, MSRV and application startup. No verification pass is claimed until those workflows complete on the exact current head. This hosted session cannot run the native desktop application locally.

## Change record

- `008ca6b` — engine-independent clock and deterministic random stream.
- `04e1263` — connect the desktop app to `vivarium-core`.
- `8791ac9` — fixed-schedule runtime integration.
- `c113c3c` — lockfile synchronisation.
- `f5303c6` — M1 closeout and M2 task-pointer update.
- `f883d17`, `de352bb` — simulation-method register update and numbering correction.

The roadmap now records M1 as the completed first rendered vertical slice. Native-display F11 and target-hardware idle/performance observations are deferred to M7 product hardening; they no longer prevent environmental simulation work.
