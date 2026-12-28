# Weather visualisation architecture

**Status:** Implemented on `main`; exact-head build and runtime verification pending  
**Source head at implementation:** `1d79017e42ef505b8f2846a772eac546e8da47c1`  
**Engine:** Bevy 0.20.1

## Purpose

The weather model must alter the world itself. A weather value that exists only in a resource or changes a shader by a few percent is not a weather presentation. This module provides three observable responses driven by the authoritative `TropicalEnvironment`:

1. A moving tropical cloud bank whose coverage, opacity, scale and storm shading follow cloud cover and rainfall.
2. Wind-driven rainfall represented by one dynamic mesh containing 1,400 deterministic streak quads. Local particle density is sampled from `rainfall_at`, and each streak's trajectory is sheared by the current wind.
3. Spatially localised wet-ground darkening. The terrain shader receives the shower centre and normalised rain rate, then evaluates the same Gaussian footprint used by the core rainfall sampler.

The ocean shader now responds more strongly to wind and rainfall. Direct daylight and ambient fill are attenuated substantially under overcast and storm conditions.

## Runtime path

`TropicalEnvironment::advance_minute` remains authoritative. The Bevy application advances it once per completed logical world minute. `WeatherVisualsPlugin` reads that state; it does not own a second weather clock or random stream.

- Cloud positions drift continuously with the current wind vector.
- Cloud alpha and colour are derived from cloud cover and rain intensity.
- Rain particle positions are deterministic from their seeded static parameters and elapsed render time. No per-frame random-number generation is used.
- Each particle samples local rainfall at its normalised field coordinate. Particles outside the active shower footprint collapse to degenerate geometry; dry weather sets the rain material alpha to zero.
- The mesh's initial bounds include the maximum permitted wind shear. The animated vertices remain within that conservative AABB, avoiding per-frame bounds rebuilds.
- Terrain wetting is computed in the terrain fragment shader from the shower centre and the same spatial falloff as the core model.
- Cloud, rain, terrain and water presentation add no new crate dependencies and do not alter the fixed camera, RootCause terrain, coastline, ocean datum or shelf geometry.

## Visual response ranges

| Response | Fair / dry | Overcast / storm |
|---|---:|---:|
| Cloud-bank opacity | Driven by current cloud cover; initial state is faintly clouded | Up to 0.565 |
| Cloud-bank shade | Near 0.94 | Down to 0.46 |
| Rain streaks | Material alpha 0; no active particles | Up to 0.77 alpha, with local density up to the full 1,400-particle field |
| Direct daylight | 1.0 multiplier | Bounded to 0.08 minimum |
| Ambient fill | 1.0 multiplier | Bounded to 0.35 minimum |
| Local terrain darkening | No shower darkening | Up to 27%, strongest at the moving shower centre |
| Water response | Quiet broad wave field | Stronger wind/rain wave amplitude and up to 32% atmospheric dimming |

These are authored response limits, not claims of physically calibrated meteorology. The cloud and rain effects are illustrative, low-overhead approximations; there is no volumetric cloud solver or fluid solver.

## Simulation behaviour correction

The previous instability and rain thresholds could leave the default seeded world in weak cloud and drizzle indefinitely. The convection onset and cloud target were recalibrated so a natural, unforced history can develop a wet regime. The deterministic default-seed regression expects cloud cover to rise first and a wet regime to emerge within 2,400 logical minutes. A separate transport regression verifies that the rainfall maximum advects downwind with the shower centre.

## Verification

Source-level tests now cover:

- Distinct fair, overcast and storm cloud response.
- Zero rain opacity in dry conditions and increasing opacity with precipitation.
- Local rainfall activation thresholds and particle-density scaling.
- Deterministic rain-field parameters.
- Natural cloud development followed by a wet regime without forcing weather fields.
- Downwind movement of the shower centre and rainfall maximum.

**Not yet verified:** compilation, Clippy, shader/pipeline creation, Linux runtime smoke, and cross-platform CI for this source head. The last green CI run was for commit `4ef747b79571070ddc13d10082e8440fda6d999a`, before the visible-weather implementation; it must not be treated as verification of this implementation.

## Performance intent

The renderer updates one 1,400-quad mesh and 16 cloud transforms. The rainfall sampler performs one bounded scalar sample per particle per frame. This is intentionally simple and avoids thousands of independent ECS entities, per-particle materials, a fluid solver, or a GPU simulation dependency. Runtime cost still needs measurement on the target GPU; the existing CI llvmpipe result is not a target-hardware benchmark.

## Known limitations and next gates

- The 4×4 hydrology field remains coarse. Terrain wetting follows the moving rain footprint, not a high-resolution soil-moisture texture.
- Water accounting and soil-moisture units still need a separate audit.
- The natural weather cycle is deterministic for a seed, but its climatology is not yet calibrated against an external meteorological dataset.
- Run exact-head formatting, compilation, Clippy, tests, shader validation and runtime smoke. Fix any integration failures before claiming this milestone is verified.
- Measure the weather update cost independently of render-frame cost.
