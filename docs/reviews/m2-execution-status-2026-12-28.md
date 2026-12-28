# M2 execution status — 28 December 2026

**Milestone:** M2 — Dynamic weather and environmental systems  
**Status:** ACTIVE — visible weather implementation added; exact-head build/runtime verification pending  
**Source branch:** `main`  
**Last previously CI-verified source commit:** `4ef747b79571070ddc13d10082e8440fda6d999a`  
**Visible-weather implementation source head:** `9ef55bbd0200500d7c96c655d6532d6e89f75908`

## Scope discipline

This work is simulation behaviour and its engineering verification. It does not include further island-image iteration, camera changes, terrain changes, shoreline redesign, or geometry changes. The fixed observer and accepted terrain/ocean construction remain untouched. Image capture and visual review are not deliverables or acceptance criteria for M2.

## Implemented vertical slice

- Deterministic tropical weather state and a 4×4 hydrology field in `vivarium-core`.
- Minute-based environment advancement coupled to authoritative world time, with solar phase evaluated per logical minute during catch-up.
- Spatially localised rainfall, infiltration, soil moisture, surface water, accumulated runoff and post-rain drying.
- Weather state coupled to the ocean and coastal-water shader through wind, cloud and rainfall channels.
- Cloud and rain response coupled to direct and ambient scene illumination.
- Core and application regression tests for deterministic histories, bounded state, local rainfall, persistent hydrological effects, regime transitions, uniform packing/clamping, lighting response, solar catch-up and long-uptime phase continuity.

## Visible weather implementation

The earlier implementation did not make weather perceptible. It changed a few shader and lighting values, but rendered no clouds or rainfall. That was not an acceptable weather experience. The following work addresses that defect directly.

- Added `apps/vivarium/src/weather_visuals.rs` and registered `WeatherVisualsPlugin`.
- Added a moving bank of 16 overlapping cloud puffs. Cloud cover controls opacity and scale; combined cloud/rain intensity darkens the cloud mass; wind advects it through the fixed observer's atmospheric plane.
- Added one dynamic mesh containing 1,400 deterministic rain streaks. Local particle activation samples the core model's `rainfall_at` field. Streak density follows local rain intensity and their trajectories are sheared by wind. Dry conditions set material alpha to zero.
- Kept the rain mesh as one asset rather than spawning thousands of ECS entities. Its initial bounds include maximum wind displacement; animated vertices remain within that conservative bound.
- Extended the terrain material uniform with the moving shower centre and rain intensity. The terrain shader applies spatially localised darkening beneath the shower.
- Strengthened water response to wind/rain and made direct-sun and ambient-light attenuation materially stronger under storm conditions.
- Recalibrated convection onset so the default seeded world can develop cloud and wet weather without forcing weather fields at startup.
- Added tests for cloud/storm contrast, rain activation and opacity, deterministic particle parameters, natural cloud-to-wet evolution, and downwind movement of the rainfall maximum.
- Added the implementation design record at [weather-visuals.md](../architecture/weather-visuals.md).

The implementation does not change the observer, island geometry, RootCause asset, shoreline, ocean datum or shelf geometry. It adds no crate dependencies and uses no volumetric cloud or fluid solver.

**Verification boundary:** this work has been committed to `main`, but the exact-head CI workflow has not returned a run for the new source. The previously green run at `4ef747b` predates these changes and is not evidence that the new Rust module or shader bindings compile. No success claim is made until exact-head checks pass.

## Runtime integration defect and correction

The preceding exact-head run [52214431402](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52214431402) exposed a material-layout mismatch during Linux runtime smoke. WGSL declared a 32-byte uniform structure containing `wave_phases: vec2<f32>` and `wind_weather: vec4<f32>`, while the Rust `AsBindGroup` declaration annotated only `wave_phases` with binding 100. WGPU therefore rejected the pipeline because the exposed binding did not match the shader's expected layout.

Corrected directly on `main` in [4ef747b](https://github.com/zharia/uews_simulation_vivarium/commit/4ef747b79571070ddc13d10082e8440fda6d999a): `wind_weather` now carries the same `#[uniform(100)]` binding annotation as `wave_phases`.

## Exact-head verification — PASS

Replacement CI [52217760252](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52217760252) completed successfully for the corrected source head:

- Linux quality, including compilation, Clippy, tests and runtime smoke: PASS.
- Windows 2025 quality: PASS.
- Rust 1.97.1 minimum supported version: PASS.
- Dependency policy: PASS.

CodeQL [52217759860](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52217759860) completed successfully:

- Rust analysis: PASS.
- GitHub Actions analysis: PASS.

The uniform-layout correction was verified by the cross-platform and Linux runtime gates at commit `4ef747b`. Those results predate the visible-weather implementation described above and do not verify the current source head.

## Remaining M2 engineering acceptance

1. Run exact-head formatting, compilation, Clippy, all-target tests, shader/pipeline validation and Linux runtime smoke for the visible-weather source. The previous green CI applies only to `4ef747b`.
2. Verify the weather presentation in the running application: cloud bank changes across fair/overcast/storm states; rain streaks appear only under local precipitation; density and slant follow shower intensity and wind; terrain wetting follows the shower centre. No new island-image iteration is part of this work.
3. Complete the hydrology spatial-transport audit: the shower centre and sampled rainfall peak now have a downwind regression, but progression of wetting across the 4×4 cells still needs a dedicated test.
4. Verify the complete water balance over controlled intervals: rainfall partitioned into infiltration, surface storage and runoff, followed by evaporation/drainage and soil recovery. Correct the soil-moisture/mm unit inconsistency and identify any unaccounted loss explicitly.
5. Exercise long logical histories and catch-up batches for deterministic replay, bounded state and numerical stability.
6. Measure environment advancement independently of renderer cost, then measure the visual-weather update separately. Report per-minute update cost, batched catch-up throughput and per-frame visual update cost; do not conflate these with llvmpipe/GPU frame cost.
7. Keep the model deterministic and bounded. No physical fluid solver, unrelated dependencies, scene redesign or repeated image iteration is in scope.

## Disposition

**M2 remains ACTIVE.** Actual cloud, rain, wet-ground, water and lighting responses are now implemented in source. Exact-head build/runtime verification remains outstanding; the earlier green CI is not carried forward. Hydrology accounting and performance acceptance also remain open. The camera, terrain, shoreline, ocean datum and geometry remain locked.
