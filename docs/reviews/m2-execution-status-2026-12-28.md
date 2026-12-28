# M2 execution status — 28 December 2026

**Milestone:** M2 — Dynamic weather and environmental systems  
**Status:** ACTIVE — visible weather implementation added; exact-head build/runtime verification pending  
**Source branch:** `main`  
**Last previously CI-verified source commit:** `4ef747b79571070ddc13d10082e8440fda6d999a`  
**Visible-weather implementation source head:** `f0ef37f62bae97f9e4783c3ddb48c7ea8e44fa9a`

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


## 3-D warm-cloud dynamics prototype — 28 December 2026

Added `vivarium_core::cloud::CloudDomain`, a bounded 3-D warm-cloud dynamics prototype, and connected it to Bevy's fixed simulation schedule.

- Domain resolution: 24 × 12 × 24 cells at 80 m × 100 m × 80 m spacing.
- State: air temperature, water-vapour mixing ratio, liquid-water mixing ratio, velocity and accumulated precipitation.
- Processes: semi-Lagrangian advection, saturation adjustment, latent heating, bulk warm-rain autoconversion and buoyancy response.
- Scheduling: six bounded ten-second solver steps per completed logical weather minute; environmental wind is imposed as the horizontal flow.
- Regression tests: saturation ordering, condensation and latent heating, evaporation, precipitation conversion, buoyancy/wind response and bounded finite state over an extended run.

This is a **reduced warm-cloud prototype**, not a complete atmospheric model. It omits ice-phase processes, pressure projection, resolved turbulence, drop-size distributions, precipitation fallout and cloud-radiation feedback. Its precipitation accumulator now converts each layer's autoconverted condensate using moist-air density and layer thickness to produce a dimensionally consistent layer-generated column-equivalent amount. It still has no precipitation fallout/transport to the surface and is not a surface-rainfall budget. The Bevy presentation now packs `liquid_g_kg` into a 3-D R8 texture and raymarches that field through a bounded atmospheric volume using front-to-back Beer-Lambert integration. The 16-puff placeholder has been removed. Exact-head shader/pipeline compilation and runtime visual acceptance are still pending.

