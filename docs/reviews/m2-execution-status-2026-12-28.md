# M2 execution status — 28 December 2026

**Milestone:** M2 — Dynamic weather and environmental systems  
**Status:** ACTIVE — integrated vertical slice passes exact-head CI; simulation acceptance work remains  
**Source branch:** `main`  
**Verified source commit:** `4ef747b79571070ddc13d10082e8440fda6d999a`

## Scope discipline

This work is simulation behaviour and its engineering verification. It does not include further island-image iteration, camera changes, terrain changes, shoreline redesign, or geometry changes. The fixed observer and accepted terrain/ocean construction remain untouched. Image capture and visual review are not deliverables or acceptance criteria for M2.

## Implemented vertical slice

- Deterministic tropical weather state and a 4×4 hydrology field in `vivarium-core`.
- Minute-based environment advancement coupled to authoritative world time, with solar phase evaluated per logical minute during catch-up.
- Spatially localised rainfall, infiltration, soil moisture, surface water, accumulated runoff and post-rain drying.
- Weather state coupled to the ocean and coastal-water shader through wind, cloud and rainfall channels.
- Cloud and rain response coupled to direct and ambient scene illumination.
- Core and application regression tests for deterministic histories, bounded state, local rainfall, persistent hydrological effects, regime transitions, uniform packing/clamping, lighting response, solar catch-up and long-uptime phase continuity.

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

The uniform-layout correction is therefore verified by the existing cross-platform and Linux runtime gates. This establishes a technically functioning integrated vertical slice; it does not yet establish the full environmental simulation acceptance criteria below.

## Remaining M2 engineering acceptance

1. Add causal transition tests for fair → unsettled → wet evolution, checking intermediate state and transition latency rather than assigning the expected regime directly.
2. Verify spatial transport: a moving shower must produce a measurable progression of rainfall and wetting across hydrology cells, not merely a global rain-rate change.
3. Verify the complete water balance over controlled intervals: rainfall partitioned into infiltration, surface storage and runoff, followed by evaporation/drainage and soil recovery. Identify any unaccounted loss explicitly.
4. Exercise long logical histories and catch-up batches for deterministic replay, bounded state and numerical stability.
5. Measure the cost of environment advancement independently of renderer cost. Report per-minute update cost and batched catch-up throughput separately from llvmpipe/GPU frame cost.
6. Keep the model deterministic and bounded. No physical fluid solver, unrelated dependencies, scene redesign or visual-iteration work is in scope.

## Disposition

**M2 remains ACTIVE.** The integrated weather/shader runtime defect is fixed and exact-head CI is green. The next work is model validation, causal and spatial hydrology tests, water accounting, and simulation-cost measurement. The camera, terrain, shoreline, ocean datum and geometry remain locked.
