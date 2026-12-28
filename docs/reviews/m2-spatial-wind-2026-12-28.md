# M2 implementation record — spatially sampled wind exposure

**Date:** 28 December 2026  
**Milestone:** M2 — Dynamic weather and environmental systems  
**Roadmap task:** Implement a shared, spatially sampleable wind signal with prevailing flow, local exposure and bounded gusts.  
**Final source commit:** [f37f773d7440cf445f7f435772b843cfecb66cbe](https://github.com/zharia/uews_simulation_vivarium/commit/f37f773d7440cf445f7f435772b843cfecb66cbe)

## Implementation

Added `TropicalEnvironment::wind_at(x, z)` to the engine-independent core. Coordinates are normalised to the island domain and clamped to [0,1]. The method returns the shared wind vector after applying:

- **Shelter:** reduced wind magnitude in the island interior, increasing smoothly towards the coast.
- **Directional exposure:** a bounded upwind/lee adjustment derived from the prevailing vector.
- **Local gust texture:** a smooth deterministic spatial modulation, bounded to ±4%, with a bounded logical-time phase.

The existing minute-level prevailing wind and seeded gust progression remain the authoritative weather evolution. The sampler introduces no random draw, renderer dependency, new resource, external service or third-party dependency. Its cost is constant-time arithmetic per sample.

## Regression coverage

Two tests were added:

1. Interior shelter produces lower local wind magnitude than a coastal sample under a controlled prevailing wind.
2. Repeated samples are identical; out-of-domain coordinates clamp to the boundary; outputs remain finite; local modulation does not exceed its declared bound; and the upwind edge is more exposed than the lee.

## Verification

Exact-head CI [52338402592](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52338402592) and CodeQL [52338402674](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52338402674) were queued for final source commit `f37f773`. Earlier runs targeted superseded source revisions. The task remains unverified pending these exact-head results. Formatting, compilation, Clippy, Linux and Windows tests, MSRV and dependency policy must pass before the roadmap task is marked complete. No verification pass is claimed in this record.

## Scope

No camera, terrain, shoreline, ocean geometry, cloud model, hydrology, weather presentation, dependencies or later-milestone systems were changed.