Source integration commits: [3574b3d](https://github.com/zharia/uews_simulation_vivarium/commit/3574b3df1a7b3ab635a3eaa93c3cf8c8c0916b82), [3807753](https://github.com/zharia/uews_simulation_vivarium/commit/380775325df82c2de86fa8396e2556b489a3260d), [e2f7d84](https://github.com/zharia/uews_simulation_vivarium/commit/e2f7d84710966611ea0a27a848fcf6b4cc6f1d99), and [1fec94d](https://github.com/zharia/uews_simulation_vivarium/commit/1fec94d1f4981ea9d802bccbdb43436b62226392).

The first exact-head run exposed a formatting failure in the new Bevy integration. The import ordering and line wrapping were corrected in `1fec94d`. Exact-head CI and CodeQL are running; no passing result is claimed until they complete.

### Remaining cloud-specific work

1. Run exact-head compilation, shader/pipeline validation and Linux runtime smoke for the new 3-D texture and raymarch material. Inspect the actual Bevy output before accepting the volume renderer.
2. The cloud-to-surface water budget now has an end-to-end regression: generated condensate is tracked through airborne fallout, surface-column accumulation, 4×4 area averaging and receiving hydrology storage/runoff. The bounded terminal-velocity model remains a first-order warm-rain approximation.
3. Extend tests for grid transport, vertical boundary behaviour and mass/energy accounting; deterministic replay, periodic horizontal-boundary and Eulerian precipitation-location regressions are now present. Accumulated precipitation is retained at its grid location rather than advected with the air field.
4. Measure solver cost independently of rendering and verify representative fair, overcast, rain and storm captures.

M2 remains ACTIVE.

## Hydrology accounting correction — 28 December 2026

The 4×4 surface hydrology now uses one consistent unit system:

- Soil moisture is a fraction of a documented 150 mm reference storage depth.
- Rainfall, infiltration, surface storage, runoff and evaporation are all represented in millimetres.
- Infiltration is limited by remaining soil storage and a bounded 0.20 mm/min reference rate.
- Soil evaporation is removed from soil-water storage before converting the remaining depth back to a moisture fraction.
- Surface evaporation is removed from surface storage before runoff is calculated.
- Each cell records cumulative rainfall input and cumulative evaporation, allowing its water budget to be audited.

Added `hydrology_water_budget_closes_for_each_cell`, which checks the per-cell balance:

`rainfall input = change in soil storage + surface storage + runoff + evaporation`

The test runs a sustained local shower and checks the residual for every cell. The earlier implementation mixed millimetres of infiltration with a dimensionless soil-moisture fraction; that inconsistency is corrected.

The warm-cloud long-run regression was also corrected: it now tests finite, bounded state rather than requiring condensate to persist after a long unforced run. A stable dry state is a valid outcome for that initial condition and should not be treated as a solver failure.

## Render-capture calibration — 28 December 2026

The latest Linux run successfully built the application, passed shader/runtime smoke capture for the M1 scene, and produced a 1280×720 Bevy screenshot plus a 60-second software-rendering observation. The four-state capture then exposed a false-negative in the overcast scene acceptance: the validator treated a neutral clouded sky as missing blue sky and its bright-material thresholds rejected the dimmer beach/vegetation pixels.

The follow-up change calibrates overcast/storm direct and ambient light floors, uses a neutral upper-sky test for clouded regimes, applies regime-aware material thresholds, passes the preset identity into the capture validator, and uploads partial weather evidence even when a later preset fails. The revised exact-head run is [52336324661](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52336324661), with CodeQL [52336324675](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52336324675). The M1 render and runtime artifact from the preceding source head is [vivarium-m1-render](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52330871133).

## Current exact-head verification

- Hydrology and cloud regression corrections are committed on `main`.
- The solar day/night cycle and end-to-end cloud-to-hydrology regression have since been added on `main`. Exact-head CI [52330871133](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52330871133) and CodeQL [52330871316](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52330871316) are validating the solar-cycle and end-to-end water-budget additions; no pass is claimed until the complete render, four-state, tests and benchmark jobs finish. The preceding source head passed Windows quality, MSRV, dependency policy, Linux compilation and Clippy, but its render capture did not complete before newer commits cancelled it.
- The weather capture workflow already requests fair, overcast, rain and storm screenshots and uploads them as `vivarium-weather-validation`; those images remain required evidence, not presumed results.

## M2 exit criteria still not satisfied

M2 is **not complete**. The remaining blockers are concrete:

1. The 3-D solver-to-texture-to-raymarch path and solar-responsive cloud lighting are implemented in source; exact-head shader/pipeline compilation and visual inspection remain outstanding.
2. The cloud model transports autoconverted condensate downward and couples surface-column increments into the 4×4 hydrology cells and local rain sampling. An end-to-end area-weighted cloud-to-hydrology conservation regression is now present; exact-head execution remains pending. The reduced terminal-velocity approximation is first-order.
3. Four-state screenshots must be produced by the Bevy application, inspected, and retained as CI artifacts; the existence of a capture script is not evidence that the captures pass visual acceptance.
4. The hydrology model now has per-cell water-budget closure, saturation-dependent deep drainage and a spatial wetting regression. An end-to-end cloud-to-hydrology test also verifies area-weighted rainfall transfer and receiving-cell water-budget closure. The reference drainage coefficient still needs calibration against representative soil classes.
5. A reproducible cloud-solver/hydrology benchmark has been added to CI; its exact-head performance artifact is still pending. Renderer frame cost must also be measured independently.
6. Weather-transition acceptance must demonstrate that preset and naturally evolving fair, overcast, rain and storm states produce distinct, causal visual changes without altering the locked camera, terrain or shoreline.

Until these criteria pass, M2 remains ACTIVE.


## Superseding progress checkpoint — spatial wind exposure — 28 December 2026

The first unchecked M2 task has received a focused implementation on `main`:

- Source: [`3eef0c4e851aa7814b3c791d62605d00e19f57c7`](https://github.com/zharia/uews_simulation_vivarium/commit/3eef0c4e851aa7814b3c791d62605d00e19f57c7).
- Added deterministic `TropicalEnvironment::wind_at(x, z)` sampling with sheltered interior flow, stronger coastal exposure, upwind/lee variation and a smooth local gust term bounded to ±4%.
- Added tests for spatial exposure, deterministic repeat sampling, coordinate clamping, finite output and the local gust bound.
- Exact-head CI [52338240812](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52338240812) is in progress. No pass is claimed yet; the roadmap task remains unchecked pending exact-head results.
- No renderer, camera, terrain, shoreline, cloud solver, hydrology or dependency changes were made.

The next step is to resolve any exact-head CI failures, then close this task with verified evidence before moving to the next unchecked M2 task.


## Superseding source refinement — spatial wind phase continuity — 28 December 2026

The wind sampler's local gust modulation now uses an exact 256-minute periodic phase, avoiding a discontinuity at an arbitrary modulo boundary. The regression coverage also explicitly verifies that the upwind edge receives greater exposure than the sheltered lee under a controlled prevailing vector. The test avoids duplicate wind sampling.

Final source commit: [`f37f773d7440cf445f7f435772b843cfecb66cbe`](https://github.com/zharia/uews_simulation_vivarium/commit/f37f773d7440cf445f7f435772b843cfecb66cbe). Exact-head CI [52338402592](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52338402592) and CodeQL [52338402674](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52338402674) were queued at this checkpoint. Earlier run 52338240812 targets a superseded source commit and is not the acceptance run. The roadmap task remains unchecked until final-head CI passes.
