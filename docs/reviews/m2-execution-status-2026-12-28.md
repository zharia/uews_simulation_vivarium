# M2 execution status — 28 December 2026

**Milestone:** M2 — Dynamic weather and environmental systems  
**Status:** ACTIVE — implementation in progress; exact-head runtime verification pending  
**Source branch:** `main`  
**Current source commit:** `4ef747b79571070ddc13d10082e8440fda6d999a`

## Scope discipline

This work is simulation behaviour and its engineering verification. It does not include further island-image iteration, camera changes, terrain changes, shoreline redesign, or geometry changes. The fixed observer and accepted terrain/ocean construction remain untouched. No image capture or visual-review request is part of this M2 checkpoint.

## Implemented vertical slice

- Deterministic tropical weather state and a 4×4 hydrology field in `vivarium-core`.
- Minute-based environment advancement coupled to authoritative world time, with solar phase evaluated per logical minute during catch-up.
- Spatially localised rainfall, infiltration, soil moisture, surface water, accumulated runoff and post-rain drying.
- Weather state coupled to the ocean and coastal-water shader through wind, cloud and rainfall channels.
- Cloud and rain response coupled to direct and ambient scene illumination.
- Core and application regression tests for deterministic histories, bounded state, local rainfall, persistent hydrological effects, regime transitions, uniform packing/clamping, lighting response, solar catch-up and long-uptime phase continuity.

## Exact-head CI findings and correction

The exact-head CI run [52214431402](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52214431402) completed with:

- Windows quality: PASS.
- Rust 1.97.1 MSRV: PASS.
- Dependency policy: PASS.
- Linux quality: FAIL during the runtime render smoke.
- CodeQL [52214431355](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52214431355): Rust and GitHub Actions analyses both PASS.

The Linux runtime log identified a material-layout mismatch, not a terrain or scene issue. The WGSL shader declared a 32-byte uniform structure containing `wave_phases: vec2<f32>` and `wind_weather: vec4<f32>`, while the Rust `AsBindGroup` declaration annotated only `wave_phases` with binding 100. Consequently the pipeline exposed an 8-byte binding while the shader required the full 32-byte structure; WGPU rejected pipeline creation and Bevy terminated before a rendered frame was available.

Corrected directly on `main` in [4ef747b](https://github.com/zharia/uews_simulation_vivarium/commit/4ef747b79571070ddc13d10082e8440fda6d999a): `wind_weather` now carries the same `#[uniform(100)]` binding annotation as `wave_phases`, so both fields are represented in the material uniform binding expected by the shader. No shader values, wave behaviour, weather model, camera, terrain, water geometry or composition were changed.

## Verification still required

The correction is not yet accepted as verified. A fresh exact-head CI run must establish that:

1. Rust formatting, Linux/Windows compilation, Clippy, tests, MSRV and dependency-policy checks pass.
2. Bevy/WGPU accepts the complete material uniform layout at runtime.
3. The application completes the existing unattended runtime observation and clean-shutdown checks.
4. CodeQL passes for the corrected source head.

The preceding CodeQL success applies to the prior source head; it is not represented as exact-head evidence for `4ef747b`.

## Next M2 engineering work

After the exact-head gate passes, continue with the substantive simulation acceptance work already identified in the implementation roadmap:

- Add explicit causal transition tests for fair → unsettled → wet evolution.
- Verify that a moving shower wets successive hydrology cells rather than merely toggling a global rain value.
- Verify post-shower recovery and soil-moisture/runoff persistence over a longer logical interval.
- Measure the cost of environment advancement under catch-up and sustained unattended operation; report simulation cost separately from llvmpipe rendering cost.
- Keep the environmental model deterministic and bounded; do not introduce a physical fluid solver or unrelated dependencies.

**Disposition:** M2 remains ACTIVE. The model and application integration are implemented, but the shader/material runtime contract has just been corrected and must pass exact-head CI before the vertical slice is considered technically verified.
