# Weather visualisation architecture

**Status:** Partial implementation on `main`; exact-head verification pending  
**Volumetric renderer source head:** `616dd7ccc3a2d41f0ddec91146bbf580e1e5ae4f`  
**Engine:** Bevy 0.20.1

## Purpose

The weather model must alter the world itself. A weather value that exists only in a resource or changes a shader by a few percent is not a weather presentation. This module provides three observable responses driven by the authoritative `TropicalEnvironment`:

1. A raymarched 3-D cloud volume whose density texture is populated from the evolving `CloudDomain` liquid-water field.
2. Wind-driven rainfall represented by one dynamic mesh containing 1,400 deterministic streak quads. Each streak samples the local rainfall field and the same x/z column in the 3-D cloud solver; its upper endpoint is the lowest condensate-bearing or active-fallout layer, not a screen-space or fixed world-space ceiling. Wind shears the fall trajectory.
3. Spatially localised wet-ground darkening. The terrain shader receives the shower centre and normalised rain rate, then evaluates the same Gaussian footprint used by the core rainfall sampler.

The ocean shader now responds more strongly to wind and rainfall. A logical solar cycle drives the sun's east-to-west arc, direct daylight and sky fill; the same solar phase modulates the raymarched cloud volume. Overcast and storm attenuation is layered on top of the solar response.

## Runtime path

`TropicalEnvironment::advance_minute` remains authoritative. The Bevy application advances it once per completed logical world minute. `WeatherVisualsPlugin` reads that state; it does not own a second weather clock or random stream.

- The 3-D density texture is rebuilt from the solver's liquid-water field when the cloud simulation or weather state changes. Cloud cover modulates optical density; wind and rainfall modify the volume's lighting response. Logical solar phase attenuates the volume at night and restores daytime silver/white lighting.
- Rain particle x/z positions and visual properties are deterministic from seeded parameters. Their vertical cycle is bounded by the local cloud base and the surface; columns without condensate or active fallout cannot emit visible rain.
- The cloud solver texture is refreshed at the fixed simulation cadence. Between those updates, the raymarch shader continuously advects and deforms its multi-scale billow detail using elapsed render time and the shared wind vector. This animation is presentation detail layered over, not a replacement for, the evolving solver density.
- Each particle samples local rainfall at its normalised field coordinate. Particles outside the active shower footprint collapse to degenerate geometry; dry weather sets the rain material alpha to zero.
- Automated capture presets are held stable for the entire screenshot and runtime-observation window. The world clock still advances, but the preset prevents the environment model from replacing the selected fair/overcast/rain/storm conditions during evidence collection.
- The mesh's initial bounds include the maximum permitted wind shear. The animated vertices remain within that conservative AABB, avoiding per-frame bounds rebuilds.
- Terrain wetting is computed in the terrain fragment shader from the shower centre and the same spatial falloff as the core model.
- Cloud, rain, terrain and water presentation add no new crate dependencies and do not alter the fixed camera, RootCause terrain, coastline, ocean datum or shelf geometry.

## Visual response ranges

| Response | Fair / dry | Overcast / storm |
|---|---:|---:|
| Volumetric optical density | Scaled down under fair conditions | Increases with cloud cover; rain darkens the volume |
| Volumetric cloud illumination | Silver/white sunlit tops with cool undersides | Darker, rain-cooled undersides; night palette follows the solar cycle |
| Rain streaks | Material alpha 0; no active particles | Up to 0.77 alpha, with local density up to the full 1,400-particle field |
| Weather attenuation of direct daylight | 1.0 multiplier | Bounded to 0.40 minimum before solar elevation is applied |
| Weather attenuation of ambient fill | 1.0 multiplier | Bounded to 0.60 minimum before solar elevation is applied |
| Local terrain darkening | No shower darkening | Up to 27%, strongest at the moving shower centre |
| Water response | Quiet broad wave field | Stronger wind/rain wave amplitude and up to 32% atmospheric dimming |

These are authored response limits, not claims of physically calibrated meteorology. The cloud renderer is genuinely volumetric and samples a reduced warm-cloud solver; it is not a complete atmospheric or general-purpose fluid model.

## Simulation behaviour correction

The previous instability and rain thresholds could leave the default seeded world in weak cloud and drizzle indefinitely. The convection onset and cloud target were recalibrated so a natural, unforced history can develop a wet regime. The deterministic default-seed regression expects cloud cover to rise first and a wet regime to emerge within 60 logical minutes. A separate transport regression verifies that the rainfall maximum advects downwind with the shower centre.

## Spatial wind field

The environment exposes a deterministic `wind_at(x,z)` sampler over normalised island coordinates. It combines seeded prevailing flow with coast/interior shelter, upwind/lee exposure and smooth bounded local gust modulation. The same field now drives:
- six-step spatial cloud advection in the warm-cloud domain;
- per-particle rain-streak shear and trajectory;
- the shallow-water shader's local coast/interior shelter, directional exposure and bounded gust response. The shader maps the island's world-space footprint to the same normalised domain and uses the same shelter, directional-exposure and gust coefficients.

Core tests cover coastal exposure, upwind/lee ordering, clamping, repeatability and bounded magnitude. Presentation tests cover local rain-streak exposure, ocean wind/weather uniforms and wrapped local-gust phase. Exact-head CI [52572253219](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52572253219) passed on source [3e72453](https://github.com/zharia/uews_simulation_vivarium/commit/3e72453ae582affe051809a563221cc300628235).

## Solar cycle

The logical day begins at local noon so the initial composition is naturally illuminated. A full 1,440-minute world day advances through dawn, daylight, dusk and night. Direct sun follows a bounded east-to-west arc; direct illuminance falls to zero at night while sky fill retains a low night floor. Weather attenuation multiplies, rather than replaces, solar illumination. Automated weather captures remain at the initial noon phase.

## Projected cloud shadows

The terrain receives a softened 2-D shadow field derived by vertically integrating the solver's 3-D liquid-condensate texture. The field is refreshed when the cloud simulation changes. The terrain shader displaces the sample along the current solar direction, attenuates it by cloud cover and daylight, and applies a restrained shadow strength so the island remains legible. The core application test checks that the field is non-empty, spatially localised and softly bounded; exact-head Linux shader/render capture and CI passed in [run 52572253219](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52572253219).

## Verification

Source-level tests now cover:

- Distinct fair, overcast and storm cloud response.
- Zero rain opacity in dry conditions and increasing opacity with precipitation.
- Local rainfall activation thresholds and particle-density scaling.
- Deterministic rain-field parameters.
- Natural cloud development followed by a wet regime without forcing weather fields.
- Downwind movement of the shower centre and rainfall maximum.

**Exact-head verification:** CI run [52327295306](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52327295306) has passed Linux compilation, Clippy, Windows quality/tests, MSRV and dependency policy. Linux Bevy runtime capture, four-state captures, Linux tests and performance measurement are still in progress. The render shader is only accepted after the Bevy runtime capture passes.

## Performance intent

The renderer updates one 1,400-quad rain mesh and one 24 × 12 × 24 R8 cloud-density texture. The volume shader performs 48 front-to-back samples per covered pixel; the rain sampler performs one bounded scalar sample per particle per frame. Runtime cost still needs measurement on the target GPU; the CI llvmpipe result is not a target-hardware benchmark.

The CPU solver/hydrology benchmark is reproducible with `bash scripts/benchmark-weather-systems.sh`. CI retains its JSON output as the `vivarium-weather-performance` artifact. This benchmark isolates cloud-solver and 4×4 hydrology cost; it does not substitute for target-GPU volume-renderer profiling.

## 3-D cloud volume integration

The engine-independent warm-cloud prototype in
`vivarium_core::cloud::CloudDomain` evolves temperature, vapour, liquid
condensate and velocity on a 24 × 12 × 24 grid. The Bevy fixed schedule advances
that solver in six ten-second steps per completed logical weather minute.

The former 16-sphere cloud bank has been replaced in source by a true 3-D
density texture and a raymarched volume material. The texture is packed from
`CloudCell::liquid_g_kg`, reordered to Bevy's x/y/z texture layout, and
refreshed when the cloud simulation resource changes. The fragment shader
intersects the atmospheric volume bounds and performs front-to-back
Beer-Lambert integration through the 3-D texture. The initial plume performs
saturation adjustment so the field contains condensate from startup.

This is now a genuine volumetric rendering path, but its exact-head shader
compilation and runtime appearance remain subject to CI and visual acceptance.
The model now transports autoconverted precipitation downward at a bounded terminal velocity. Surface increments are accumulated per x/z column, area-averaged into the 4×4 hydrology grid, and applied to soil storage, surface water and runoff. The same local fallout rate feeds rain-particle visibility and volume shading. This is a reduced warm-rain approximation, not a drop-size-resolved precipitation model.

## Hydrology unit correction

The surface model now treats soil moisture as a fraction of a 150 mm reference
storage depth. Rainfall, infiltration, surface storage, runoff and evaporation
are calculated in millimetres. Each hydrology cell records cumulative rainfall
and evaporation. The per-cell water-budget regression checks that rainfall
input equals soil-storage change plus surface storage, runoff and evaporation.
The infiltration cap is 0.20 mm/min; it is an explicit first-order reference
parameter, not a calibrated soil-specific hydraulic conductivity.

## Known limitations and next gates

- The 4×4 hydrology field remains coarse. Terrain wetting follows the moving rain footprint, not a high-resolution soil-moisture texture.
- Soil drainage/percolation and spatial soil wetting now have dedicated regression tests; the reference drainage coefficient still requires calibration against target soil classes.
- The natural weather cycle is deterministic for a seed, but its climatology is not yet calibrated against an external meteorological dataset.
- Validate the new 3-D volume shader/material on the supported render backends and inspect its actual Bevy output; source integration alone is not visual acceptance.
- The new fallout-to-hydrology path needs exact-head regression and runtime verification, including an end-to-end mass-balance audit across cloud columns and 4×4 surface tiles.
- Run exact-head formatting, compilation, Clippy, tests, shader validation, runtime smoke and four-state visual acceptance. Fix all integration failures before claiming M2 verified.
- Measure the cloud solver, surface hydrology and visual update costs independently of render-frame cost.


## Condensate-preserving volume erosion — 29 December 2026

The cloud rendering defect was traced to the fragment shader, not to a need for further arbitrary increases in the cloud solver's moisture field. `cloud_density_bytes` maps solver liquid water to a bounded texture value (`liquid / 4`), while the shader previously subtracted an absolute noise term with amplitude up to 0.21 from every sample. That absolute subtraction was independent of the underlying condensate: at weak bridge values it could exceed the entire physical density and cut a continuous solver field into disconnected rendered lobes.

Research cross-check: the shallow-cumulus literature describes discrete moist updrafts with sharp cloud boundaries and a cloudy core/periphery/skin mixing structure (Vilà-Guerau de Arellano et al., Cambridge, [Chapter 15](https://doi.org/10.1017/CBO9781316117422.017); [Distinct Mixing Regimes in Shallow Cumulus Clouds](https://doi.org/10.1029/2023GL105746)). Real-time volumetric approaches use multi-scale Perlin/Worley detail with density remapping/erosion rather than allowing detail to overwhelm the base density (SIGGRAPH 2017 [Nubis slides](https://www.advances.realtimerendering.com/s2017/Nubis%20-%20Authoring%20Realtime%20Volumetric%20Cloudscapes%20with%20the%20Decima%20Engine%20-%20Final.pdf), density model slide; [2022 real-time volumetric cloud paper](https://doi.org/10.17308/sait/1995-5499/2022/2/93-109)).

Correction [8547cc5](https://github.com/zharia/uews_simulation_vivarium/commit/8547cc5095b062120ad93b8d37c7e32f9eb8c192) scales the erosion amplitude by `raw_density`. This preserves the existing solver field and noise frequencies, but bounds erosion to a fraction of the condensate actually present. It addresses the failure mechanism directly instead of inflating cloud moisture or weakening morphology tests. Exact-head rendering, CI and fresh four-state image inspection are required before the visual gate is accepted.


## Emergent cloud initialisation and cloud-attached precipitation — 30 December 2026

The former initial condition explicitly authored three Gaussian cumulus columns, a central elevated turret, and connecting shoulders at fixed coordinates. Those hand-composed formations have been removed. The cloud domain now starts from a weakly perturbed moist tropical boundary layer with overlapping deterministic thermodynamic modes; saturation adjustment, buoyancy, semi-Lagrangian transport and shared wind determine the resulting cloud structures. Regression tests now require spatially localised condensate, a lower-tropospheric initial envelope and measurable evolution under wind, rather than enforcing a three-column silhouette.

The volume material now receives elapsed render time and shared wind. Its billow field advects and deforms between solver texture updates. Rain streaks now share the cloud volume's horizontal bounds and map each streak to its local solver column; visible drops originate at the lowest condensate-bearing or active-fallout layer and descend to the surface. A clear column cannot emit rain. These are source changes, not yet visual acceptance: exact-head shader compilation, integrated tests and fresh four-state captures must pass and be inspected.

## Temporal cloud-morphology verification — 30 December 2026

The ordinary Bevy runtime smoke capture now retains the initial rendered frame and the frame captured after its 165-second natural-weather observation. For that ordinary (unforced) run, the capture script extracts the same fixed upper-sky rectangle from both images, converts each to grayscale edge maps, and computes their mean absolute difference. The run fails if the edge-map delta is at or below 0.0005. This is intended to reject a static cloud silhouette whose lighting alone changes; the result is recorded as `cloud_morphology_edge_delta` and `cloud_morphology_visually_changed` in the natural-weather observation JSON, which is uploaded with the M1 evidence.

This is a temporal image-change regression, not by itself proof of meteorological fidelity: it does not establish that every changed edge belongs to cloud rather than another upper-sky feature, nor that the change is physically plausible. The evidence must therefore be inspected alongside the start/end frames and the solver trace. The four-state weather captures remain a separate gate. Exact-head CI must pass before this check is considered operational.

## Verification progress — 30 December 2026 (continued)

The exact-head CI run `52672455674` reached application/runtime capture on Linux after passing formatting, asset provenance, action-pin checks, script validation, compilation and Clippy. Dependency policy and MSRV also passed.

The Windows workspace check and Clippy passed, but its test suite exposed one obsolete assertion in `cloud_shadow_field_is_soft_and_spatially_localised`: it required the arbitrary first grid corner (`shadow[0]`) to be darker than the peak. The procedurally seeded cloud field is not anchored to that corner, so the assertion encoded the old spatial arrangement rather than the intended invariant. Replaced it with a position-independent requirement that the field have a nonzero peak and a lower minimum, while retaining the sparsity bound. This is a correction to the test's geometric assumption, not a reduction of the cloud-shadow requirement.

Correction commit: `10a1045b37de4f6a64855e3ffadad2983fcf87a8`.

Status at this update:
- Linux: compile and Clippy passed; M1 application capture still running on the previous CI head.
- Windows: compile and Clippy passed; 39/40 tests passed, with the corner-specific cloud-shadow assertion failing. The corrected test awaits exact-head CI.
- Runtime morphology evidence: not yet available; no visual acceptance.
- Four-state captures, full test suite, integrated day, and performance benchmark: not yet confirmed.
- The temporal edge-map check is a necessary automated guard, not a substitute for human inspection of the actual rendered frames.
