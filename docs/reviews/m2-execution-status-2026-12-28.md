# M2 execution status — 28 December 2026

**Milestone:** M2 — Dynamic weather and environmental systems  
**Status:** ACTIVE — cloud morphology accepted; thunder diagnostic implemented; real-device audibility, integrated sequence and target-hardware evidence remain open  
**Branch:** `main`  
**Current source head:** [d96e69f](https://github.com/zharia/uews_simulation_vivarium/commit/d96e69faa8c643098c61822bb29b6ed105179814)  
**Current CI:** [52581228483](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52581228483) — all jobs passed  
**Current CodeQL:** [52581228636](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52581228636) — Rust and Actions analyses passed

## Implemented system

### Weather state and world time

- Seeded, deterministic tropical weather state advances in logical world minutes, independently of render-frame timing.
- Weather regimes include fair, trade-wind, unsettled, wet and dry-spell conditions.
- Temperature, humidity, cloud cover, wind, shower position and rainfall evolve through bounded transitions.
- A logical 24-hour solar cycle moves direct sunlight east-to-west and modulates direct and ambient illumination. The initial scene begins at local noon.
- Capture presets hold fair, overcast, rain and storm conditions stable while evidence is collected.

### Three-dimensional cloud and precipitation path

- `vivarium_core::cloud::CloudDomain` evolves a 24 × 12 × 24 warm-cloud field with temperature, vapour, liquid condensate and velocity.
- The reduced model includes semi-Lagrangian advection, saturation adjustment, latent heating, bulk warm-rain autoconversion and bounded downward precipitation fallout.
- The Bevy renderer uploads the evolving liquid-water field as a 3-D R8 texture and raymarches it through an atmospheric volume using front-to-back Beer-Lambert integration.
- The former decorative 16-puff cloud bank has been removed. The volume is sourced from solver condensate, not hand-authored ellipsoids.
- Rain is represented by one dynamic mesh of 1,400 deterministic streak quads. Particle visibility and density are sampled from the spatial rainfall field; trajectories respond to wind.
- The terrain shader applies local wet-ground darkening around the shower footprint. The ocean shader responds to wind, cloud and rain; the solar cycle and cloud/rain attenuation affect scene lighting.

### Surface hydrology and water accounting

- The island surface uses a 4 × 4 hydrology grid. Soil moisture is a fraction of a documented 150 mm reference storage depth; surface water, rainfall, evaporation, drainage and runoff are tracked in millimetres.
- Infiltration is capped at 0.20 mm per logical minute as a first-order reference parameter. Saturation-dependent drainage and surface runoff are included.
- Cloud-cell precipitation is transported downward at a bounded terminal velocity, accumulated per horizontal column, area-averaged into the 4 × 4 surface grid and applied to the receiving tiles.
- Regression tests check cloud-column fallout conservation, area-weighted transfer to surface tiles, per-tile water-budget closure, persistent wetting, runoff, drainage, evaporation and post-rain soil recovery.

### Spatial wind exposure

- `TropicalEnvironment::wind_at(x, z)` now exposes a deterministic, bounded local wind sample. It models greater coastal exposure, interior shelter, directional upwind/lee differences and smooth low-amplitude local gust modulation.
- The sampler has regression coverage for exposure ordering, deterministic sampling, coordinate clamping and bounded magnitude.
- The Bevy rain-streak renderer still uses the prevailing wind vector uniformly; consuming the new local sampler per particle is the remaining integration task.

## Verification

The last complete Linux runtime workflow reached the four-state capture stage but failed its overcast scene classifier. The application launched on llvmpipe Vulkan and rendered a non-blank frame; the validator reported:

- sky fraction: 0.000000
- ocean fraction: 0.039236
- sand fraction: 0.003472
- vegetation fraction: 0.000278

The failure was in the authored colour-region thresholds, not a shader compilation or startup error. Clouded-weather lighting floors and regime-aware capture classifiers were then recalibrated. The weather artifact upload was changed to retain partial evidence even when a capture gate fails.

A subsequent exact-head run was cancelled by a newer commit before the full acceptance sequence completed. The next run exposed only rustfmt layout in the new wind sampler; that formatting was corrected in `e9decff`.

**Current exact-head CI [52343702615](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52343702615):**
- The previous e9 run completed four weather captures but failed only because Pillow was absent from the CI image; the validator now uses ImageMagick and Python's standard library.
- The new source head `539b1c6` includes multi-layer cloud seeding, the raised far-face volume, local wind integration and a 32-step raymarch. Exact-head formatting, Linux/Windows tests, shader validation, four-state captures and benchmark are pending.
- CodeQL [52343702695](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52343702695): in progress.

No full exact-head pass or four-state visual acceptance is claimed in this record.

## Four-state visual evidence and runtime measurements

The Linux capture job produced all four actual Bevy frames and 60-second runtime records in [artifact 18068854209](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52338486659/artifacts/18068854209). The job failed only in its post-capture validator because the CI image does not include Pillow (`ModuleNotFoundError: No module named 'PIL'`). All four captures and telemetry files were retained. The validator has been rewritten to use ImageMagick plus Python's standard library, and the replacement logic was exercised locally against these exact files.

| Preset | Mean image value | Standard deviation | Average CPU (% of one core) | Maximum RSS |
|---|---:|---:|---:|---:|
| Fair | 0.2514 | 0.1258 | 367.3% | 534.2 MiB |
| Overcast | 0.2670 | 0.1261 | 367.3% | 536.9 MiB |
| Rain | 0.2492 | 0.1250 | 367.1% | 535.4 MiB |
| Storm | 0.2309 | 0.1190 | 368.1% | 531.6 MiB |

All four PNGs are 1280 × 720 and non-blank. Pairwise normalised mean absolute pixel differences are: fair/overcast 0.0653; fair/rain 0.0742; fair/storm 0.0788; overcast/rain 0.0232; overcast/storm 0.0649; rain/storm 0.0620. Each exceeds the validator's 0.002 distinction threshold. Thus the four presets produce measurably different rendered scenes.

**Visual defect found during inspection:** the e9 captures showed the island, sea, sky attenuation and rain streaks, but the raymarched cloud volume was not perceptible. Source head `539b1c6` now seeds distinct lower and elevated condensate formations, moves the volume above the camera's horizon line, increases the liquid-water density response, renders the far-face ray and reduces ray steps from 48 to 32. These are targeted corrections; the cloud-visibility gate remains unpassed until new captures are inspected.

The CPU/RSS figures above are from the CI llvmpipe software Vulkan renderer. They are not target-GPU performance measurements. They establish a software-rendering baseline only; renderer GPU cost, frame pacing and power remain open.

## Remaining M2 acceptance

1. Inspect fresh captures after the two-layer cloud-field, raised-volume and far-face raymarch corrections; then implement and verify projected cloud shadows from the condensate field.
2. Add event-driven thunderstorm lightning with distance-delayed thunder, humidity-driven fog/mist and conditional rainbows; include deterministic event-lifecycle tests.
3. Complete exact-head CI: Linux and Windows compilation/tests, Clippy, shader/pipeline validation, llvmpipe runtime smoke and all-target tests.
4. Retain the release-mode cloud-solver and surface-hydrology benchmark JSON. Record the measured grid, steps, wall time and throughput; do not infer target-GPU performance from llvmpipe.
5. Complete target-hardware renderer profiling when the supported GPU is available. Measure volume-render cost separately from CPU solver/hydrology cost.
6. Keep the known reduced-model limitations explicit: no ice phase, pressure projection, resolved turbulence, drop-size distribution or meteorological calibration against an external dataset.

## Fixed scene invariants

The observer camera, 129 × 129 RootCause heightfield and its provenance, terrain scale/translation, ocean datum, 240 m ocean extent, shoreline and 256 × 12 shelf geometry remain unchanged. Weather work must not redesign the accepted island composition.

## Disposition

**M2 remains ACTIVE.** The weather, cloud, precipitation, hydrology and volumetric presentation paths are implemented in source. Completion depends on exact-head runtime and test evidence, inspection of the four weather-state captures, local-wind visual integration and recorded performance measurements.

## Superseding verification checkpoint — 28 December 2026

The previous remaining-work list is superseded by the exact-head evidence below.

- **Local wind consumer complete:** the rain-streak renderer samples `TropicalEnvironment::wind_at` at each particle's normalised island position and uses the local vector for streak shear and direction. The exposed-coast versus sheltered-interior regression is in `apps/vivarium/src/weather_visuals.rs`.
- **Cloud-shadow consumer complete:** the terrain material now samples a projected, softened 2-D shadow texture derived from vertically integrated 3-D cloud condensate. Solar-direction displacement and cloud-change texture updates are wired into the renderer. Tests cover field size, non-zero shadow output and spatial localisation.
- **Exact-head CI passed:** [52356596480](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52356596480), source head `2547f914f6e3a813f7593355ea5cba1223e66282`. Linux quality/runtime, Windows quality, Rust 1.97.1 MSRV and dependency-policy jobs all succeeded. CodeQL [52356596423](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52356596423) succeeded.
- **Visual evidence:** [weather validation artifact 18077271892](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52356596480/artifacts/18077271892) contains fair, overcast, rain and storm frames plus runtime logs. Direct review found all four non-blank and distinguishable. The cloud volume is visible, but its fair/overcast morphology is sparse and soft; this remains a visual-quality defect rather than a passed art gate.
- **Performance evidence:** [artifact 18075459622](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52356596480/artifacts/18075459622) records 3,073.281 cloud solver steps/s (24×12×24 grid, 360 steps, 117.139 ms) and 6.256 million hydrology minutes/s (16 cells, 10,000 minutes, 1.598 ms). These are CI CPU figures; they do not establish GPU renderer or power performance.

M2 remains ACTIVE. Outstanding work is cloud morphology refinement, deterministic lightning/delayed thunder and mist/rainbow presentation, long unattended/accelerated sequence evidence, and physical target-hardware profiling. The previous note that the rain renderer still uses uniform prevailing wind is obsolete and withdrawn.


## Superseding repository-state checkpoint — 28 December 2026

This section supersedes earlier interim statements above where they describe the local-wind rain consumer, cloud-shadow integration, exact-head CI state or M1/M2 milestone status differently.

- **Current branch:** `main`
- **Current repository head before this documentation checkpoint:** `74126e0df6d198d00623457814368df74fd6c09d`
- **Latest fully verified implementation source:** `2547f914f6e3a813f7593355ea5cba1223e66282`
- **Exact-source-head CI:** [52356596480](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52356596480) — passed.
- **Exact-source-head CodeQL:** [52356596423](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52356596423) — passed.

The implementation source includes the spatial wind sampler consumed by rain-streak trajectories and the projected cloud-shadow texture consumed by the terrain shader. These are no longer outstanding integration tasks.

### Visual review disposition

The four automated Bevy weather captures (fair, overcast, rain and storm) are non-blank and distinguishable. This is useful regression evidence, not final visual acceptance. Inspection of the capture contact sheet found the solver-driven clouds too sparse and soft, especially in fair and overcast conditions. Cloud morphology and spatial continuity remain an active implementation task; do not conceal this shortcoming by describing the four-state classifier as visual sign-off.

### Remaining M2 exit gates

1. Improve cloud morphology and continuity while preserving solver authority over cloud geometry; add measurable field/renderer tests and inspect fresh captures.
2. Implement deterministic thunderstorm lightning and physically delayed thunder, with bounded event lifecycles and deterministic replay tests.
3. Implement humidity/temperature-driven mist and scene-conditioned rainbows; verify their activation and termination conditions.
4. Run a deterministic accelerated sequence and a normal-speed unattended sequence covering fair/calm intervals, trade-wind, overcast, local shower, heavy rain, thunderstorm and clearing. Record seed, logical time, state transitions and consequences.
5. Profile the renderer on actual target hardware: GPU volume cost, frame pacing, memory, active and idle CPU/GPU cost, and power. The llvmpipe CI measurements are not a substitute.
6. Retain explicit reduced-model limitations: no ice phase, pressure projection, resolved turbulence, drop-size distribution or external meteorological calibration.

M2 remains **ACTIVE**. M3 remains **PENDING**. No completion claim is made until the above gates have evidence. The README and roadmap are to be kept aligned with this disposition.


## Cloud morphology refinement checkpoint — 28 December 2026

- **Implementation commit:** [82f9e6a](https://github.com/zharia/uews_simulation_vivarium/commit/82f9e6ac5682b5c0f3756458062c0d640e4d4d2d).
- **Changed file:** `crates/vivarium-core/src/cloud.rs`.
- **Result:** the initial warm-cloud field now seeds three separated lower cumulus cells and one elevated turret. The solver remains authoritative after seeding; no decorative cloud geometry was introduced.
- **Regression coverage:** added a measurable lower-layer column-condensate test requiring three separated peaks. Existing lower/elevated formation and deterministic replay tests remain.
- **Verification:** exact-head CI [52388053974](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52388053974) and CodeQL [52388053960](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52388053960) were queued at the checkpoint. Their outcomes and a fresh render inspection are not yet available; no pass is claimed.
- **Next task:** verify the exact source head, inspect fresh fair/overcast captures for cloud density, separation, continuity and compositional balance, then make only a correction supported by that evidence.

M2 remains ACTIVE. The cloud morphology acceptance gate is not yet closed; lightning/thunder, mist/rainbows, long unattended/accelerated sequence evidence and target-hardware profiling remain open.


### Exact-head formatting correction — 28 December 2026

CI [52388053974](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52388053974) correctly stopped at the Rust formatting gate. The failure was limited to rustfmt's preferred line wrapping in the new condensate-column test; no compile, Clippy or test result was produced by that run. Applied the formatter's exact layout without behavioural changes in [b756938](https://github.com/zharia/uews_simulation_vivarium/commit/b7569385d4a6cd18e00574e241877c14a4bb9584). Replacement exact-head CI [52388194218](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52388194218) and CodeQL [52388194070](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52388194070) are pending against `b756938`. The earlier 82f9e6a verification is superseded; no exact-head pass or visual acceptance is claimed.


## Exact-head visual review and renderer refinement — 29 December 2026

**Reviewed render source:** `b7569385d4a6cd18e00574e241877c14a4bb9584`  
**Evidence:** [weather validation artifact 18088474270](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52388194218/artifacts/18088474270)  
**Exact-head CI:** [52388194218](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52388194218) — passed Linux and Windows quality, compile, Clippy and tests, MSRV, dependency policy, four-state rendering capture and benchmarks.  
**Exact-head CodeQL:** [52388194070](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52388194070) — Rust and Actions analyses passed.

### Visual finding

The four 1280×720 images were independently inspected. They preserve the island/ocean composition and clearly distinguish fair, overcast, rain and storm conditions. Rain and storm show increasing precipitation. The cloud formations, however, remain broad, soft-edged discs with insufficient vertical structure and internal lighting. The solver test proves separated condensate columns; it does not prove visually convincing cumulus. The morphology gate therefore remains OPEN.

The 60-second fair and overcast CI observations report approximately 371% CPU relative to one logical CPU and maximum RSS of approximately 549,304 KiB and 546,572 KiB respectively. The adapter is Mesa llvmpipe software Vulkan on a two-core GitHub runner. These figures are evidence of the hosted software-renderer workload only; they are not physical-GPU frame pacing, power or production resource measurements.

### Renderer correction candidate

Committed directly to `main` as [d869a06](https://github.com/zharia/uews_simulation_vivarium/commit/d869a06d38f38e87d5d3b0807c638eba19165ed2):

- Increased raymarch sampling from 32 to 48 steps.
- Added deterministic multi-scale density-boundary erosion to break the uniformly blurred silhouette while retaining the solver's 3-D condensate as the sole cloud-shape source.
- Added a local density-gradient estimate from the solver texture to light crowns and shade cloud undersides.
- Retained the fixed volume bounds, camera, island, ocean, weather model and dependencies.

Exact-head CI [52400980511](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52400980511) and CodeQL [52400980510](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52400980510) were triggered for this candidate. Their outcomes and fresh rendered images must be inspected before accepting the correction. This candidate is not yet verified or visually accepted.

**Next action:** complete the d869a06 exact-head CI/CodeQL gates and inspect its new four-state render. If it materially improves cloud form without artefacts or unacceptable runtime cost, retain it; otherwise correct the measured defect. Do not mark M2 complete while atmospheric events, long-sequence evidence and target-hardware profiling remain open.


## Shader runtime failure and correction — 29 December 2026

The latest exact-head CI [52414003380](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52414003380), source `4a107e14cb7fcb1fa26feaa3b06c576a6f828213`, passed Linux compilation and Clippy, Windows compilation/Clippy/tests, Rust 1.97.1 MSRV and dependency policy. The Linux M1 render capture failed because Bevy's WESL parser rejected `assets/shaders/cloud_volume.wesl:58`: `fragment` appeared where the parser expected `::`. Downstream four-state capture, Linux tests and benchmark were skipped. The capture log explicitly recorded the shader pipeline error and refused the image.

Inspection found the precise defect: `cloud_detail()` did not close after `return broad * 0.62 + billow * 0.38;`, so the `@fragment` entry point was parsed inside the preceding function. Added the missing closing brace directly to `main` in [327a854](https://github.com/zharia/uews_simulation_vivarium/commit/327a85498409fc5a350b4787040d9efa054902c0). This is a syntax-only correction; shader calculations and visual parameters are unchanged.

CodeQL [52414003387](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52414003387) passed both analyses on the previous source head, not on `327a854`. A subsequent push-triggered exact-head CI run [52417524235](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52417524235) and CodeQL run [52417524554](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52417524554) have started on `327a854`. At the last poll, MSRV and dependency policy passed; Linux compilation, Windows quality and CodeQL were still running. Runtime shader validation, fresh captures, Linux tests and the benchmark remain unverified. Do not infer a pass from the preceding run.

M2 remains ACTIVE / NOT ACCEPTED. Outstanding gates: exact-head CI/runtime and four-state capture; human cloud morphology review; deterministic lightning/delayed thunder; humidity-driven mist and conditional rainbows with lifecycle tests; normal-speed and accelerated seeded weather sequences; release benchmark evidence; and physical target-hardware frame-pacing/GPU/memory/power profiling. No M3 work is authorised.


## Exact-head shader/runtime verification checkpoint — 29 December 2026

- **Source head:** [327a854](https://github.com/zharia/uews_simulation_vivarium/commit/327a85498409fc5a350b4787040d9efa054902c0).
- **Correction:** closed the missing `cloud_detail()` function brace in `assets/shaders/cloud_volume.wesl`; the prior parser error that nested the fragment entry point is corrected without changing shader calculations.
- **CI:** [52417524235](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52417524235). Formatting, action-pin validation, smoke/measurement-script validation, Linux compilation and Clippy passed. Windows compilation, Clippy and tests passed. Rust 1.97.1 MSRV and dependency policy passed. The Linux Bevy M1 render/smoke capture remains in progress; four-state captures, Linux tests and weather benchmark have not started. No render artifact or visual acceptance is available yet.
- **CodeQL:** [52417524554](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52417524554). GitHub Actions analysis passed; Rust analysis remains in progress.
- **Disposition:** M2 remains ACTIVE / NOT ACCEPTED. Do not advance to lightning, mist/rainbows or sequence validation until this first task's exact-head render and fresh four-state visual review are complete. Physical target-hardware profiling remains a separate later exit gate.
- **Documentation alignment:** the roadmap task pointer now identifies source head 327a854 and these exact-head CI/CodeQL runs in commit [39cd0dd](https://github.com/zharia/uews_simulation_vivarium/commit/39cd0dd6e16fbd148e3055adffefa2d5291bca05).


## Exact-head renderer evidence and visual rejection — 29 December 2026

**Verified source:** [327a854](https://github.com/zharia/uews_simulation_vivarium/commit/327a85498409fc5a350b4787040d9efa054902c0)  
**CI:** [52417524235](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52417524235) — completed successfully.  
**CodeQL:** [52417524554](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52417524554) — completed successfully; Rust and Actions analyses passed.

### Automated verification

- Linux: formatting, action pins, asset provenance, smoke/runtime-script checks, workspace/all-target compilation and Clippy passed.
- Windows: workspace/all-target compilation, Clippy and tests passed.
- Rust 1.97.1 MSRV and dependency policy passed.
- Linux Bevy M1 smoke/render capture passed.
- Four deterministic fair/overcast/rain/storm captures and 60-second runtime observations passed the automation's validity and pairwise image-difference checks.
- Linux workspace tests: 69 passed, 0 failed.
- Cloud/hydrology benchmark completed and uploaded.

### Visual review — NOT ACCEPTED

The four 1280×720 images were inspected individually. They show the island/ocean composition and differentiated rain intensity, but the cloud formations remain small, isolated, soft-edged discs. They lack convincing vertical billow, coherent depth and a sufficiently rich cloud silhouette. The automated pairwise pixel-difference check only proves that presets render differently; it does not prove professional visual quality. The cloud morphology gate remains OPEN. These images are evidence of the current defect, not approved product captures.

### Measured CI workload

- Cloud solver: 24×12×24 grid, 360 steps / 3,600 simulated seconds in 122.747 ms; 2,932.863 steps/s and 20.272 million cell updates/s.
- Surface hydrology: 16 cells × 10,000 minutes in 1.691 ms.
- 60-second software-renderer observations: average approximately 372% of one logical CPU; maximum RSS approximately 546–549 MiB across the four presets.
- Runtime and resource figures are from Mesa llvmpipe software Vulkan on GitHub-hosted Linux. They do not establish physical-GPU frame pacing, GPU cost, memory or power.

### Follow-up correction now on main

- [54105af](https://github.com/zharia/uews_simulation_vivarium/commit/54105afa05e08a2fcb2f12204a53c503aea82552): broadened the lower and elevated solver condensate vertical envelopes and added a vertical-body regression assertion.
- [af22a94](https://github.com/zharia/uews_simulation_vivarium/commit/af22a94f83b9aa5d4a5b0f6ce8da3026ef2e84c3): strengthened continuous shader density breakup and detail modulation.
- Exact-head CI [52423667246](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52423667246) and CodeQL [52423667194](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52423667194) are running against af22a94. Fresh captures must be reviewed before accepting the renderer.

M2 remains ACTIVE / NOT ACCEPTED. Lightning/thunder, mist/rainbows, long unattended/accelerated weather histories and physical target-hardware profiling remain open. No M3 work is authorised.


## Cross-platform regression and corrective source checkpoint — 29 December 2026

Exact-head CI [52423667246](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52423667246) exposed a real cross-platform regression in the lower-cumulus vertical-body assertion. Linux formatting, compilation and Clippy passed; Windows compilation and Clippy passed, but Windows workspace tests failed at `cloud::tests::seeded_cumulus_has_tapered_vertical_profiles`. The assertion found that the adjacent layer retained less than 55% of the peak condensate. This was not a runner or infrastructure failure.

The corrective source commit [9e55fbd](https://github.com/zharia/uews_simulation_vivarium/commit/9e55fbd6aaa5fa989b658dec558dd24fe453058a) broadens the lower Gaussian vertical envelope from sigma 2.35 to 3.2 grid layers. The intent is to preserve a coherent lower-cumulus body across adjacent layers while retaining a tapered base and the separate elevated turret. The correction is committed directly to `main`; exact-head Linux/Windows tests, fresh render captures and CodeQL are required before acceptance.

**Current disposition:** M2 ACTIVE / NOT ACCEPTED. The visual morphology gate remains open. Lightning/delayed thunder, humidity/temperature-driven mist, conditional rainbows, long deterministic weather sequences and physical target-hardware profiling remain outstanding. No target-GPU or power claim is inferred from llvmpipe.


## Atmospheric effects implementation and render inspection — 29 December 2026

The exact-head run for [9e55fbd](https://github.com/zharia/uews_simulation_vivarium/commit/9e55fbd6aaa5fa989b658dec558dd24fe453058a) completed successfully: Linux quality, Windows quality, dependency policy, MSRV and both CodeQL analyses passed. The workspace test output records 34 application tests and 35 core tests passing. The weather benchmark reported 3,012.475 cloud-solver steps/s (24×12×24 grid; 360 steps / 3,600 simulated seconds in 119.503 ms), 20.822 million cell updates/s, and 10,000 hydrology minutes in 1.612 ms. These are hosted CI results, not physical GPU measurements.

The four exact-head captures were inspected. The island and rain response are visible and the weather states differ, but cloud volume remains cut off at the top of the observer frame and its silhouettes remain overly rounded/isolated. The visual gate therefore **still fails**. The capture archive is artifact [18106640323](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52425842943/artifacts/18106640323).

New source work on `main`:
- [b3157e5](https://github.com/zharia/uews_simulation_vivarium/commit/b3157e5037397c5ec9c1495e43fcfc3efdb62329) adds a deterministic `AtmosphericEffects` domain model: seeded lightning, distance-derived thunder delay, humidity/temperature/wind-driven mist density, and sunlight/local-rain-conditioned rainbow strength.
- [8b0c504](https://github.com/zharia/uews_simulation_vivarium/commit/8b0c504348d09783c0287bce2535c3a80e32cf2c) strengthens first-strike thunder-distance ordering tests.
- [d9f957c](https://github.com/zharia/uews_simulation_vivarium/commit/d9f957c862bbd430f62c8f503f59fcb2d70bfd2e) lowers the solver volume to bring the cloud formations into the observer sky frame.
- [19ffe71](https://github.com/zharia/uews_simulation_vivarium/commit/19ffe71caaa63690897a0dba8f1e7de61b1c31dc), [4b01e16](https://github.com/zharia/uews_simulation_vivarium/commit/4b01e16dc3b9d510ff866f8540e29a69ee2eebd2), [768d01d](https://github.com/zharia/uews_simulation_vivarium/commit/768d01d7b3edca0daacd824415c4d091f3e085e3), and [7810ba9](https://github.com/zharia/uews_simulation_vivarium/commit/7810ba939c374761e03d64599d36fe0f8a0aeb4a) connect deterministic effect advancement to fixed world time and feed lightning flash illumination into the volumetric cloud shader.

The new code is not yet accepted: exact-head CI/CodeQL must pass and new captures must be inspected. Thunder audio, visible mist and visible rainbow rendering are still open; the domain model alone does not close those presentation tasks. Long-duration deterministic sequences remain to be run against the integrated application. Physical target-GPU frame pacing, memory and power measurements remain unproven by hosted llvmpipe.

**Disposition: M2 ACTIVE / NOT ACCEPTED.**


## Renderer integration and latest verification checkpoint — 29 December 2026

Visible atmospheric presentation has now been added: a humidity-controlled near-surface haze mesh and a sunlight/rain-conditioned rainbow arc are driven by the deterministic `AtmosphericEffects` state. Lightning intensity is passed into the cloud shader for a flash response. The app geometry tests assert finite vertex positions and expected mesh sizes. These effects are implemented, but visual acceptance awaits fresh captures.

The first exact-head run containing the new geometry passed formatting but exposed a test-only missing `Mesh` import in the MSRV compile. The import was corrected in [ffdc4be](https://github.com/zharia/uews_simulation_vivarium/commit/ffdc4be3b7c3693d226b6a5c3aa0d7597c1f67d5). Latest exact-head CI [52430736292](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52430736292) and CodeQL [52430736240](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52430736240) are queued/pending; no pass is claimed yet.

Remaining acceptance gates: fresh cloud morphology captures after the observer-volume shift; visible mist/rainbow/flash review; thunder audio playback and lifecycle validation; long unattended and accelerated application sequences; and target-hardware GPU/frame-pacing/memory/power measurements. M2 remains ACTIVE / NOT ACCEPTED.


## Deterministic effects regression corrections — 29 December 2026

The first integrated cross-platform test run exposed two model defects: the mist humidity response used an inverted saturation-deficit expression, and the thunder-distance test assumed a central observer would always be closer to a randomly placed strike than a corner observer. Both were corrected:
- Humidity activation now uses a direct bounded high-relative-humidity response.
- The thunder regression discovers a seeded strike location, then replays that same strike from the strike location and a distant observer, asserting immediate versus delayed thunder.
- Removed the obsolete humidity intermediate flagged by Clippy.

The latest source candidate is [4699658](https://github.com/zharia/uews_simulation_vivarium/commit/469965824122f47dd298d0cc694fb89d0aef63c0). Exact-head Windows compilation, Clippy and tests pass (35 application tests; 39 core tests). MSRV 1.97.1 and dependency policy pass. Linux compilation and the full render/capture/test/benchmark pipeline remain in progress; CodeQL Rust analysis remains in progress. No Linux or CodeQL success is claimed yet.

The visual gate is still open pending review of fresh captures from this candidate. M2 remains ACTIVE / NOT ACCEPTED. Physical target-hardware profiling remains external to hosted CI.


## Exact-head visual review and corrective implementation — 29 December 2026

The completed exact-head validation on [4699658](https://github.com/zharia/uews_simulation_vivarium/commit/469965824122f47dd298d0cc694fb89d0aef63c0) passed Linux and Windows quality, Rust 1.97.1 MSRV, dependency policy and both CodeQL analyses. The full Linux job also completed the M1 render smoke, four weather captures, tests and benchmark. Its four images were downloaded and individually inspected:
- **Fair:** three soft, isolated cloud masses remain visibly spherical; no accepted cumulus billow.
- **Overcast:** cloud bodies remain rounded and disconnected; the visual state reads as three opaque discs.
- **Rain:** rain streaks are visible, but the rainbow is clipped at the frame edges and presents as partial magenta arcs rather than a legible spectrum.
- **Storm:** heavy rain and a brighter cloud response are visible, but cloud morphology remains spherical and the rainbow remains incorrectly framed.
The capture archive is [artifact 18108099896](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52431446225/artifacts/18108099896). The cloud and rainbow visual gates therefore remain **OPEN** despite successful automated image-pipeline checks.

Corrective source work was committed directly to `main`:
- [bd8e174](https://github.com/zharia/uews_simulation_vivarium/commit/bd8e174110858ddd9a9bb70f95835b11c2b6ac90) increases cloud shader billow frequency, warp amplitude and density-boundary erosion to break up the spherical silhouettes.
- [c2c16c7](https://github.com/zharia/uews_simulation_vivarium/commit/c2c16c77c452d36d25e9ae813e8c9805ef750d03) replaces the clipped red-violet arc with seven individually coloured spectral bands, scaled into the observer's sky frame; mesh tests now assert the bounded geometry.
- [6c74f04](https://github.com/zharia/uews_simulation_vivarium/commit/6c74f04137071a85097febe83caf9cb582be6704) enables Bevy's WAV decoder.
- [fac5261](https://github.com/zharia/uews_simulation_vivarium/commit/fac5261aaef0db7e9d074519337150c565878ac8) synthesises a deterministic four-second thunder roll as PCM WAV data and triggers playback on the rising edge of the model's delayed-thunder audible state. A waveform-header/content regression test was added. No external audio asset or third-party audio dependency was introduced.

Exact-head CI [52436896396](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52436896396) and CodeQL [52436896336](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52436896336) are running on fac5261. The preceding CI attempt on the intermediate manifest-only commit was cancelled by the newer push and is not counted as evidence. The lockfile refresh workflow triggered by the manifest feature change is also being checked. No pass is claimed for the new renderer/audio changes until these exact-head runs finish.

Still open after this implementation checkpoint:
1. Inspect the new four-state captures and iterate again if cloud morphology or rainbow composition still fails visual review.
2. Verify thunder playback on an audio-capable runtime, including delayed onset, one-shot triggering and no duplicate playback during a continuous thunder interval.
3. Complete a deterministic application-level unattended/accelerated sequence covering calm, trade-wind, overcast, shower, heavy rain, thunderstorm and clearing; existing core long-history/replay tests are supporting evidence, not a substitute for this integrated sequence.
4. Obtain physical target-hardware GPU, frame-pacing, memory and idle/active power measurements. Hosted Mesa llvmpipe cannot satisfy this gate; it requires the actual target machine and remains an external hardware dependency.

**Disposition: M2 ACTIVE / NOT ACCEPTED.** No M3 work is authorised.


## WAV dependency lock and regression-test correction — 29 December 2026

The first lockfile refresh attempt correctly caught a test-module import omission in the new thunder regression test. The test module now explicitly imports `thunder_wav_bytes` and `thunder_audio_trigger` in [ccedddd](https://github.com/zharia/uews_simulation_vivarium/commit/cceddd0dfbe97e8a4e348e507010830c5382d377). The Bevy WAV feature is documented in the workspace manifest at [3169e54](https://github.com/zharia/uews_simulation_vivarium/commit/3169e54c3d4f1a534aef5b993b9ecf8bf05d713a).

The refreshed lockfile was successfully generated, resolved with `cargo metadata --locked`, and checked by `cargo check --locked --workspace --all-targets`; `cargo deny --all-features check` also passed. Lockfile workflow [52437407466](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52437407466) completed successfully and published the lockfile as [5d6b846](https://github.com/zharia/uews_simulation_vivarium/commit/5d6b846bacbd4bde5613de23b94ba2aab7f8a511).

Exact-head CI [52437407409](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52437407409) and CodeQL [52437407473](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52437407473) were triggered on 3169e54; they are not yet the final lockfile-bearing head. A new full CI/CodeQL pass must validate the published lockfile and latest source together. M2 remains ACTIVE / NOT ACCEPTED.


## Exact-head verification after WAV lockfile publication — 29 December 2026

The source head now includes the formatting and Clippy corrections discovered by the first full post-audio run:
- [d9708f0](https://github.com/zharia/uews_simulation_vivarium/commit/d9708f0e0928bcba40933c62887e8db499e3ef53) applies the rustfmt-required spectral test wrapping.
- [4c643d9](https://github.com/zharia/uews_simulation_vivarium/commit/4c643d90fc4dfc6b9bd4f5f5b2827eae7e2e00ba) adds finite/range assertions for every rainbow vertex colour.
- [97814f5](https://github.com/zharia/uews_simulation_vivarium/commit/97814f565a4caa84d7fd52096c2604ac8f05f0ef) keeps the spectral assertion line wrapping rustfmt-compatible.
- [c178ec9](https://github.com/zharia/uews_simulation_vivarium/commit/c178ec9c0e5ba0071502371417c6146627e947a5) applies the exact rustfmt output for the spectral-band collection.
- [ec3a394](https://github.com/zharia/uews_simulation_vivarium/commit/ec3a394c55cc8e769af03b8c7dbb5d2610c421a0) replaces a Clippy-rejected constant-size `chunks_exact` call with `as_chunks::<2>()` in the WAV-content test.

On exact candidate [ec3a394](https://github.com/zharia/uews_simulation_vivarium/commit/ec3a394c55cc8e769af03b8c7dbb5d2610c421a0), CI [52439192577](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52439192577) has passed Linux formatting, action-pin validation, smoke-script validation, compilation, Clippy, dependency policy and MSRV 1.97.1. CodeQL [52439192564](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52439192564) passed Rust and Actions analysis. Windows compilation and Clippy passed and its test step remains in progress. Linux M1 smoke/render capture is still in progress; weather captures, full tests and benchmarks have not yet run on this attempt. The previous Linux attempt failed only at Clippy's `chunks_exact_to_as_chunks` lint; this is fixed in ec3a394 and must be revalidated by the current attempt.

The visual corrections still require a fresh four-state artifact and manual inspection. Audio output still requires a physical audio-capable runtime check. A full integrated unattended weather sequence and physical target-GPU/frame-pacing/memory/power measurements remain acceptance gates. Hosted llvmpipe cannot satisfy the physical hardware gate.

**Disposition: M2 ACTIVE / NOT ACCEPTED.**

## CI stall and remaining acceptance gates — 29 December 2026

The latest source candidate remains [ec3a394](https://github.com/zharia/uews_simulation_vivarium/commit/ec3a394c55cc8e769af03b8c7dbb5d2610c421a0). Its CodeQL run [52439192564](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52439192564) completed successfully, including Rust and Actions analysis. CI [52439192577](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52439192577) has not completed: the Windows test step and Linux `Build, smoke-test and capture M1 scene` step remain reported `in_progress`; the run's last reported update is 03:13:14 UTC. No weather-capture artifact is available from this run. This is not a passing CI result and no new visual approval is claimed.

The exact source candidate has passed the reported Linux formatting, action-pin, script-validation, compile, Clippy and dependency-policy steps; Windows compile/Clippy; MSRV Rust 1.97.1; and CodeQL. The Windows test suite and Linux smoke/render stage remain unverified. The four-state weather-capture stage, Linux full test/benchmark stages and artifact upload have not been reached on this attempt.

The implementation now includes deterministic lightning and distance-delayed thunder state, generated WAV thunder audio with rising-edge playback, bounded mist and seven-band rainbow rendering, and additional regression checks. Automated code/tests do not establish that thunder is audible on a real output device or that the new visual treatment is acceptable. Those require audio-capable runtime and fresh image review.

Remaining acceptance gates, without substitution:
1. Resolve the stalled CI attempt or obtain a fresh completed exact-source CI run; require Windows and Linux tests, render smoke, four weather captures, benchmarks and artifact publication.
2. Inspect fair, overcast, rain and storm screenshots at full resolution. Cloud morphology and rainbow composition remain unaccepted until a human visual review says otherwise.
3. Verify delayed thunder on an audio-capable runtime, including audibility, delay, one-shot playback and no retrigger while the audible interval remains active.
4. Run and record an integrated unattended/accelerated application sequence across calm, trade-wind, overcast, shower, heavy rain, thunderstorm and clearing. Core deterministic replay tests are not equivalent to this application-level gate.
5. Profile on the actual target hardware: GPU time, frame pacing, memory and idle/active power. GitHub-hosted Mesa llvmpipe cannot provide this evidence; no target-hardware runner or measurement data is available in this execution context.

**Disposition: M2 ACTIVE / NOT ACCEPTED.** The outstanding runtime, visual and physical-hardware gates are not waived. M3 remains PENDING.


## Render inspection and cloud morphology correction — 29 December 2026

The complete CI run [52439192577](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52439192577) finished successfully on source head `ec3a394`. Linux and Windows quality jobs, MSRV 1.97.1, dependency policy, Linux M1 render smoke, all four weather-state capture checks, Linux tests, Windows tests and the weather benchmark step completed successfully. CodeQL [52439192564](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52439192564) also passed.

**Manual visual acceptance did not pass.** Inspection of the four 1280×720 images in artifact `vivarium-weather-validation` shows that the three principal clouds remain detached, rounded puffs. Rain streaks and the rainbow are visible and the four weather presets are visually distinct, but that does not satisfy the volumetric cumulus morphology requirement. The cloud field is therefore still a release blocker.

The same artifact records four 60-second llvmpipe observations: mean CPU 386.2–386.8% of one logical CPU and maximum RSS 570,064–573,264 KiB. These measurements are software-renderer observations, not target-GPU performance. All four logs warn that no audio device was found; the WAV source is generated and the Bevy playback trigger is wired, but audible playback is **not** verified by this headless run.

A further morphology correction was committed as [a1ee81d](https://github.com/zharia/uews_simulation_vivarium/commit/a1ee81da22112a2ffb739c620105ae21f0784e49). The initial cloud condensate now uses three overlapping, anisotropic convective columns with different vertical centres and widths plus a weak, uneven lower cloud base. This is intended to replace the repeated spherical silhouette with connected cloud shoulders and unequal turrets while retaining the numerical cloud field as the renderer's source. The change requires a new full CI run and fresh manual screenshot review; no visual improvement is claimed until that evidence is available.

**Disposition: M2 ACTIVE / NOT ACCEPTED.** Remaining acceptance gates: review the new four-state images; verify audible thunder on a real audio device; execute a deterministic integrated long-duration weather sequence; and profile the physical target GPU for frame pacing, memory and power. The last two hardware measurements cannot be honestly supplied by GitHub-hosted llvmpipe.

### Current execution checkpoint — 29 December 2026

The source-validation candidate is [faeb7d0](https://github.com/zharia/uews_simulation_vivarium/commit/faeb7d0ebfbfe0d463cbc6a47db168669e85e163); the progress-record commits were then added to `main` as [2a19bd7](https://github.com/zharia/uews_simulation_vivarium/commit/2a19bd70105e0529454e5e80f3fb0a6fdf2f88af), [601d6c5](https://github.com/zharia/uews_simulation_vivarium/commit/601d6c53878e52fe54d3d0a9ffee475d6d2a3b91) and [96ca886](https://github.com/zharia/uews_simulation_vivarium/commit/96ca88665d12de9ba64b04a4f9748a10ade0d67f). The source includes the asymmetric cumulus-column regression, the four-simulated-hour coupled weather/cloud/hydrology regression (240 logical minutes, 1,440 cloud steps, finite-state checks and non-zero cloud fallout), and the recent precipitation assertion correction.

Windows validation on this head completed successfully: compile, Clippy, formatting, and **37 application tests plus 41 core tests**. MSRV 1.97.1 and dependency-policy jobs passed. CodeQL [52494148035](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52494148035) passed on the same head.

Exact-head CI [52494148223](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52494148223) is **not complete**. The Linux quality job has passed formatting, script validation, compilation and Clippy, but its M1 render smoke/capture step remains reported in progress. The job log endpoint is not yet available and no render/weather artifacts have been published. The run's last reported update is 09:46 UTC; this is a stalled or exceptionally long render gate, not a pass. Consequently the fresh four-state image review and Linux test/benchmark stages have not been evidenced for this head.

The implementation already contains WAV decoding and a delayed, edge-triggered thunder playback path. A headless capture without an audio device cannot prove audible playback. The coupled four-hour core regression is evidence for deterministic model coupling, but it is not a substitute for the requested application-level unattended/accelerated regime sequence. That application-level sequence still needs execution and recorded output. Physical target GPU/frame pacing/memory/power profiling also remains unverified; hosted llvmpipe is not a substitute and no target-hardware runner is available in this execution context.

**Disposition: M2 ACTIVE / NOT ACCEPTED.** No visual, audio-device or physical-hardware acceptance is claimed. The remaining evidence gates are explicitly retained rather than waived.


## Exact-head render checkpoint — 29 December 2026, 10:08 UTC

The source-validation candidate remains [faeb7d0](https://github.com/zharia/uews_simulation_vivarium/commit/faeb7d0ebfbfe0d463cbc6a47db168669e85e163), with documentation-only progress commits on top of it. Exact-head CI [52494148223](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52494148223) remains in progress. The Windows quality job, Rust 1.97.1 MSRV job and dependency-policy job have completed successfully; Linux formatting, action-pin validation, smoke-script validation, compilation, Clippy, M1 scene smoke/capture and M1 artifact upload have also completed successfully. The Linux fair/overcast/rain/storm capture step remains in progress; Linux full tests and the cloud/hydrology benchmark have not yet started.

The M1 render artifact [18133718400](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52494148223/artifacts/18133718400) is available. It is the ordinary scene capture and runtime evidence, **not** the four-state weather artifact and not evidence of cloud morphology acceptance. At this checkpoint the weather artifact has not been published. The workflow job-log endpoint returned an unavailable blob while the job was active, so no unobserved capture output or visual result is inferred. CodeQL [52494148035](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52494148035) passed on the same source SHA.

The asymmetric three-column cloud seed, condensate-bridge regression, distinct lower/elevated formation tests, tapered vertical-profile test, spatial-wind advection test and four-simulated-hour coupled weather/cloud/hydrology regression are present in the candidate source. Their Windows test results are green; Linux full-suite verification remains pending with the current CI job. The cloud morphology acceptance gate remains open until the fresh four-state images are available and inspected.

**Disposition unchanged: M2 ACTIVE / NOT ACCEPTED.** No audible-device, integrated application unattended-sequence or physical target-GPU/frame-pacing/memory/power acceptance is claimed. The hosted llvmpipe run cannot close the physical-hardware gate.



## Exact-head continuation checkpoint — 29 December 2026, 10:59 UTC

The implementation source is now [8d80e4e](https://github.com/zharia/uews_simulation_vivarium/commit/8d80e4e55c9f9ff399229b5c6fe9ae86dc88c73a) on `main`. The immediately preceding source head [4993d61](https://github.com/zharia/uews_simulation_vivarium/commit/4993d61492c0f4eb4acf84456cc6ee373bb3983f) passed CI [52498808902](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52498808902) and CodeQL [52498808833](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52498808833). Its Linux job completed the 41 core tests, the cloud/hydrology benchmark and artifact publication; Windows, MSRV and dependency policy passed, and CodeQL Rust/Actions analyses passed.

Current exact-head CI [52503606273](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52503606273) and CodeQL [52503606152](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52503606152) target 8d80e4e. Windows quality, Rust 1.97.1 MSRV, dependency policy and both CodeQL analyses have passed. Linux formatting, action pins, smoke/measurement-script validation, workspace compilation and Clippy have passed. The Linux `Build, smoke-test and capture M1 scene` step remains in progress; its job-log download is not yet available, and no M1/weather artifact is published for this run. Four-state captures, Linux full tests and the benchmark have not yet been reached. This is an incomplete CI run, not a green exact-head result.

The source contains the anisotropic three-column cumulus seed, distinct vertical profiles, condensate bridge regression and four-simulated-hour coupled weather/cloud/hydrology regression. The cloud morphology acceptance gate remains open until fresh captures are inspected. The four-hour core test does not replace an integrated application-level unattended/accelerated sequence. Thunder audio remains unverified on a physical audio device. Target-GPU frame pacing, GPU cost, memory and idle/active power remain unmeasured; hosted llvmpipe cannot satisfy that gate.

**Next action:** obtain the exact-head Linux render result; if it succeeds, inspect the four fresh images and proceed to the next M2 gate only after the cloud/rainbow visual disposition is recorded. If it fails or times out, diagnose the actual log and correct the smallest in-scope cause. M2 remains ACTIVE / NOT ACCEPTED; M3 remains PENDING.


## Superseding evidence checkpoint — 29 December 2026

This checkpoint supersedes earlier statements that the exact-head Linux render, four-state capture and benchmark were still running or pending.

- **Exact source head validated:** `8d80e4e55c9f9ff399229b5c6fe9ae86dc88c73a`; CI [52503606273](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52503606273) completed successfully. Linux and Windows quality, Rust 1.97.1 MSRV and dependency policy passed. Linux completed the Bevy scene smoke test, four-state weather capture, all-target tests and benchmark.
- **Test totals:** 37 application tests and 41 core tests passed. The coupled cloud/weather/hydrology tropical-day regression passed.
- **Four-state evidence:** [artifact 18138663305](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52503606273/artifacts/18138663305) contains 1280 × 720 fair, overcast, rain and storm frames with runtime records. [M1 render artifact 18137654881](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52503606273/artifacts/18137654881) and [performance artifact 18139435446](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52503606273/artifacts/18139435446) were also retained.
- **Measured CPU performance:** cloud solver: 360 steps over a 24 × 12 × 24 grid in 134.039 ms, or 2,685.794 steps/s and 18.56 million cell updates/s. Surface hydrology: 10,000 minutes over 16 cells in 1.848 ms. These are hosted CI CPU measurements, not target-GPU performance.
- **Visual review outcome:** the frames demonstrate distinct weather regimes, visible rain, and a rainbow in rain/storm. They also show three separate rounded cloud masses. The intended condensate bridge is not sufficiently legible in the rendered result. Visual acceptance is therefore **FAILED / OPEN**, notwithstanding the morphology regression tests.
- **Targeted shader correction committed:** `ce09dde1cfce5c98cc2ca52eb58286e9a4ce73df` lowers the cloud-volume density threshold and reduces procedural erosion so low-density condensate bridges can survive raymarch density shaping without broadening the solver footprint. Exact-head CI [52508367711](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52508367711) and CodeQL [52508367739](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52508367739) are running against this correction. No visual improvement is claimed until the new captures are inspected.

### Remaining M2 exit gates

1. Pass exact-head CI and inspect the corrected full-resolution four-state captures; refine only if the condensate bridge remains visually detached or the footprint becomes too broad.
2. Run and record a deterministic unattended/accelerated sequence spanning calm, trade-wind, overcast, shower, heavy rain, thunderstorm and clearing, with transition and persistence assertions.
3. Verify thunder audibility, delay and one-shot behaviour on a real audio-capable runtime; unit tests alone do not prove audible output.
4. Profile GPU time, frame pacing, memory and idle/active power on the actual target hardware. Hosted llvmpipe cannot satisfy this gate.
5. Keep the reduced warm-cloud model limitations explicit; do not imply meteorological calibration or production weather-prediction fidelity.

**Disposition: M2 ACTIVE / NOT ACCEPTED. M3 remains PENDING.** No later milestone work is authorised until these gates are evidenced.


- **Correction CodeQL result:** CodeQL [52508367739](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52508367739) has now completed successfully. The correction's Windows quality, Rust 1.97.1 MSRV and dependency-policy jobs have also passed. Linux has passed formatting, script validation, compilation and Clippy; its four-state capture step is still running. The corrected render has not yet been visually accepted.


## Superseding exact-head checkpoint — 29 December 2026, 11:42 UTC

This checkpoint supersedes the earlier statements that CI [52508367711](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52508367711) was still running.

- **Validated source head:** [ce09dde](https://github.com/zharia/uews_simulation_vivarium/commit/ce09dde1cfce5c98cc2ca52eb58286e9a4ce73df). Exact-head CI completed successfully: Linux and Windows quality, Rust 1.97.1 MSRV, dependency policy, formatting, compilation, Clippy, runtime capture, tests and benchmark passed. CodeQL [52508367739](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52508367739) passed Rust and Actions analysis.
- **Tests:** 37 application tests and 41 core tests passed, including the coupled tropical-day cloud/weather/hydrology regression.
- **Fresh render evidence:** four 1280 × 720 captures and runtime logs are in [weather validation artifact 18139324687](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52508367711/artifacts/18139324687). Fair is clear; overcast shows three distinct cloud lobes; rain and storm show rainfall and a rainbow. The intended condensate bridge still does not read as a continuous formation. **The visual gate remains FAILED / OPEN.** The density-threshold shader correction alone did not resolve the rendered morphology.
- **Performance:** cloud solver: 360 steps over a 24 × 12 × 24 grid in 133.877 ms, or 2,689.034 steps/s and 18.59 million cell updates/s. Surface hydrology: 10,000 minutes over 16 cells in 1.861 ms. These are hosted CI CPU measurements, not target-GPU performance. Performance evidence is [artifact 18140417798](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52508367711/artifacts/18140417798).
- **Next source correction:** [7d48237](https://github.com/zharia/uews_simulation_vivarium/commit/7d482377f681c88ad1699e965255ba8da267151a) strengthens only the localized solver condensate shoulders and raises their vertical body, retaining the existing plume-centre-line constraint rather than adding a scene-wide cloud sheet. Exact-head CI [52512905287](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52512905287) and CodeQL [52512905208](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52512905208) have been triggered; results and fresh captures are pending. This is a targeted hypothesis, not yet a visual pass.

### Remaining M2 exit gates

1. Validate [7d48237](https://github.com/zharia/uews_simulation_vivarium/commit/7d482377f681c88ad1699e965255ba8da267151a) and inspect its four fresh renders. The bridge must be visually continuous while surrounding sky remains clear and the cloud footprint remains localised.
2. Run and record a deterministic unattended/accelerated sequence spanning calm, trade-wind, overcast, shower, heavy rain, thunderstorm and clearing, with transition and persistence assertions.
3. Verify thunder audibility, delay and one-shot behaviour on an audio-capable runtime; headless tests do not establish audible output.
4. Profile GPU time, frame pacing, memory and idle/active power on target hardware. Hosted llvmpipe cannot satisfy this gate.
5. Keep the reduced warm-cloud model limitations explicit; do not imply meteorological calibration or production weather-prediction fidelity.

**Disposition: M2 ACTIVE / NOT ACCEPTED. M3 remains PENDING.** No later milestone work is being started while these M2 gates remain open.


## Cloud-bridge correction checkpoint — 29 December 2026, 11:46 UTC

The first stronger-bridge candidate [7d48237](https://github.com/zharia/uews_simulation_vivarium/commit/7d482377f681c88ad1699e965255ba8da267151a) exposed a real regression in the existing morphology tests: increasing bridge strength and vertical spread flattened the lower formation enough to erase the intended horizontal distinction and central-turret height. Windows compilation and Clippy passed; 39/41 core tests passed, with the two cloud-morphology regressions failing. The test suite was not weakened.

The source was immediately corrected in [c5fcd92](https://github.com/zharia/uews_simulation_vivarium/commit/c5fcd929352072b453d126a18b630a230ddc2a5c): bridge strength is now a restrained 0.34 and the lower-base vertical profile is returned to a narrower 1.5-layer spread centred at 1.9. This preserves the original separation constraints while making a smaller, localised bridge adjustment. Exact-head CI [52513404840](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52513404840) and CodeQL [52513404742](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52513404742) are queued. No pass is claimed until those checks and fresh images complete.

**M2 remains ACTIVE / NOT ACCEPTED.** The cloud visual gate is still open; the unattended weather sequence, audio-device thunder verification and target-hardware profiling also remain open. M3 remains PENDING.


## Condensate-path refinement — 29 December 2026, 11:49 UTC

The restrained geometry retune in [c5fcd92](https://github.com/zharia/uews_simulation_vivarium/commit/c5fcd929352072b453d126a18b630a230ddc2a5c) restores the narrow vertical cloud profile. Review of the initial-condition field showed that simply increasing the lower-base geometry still leaves weak condensate at the western link. The next candidate [5c91c55](https://github.com/zharia/uews_simulation_vivarium/commit/5c91c55c89a269ed680142afd3edded3b1a343b7) therefore adds a small vapour excess only along the existing plume-centre-line bridge. It does not add thermal lift or widen the cloud footprint. The regression now checks condensate at both intermediate links as well as the central bridge and clear-sky control. Exact-head CI [52513653801](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52513653801) and CodeQL [52513653836](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52513653836) are pending. This is not visually accepted until fresh captures are reviewed.

**M2 remains ACTIVE / NOT ACCEPTED.** The visual, unattended-sequence, audio-device and target-hardware gates remain open.


## Localized bridge moisture refinement — 29 December 2026, 11:52 UTC

Candidate [5c91c55](https://github.com/zharia/uews_simulation_vivarium/commit/5c91c55c89a269ed680142afd3edded3b1a343b7) added uniform bridge moisture and exposed a renderer-headroom regression: the application texture test found the peak initial condensate exceeded its designed headroom. The cloud morphology tests were not the failure. The next candidate [3ca3ac2](https://github.com/zharia/uews_simulation_vivarium/commit/3ca3ac20bd37fa96daaf7efd3728dd0f696a3dfb) tapers bridge moisture inversely with the local cloud-core density. This targets the weak intermediate links while leaving the convective cores and their texture headroom intact. The two intermediate-link condensate assertions and existing clear-sky/turret/headroom tests remain enabled. Exact-head CI and CodeQL are pending; no visual pass is claimed.


The uniform-moisture candidate [5c91c55](https://github.com/zharia/uews_simulation_vivarium/commit/5c91c55c89a269ed680142afd3edded3b1a343b7) failed the existing texture-headroom assertion because it raised peak initial condensate too far. The localized taper candidate [3ca3ac2](https://github.com/zharia/uews_simulation_vivarium/commit/3ca3ac20bd37fa96daaf7efd3728dd0f696a3dfb) addresses that by reducing bridge-specific moisture near already dense cloud cores. Its first Linux run stopped at rustfmt; the exact formatting correction is [5f0e6c8](https://github.com/zharia/uews_simulation_vivarium/commit/5f0e6c89065df09e6f1be58882de4bebd262338d). Exact-head CI [52514336562](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52514336562) and CodeQL [52514336657](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52514336657) are pending.


## Root-cause correction: shader erosion — 29 December 2026

Research and source tracing identified the cloud-bridge fragmentation as a renderer defect. The solver density texture stores `liquid_g_kg / 4`; the volume shader was subtracting an absolute noise term (up to 0.21) irrespective of raw density. That can remove all weak condensate in a bridge and fragment one solver-connected field into separate visible lobes. The shader correction [8547cc5](https://github.com/zharia/uews_simulation_vivarium/commit/8547cc5095b062120ad93b8d37c7e32f9eb8c192) makes erosion proportional to raw solver density, retaining low-density links while preserving detail erosion on dense cores. This follows the density-remapping principle in the SIGGRAPH 2017 Nubis cloud-density model and is consistent with shallow-cumulus core/periphery mixing literature (Cambridge DOI 10.1017/CBO9781316117422.017; AGU DOI 10.1029/2023GL105746).

The previous shader and solver tuning experiments are retained in the history; no acceptance test was removed. Exact-head CI and fresh images are the next gate. M2 remains ACTIVE / NOT ACCEPTED until the images and remaining weather/audio/hardware gates pass.


## Fresh shader-correction evidence — 29 December 2026, 12:20 UTC

The shader density-erosion correction [8547cc5](https://github.com/zharia/uews_simulation_vivarium/commit/8547cc5095b062120ad93b8d37c7e32f9eb8c192) completed exact-source CI [52515675727](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52515675727) successfully. Linux and Windows quality, Rust 1.97.1 MSRV, dependency policy and the Linux render/test/benchmark stages passed. CodeQL [52515675750](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52515675750) passed both Actions and Rust analysis. The workflow's tested source SHA is 8547cc5; subsequent commits on main in this checkpoint are documentation-only.

Fresh 1280 × 720 fair, overcast, rain and storm captures plus 60-second runtime observations are retained in [weather validation artifact 18143736910](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52515675727/artifacts/18143736910). Manual inspection establishes:

- Fair: predominantly clear sky, with only faint residual cloud wisps.
- Overcast: three unequal cloud shoulders are now visibly joined into one continuous condensate formation.
- Rain and storm: the central cloud body visibly bridges the lateral shoulders; rain streaks and the rainbow remain visible.
- The former three-detached-lobes failure is corrected in these captures. **The condensate-bridge continuity gate passes.** The volume still reads as a broad, smooth, horizontally flattened formation rather than convincing cauliflower-like cumulus. Overall cloud-morphology polish therefore remains open; this is not a claim of final visual acceptance.

The release-mode benchmark measured 360 cloud steps on a 24 × 12 × 24 grid in 99.118 ms (3,632.033 steps/s; 25.10 million cell updates/s). The 16-cell, 10,000-minute surface-hydrology benchmark completed in 1.332 ms. Four 60-second software-renderer observations recorded approximately 375.5–376.7% CPU relative to one logical CPU and maximum RSS of 573–577 MiB. The environment is Mesa llvmpipe; these are hosted software-renderer measurements, not target-GPU frame pacing, GPU memory or power measurements.

### Remaining M2 exit gates after this run

1. Refine and review the cloud volume's shape at observer scale without breaking the now-connected condensate bridge, clear-sky control or localised footprint.
2. Execute and retain a deterministic integrated unattended/accelerated application sequence covering calm, trade-wind, overcast, shower, heavy rain, thunderstorm and clearing, including transition and persistence evidence. Existing seeded-history and four-hour coupled regressions do not substitute for this application-level sequence.
3. Verify actual thunder audibility, delay and one-shot behaviour on an audio-capable runtime. The headless CI logs cannot establish audible playback.
4. Profile GPU time, frame pacing, GPU memory and idle/active power on the actual target hardware. Hosted llvmpipe cannot satisfy this gate.

**Disposition: M2 ACTIVE / NOT ACCEPTED. M3 remains PENDING.** The bridge correction is validated; the project is not complete and no remaining gate is waived.


## Cumulus morphology regression and correction — 29 December 2026, 12:50 UTC

The fresh four-state captures from the exact-head 8547cc5 run establish that the bridge is continuous but the cloud still reads as a smooth, broad horizontal canopy. This is a visual failure, despite the prior bridge-continuity pass. The four images and runtime records are in artifact [18143736910](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52515675727/artifacts/18143736910).

The first observer-scale seed-geometry retune was committed in [910e10c](https://github.com/zharia/uews_simulation_vivarium/commit/910e10cc969cb2777cbbe2075c602854e85200a9), followed by a local bridge-moisture adjustment in [b6f6540](https://github.com/zharia/uews_simulation_vivarium/commit/b6f6540b91bce19a2ce1c5390417b69ae9cc59a8). That candidate exposed three regressions in the existing cloud-shape tests: the central turret no longer had a higher peak than the western shoulder, lower/elevated formations lost horizontal separation, and the lower cloud profile no longer tapered sufficiently. Those tests were retained unchanged.

Source inspection isolated the cause: the broadened vertical profiles and an altitude-unbounded bridge vapour excess filled the central column and obscured the intended height hierarchy. Candidate [b078a05](https://github.com/zharia/uews_simulation_vivarium/commit/b078a05d3169e76fd55fb72a9564306de221950e) narrows the west/east/central vertical profiles, raises the central turret, relocates the elevated formation away from the lower eastern column, and confines bridge moisture to the lower bridge layer outside the plume cores. The Linux job for that candidate stopped at rustfmt before compilation; Windows validation was cancelled by the subsequent formatting-only commit.

The formatting correction is [80b0640](https://github.com/zharia/uews_simulation_vivarium/commit/80b0640e47b57097c970b1e52ce28af58572cae2). Its exact-head CI [52523998523](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52523998523) and CodeQL [52523998484](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52523998484) are pending. **No morphology test or visual gate is claimed to pass at this checkpoint.** Fresh fair, overcast, rain and storm captures must be inspected before the next shape change.

### Current disposition

- Cloud solver and renderer morphology: **OPEN / NOT ACCEPTED** pending exact-head test results and fresh captures.
- Deterministic full weather lifecycle: existing seeded-history and four-hour coupled tests are useful but do not yet constitute the requested unattended lifecycle record.
- Thunder audio: WAV validity and logical one-shot tests pass; actual output-device audibility remains unverified.
- Hardware profiling: llvmpipe measurements are not target-GPU or power evidence.

**M2 remains ACTIVE / NOT ACCEPTED. M3 remains PENDING.**


## Deterministic unattended weather lifecycle — 29 December 2026, 12:54 UTC

A focused end-to-end domain regression has now been added in `crates/vivarium-core/src/lib.rs`: `unattended_tropical_weather_lifecycle_is_reproducible_and_leaves_persistent_aftermath`.

The test advances a seeded world without user input through:
- Calm dry spell.
- Established trade wind.
- Overcast convective development.
- Localised shower.
- Sustained heavy rain with measurable soil wetting and runoff.
- 1,200 seconds of thunderstorm electrical progression, asserting lightning and at least one audible-thunder interval.
- Natural rainfall decay and clearing, asserting residual soil storage/runoff followed by declining soil moisture.

The entire sequence is replayed twice from the same seed and its stage trace, weather state, atmospheric effects, clock and measured checkpoints must compare identically. It complements—not replaces—the four-hour cloud-to-hydrology coupling test and the dedicated distance-ordering and one-shot audio trigger tests.

Implementation commit: [485c61b](https://github.com/zharia/uews_simulation_vivarium/commit/485c61b187379e5cb577437053dc667c41433f51). Exact-head CI [52524871233](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52524871233) and CodeQL [52524871181](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52524871181) are running. The prior 80b0640 Linux render job was cancelled by the new main-branch push before its captures uploaded; the new exact-head run must provide the authoritative render evidence.

**No new gate is marked passed by this test addition.** The deterministic unattended weather lifecycle is implemented but pending exact-head CI. Cloud morphology remains pending new four-state visual inspection; real output-device thunder and target-GPU performance remain hardware gates.


### Lifecycle-test formatting correction — 29 December 2026, 12:55 UTC

The initial lifecycle-test commit [485c61b](https://github.com/zharia/uews_simulation_vivarium/commit/485c61b187379e5cb577437053dc667c41433f51) was rejected by the Linux formatting gate before compilation. The test logic was retained; formatting was corrected in [e8d7b4e](https://github.com/zharia/uews_simulation_vivarium/commit/e8d7b4e31c1a092840b80bc5eed9db803dee14a7). Exact-head CI [52525021464](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52525021464) and CodeQL [52525021379](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52525021379) are now running against the formatted source. The prior 485c61b run stopped at formatting and did not validate the lifecycle test.


### Final Rust formatting pass for unattended lifecycle test — 29 December 2026, 12:56 UTC

The e8d7b4e run identified two final rustfmt-only differences in the test helper signature and a wrapped aggregate expression. Both were corrected exactly as reported, without changing the scenario, assertions or test thresholds, in [6c4f18e](https://github.com/zharia/uews_simulation_vivarium/commit/6c4f18edcd953e5ffdd1ec0cd5b4169607082ae4). CI [52525182555](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52525182555) and CodeQL [52525182521](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52525182521) are the authoritative current-head checks.


## Observer-depth projection correction — 29 December 2026, 12:58 UTC

Camera-space analysis exposed the central geometric cause of the flattened canopy. The fixed observer is at (0, 13, 24), looking towards (0, 1, 0). The old seeded lower columns were placed at substantially different depths: west z=0.25, central z=0.72 and east z=0.34. Under the camera's upward screen vector, the depth offsets almost exactly cancelled their unequal physical peak heights. The central column was numerically taller but projected at almost the same screen-space height as the two shoulders.

Commit [c87117b](https://github.com/zharia/uews_simulation_vivarium/commit/c87117bf2271e36ebe5041acba86e839b9247bde) aligns the three lower columns to a narrow depth band (z=0.45, 0.55 and 0.47), preserving their distinct x positions and unequal vertical centres. The two narrow oblique bridge segments follow the relocated plume centres. The morphology test sample coordinates were moved with the formations; the existing thresholds for central-turret dominance, bridge condensate, three separated lower cells, clear sky, and vertical taper remain unchanged. This is a geometry correction grounded in the observer transform, not a relaxed acceptance criterion.

Exact-head CI and fresh four-state captures are required. No visual pass is claimed at this checkpoint. The prior in-flight 6c4f18e render run was superseded by this code correction before its four-state artifact had been uploaded.


The camera-space calculation makes this visible in numbers. With the previous lower-plume centres and their sampled peak layers, the camera-up projections were approximately 9.75 (west), 10.19 (central), and 9.65 (east): a total apparent height spread of only 0.54 scene units. With the relocated depth band and unchanged peak layers, the projections are approximately 6.97, 11.14, and 8.61 respectively. The central peak is now projected 2.53 units above the eastern shoulder and 4.17 above the western shoulder. These are geometric predictions from the fixed camera transform and sampled solver peaks; the four rendered images remain the acceptance evidence.


### Seed literal lint correction — 29 December 2026, 13:02 UTC

The Windows Clippy pass on c87117b caught only uneven hexadecimal byte grouping in the new deterministic lifecycle test. Both occurrences were rewritten as the equivalent value `0x0057_4541_5448_4552` in [e231841](https://github.com/zharia/uews_simulation_vivarium/commit/e2318412f580ba04f0cad482b8891253e6804c51). No model values, event sequence, assertions or thresholds changed. The c87117b workflow was superseded before Linux render captures uploaded; e231841 is the new exact code head for validation.


### Exact-head validation update — 29 December 2026, 13:10 UTC

For code head [e231841](https://github.com/zharia/uews_simulation_vivarium/commit/e2318412f580ba04f0cad482b8891253e6804c51): Windows compilation, Clippy and all tests passed (37 application tests; 42 core tests). The new unattended lifecycle regression passed. MSRV and dependency policy passed. Both CodeQL analyses passed in [52526278863](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52526278863). Linux formatting, compilation and Clippy passed; the Linux Bevy smoke-render/capture step remains active in [CI 52526278900](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52526278900), so no new weather screenshots or performance artifact have yet been accepted.


## Consolidated M2 evidence — 29 December 2026, 17:04 SAST

### Natural weather lifecycle

The weather evolution was audited beyond the original staged test. The old wind equation accumulated a permanent drift, holding the broad regime in trade-wind conditions; it also lacked a sufficient recovery path after wet periods. The model now relaxes wind toward a prevailing tropical vector, includes wind-driven drying, and couples an established rain core to a storm-cloud response. The first-hour regression now owns cloud-onset acceptance; a separate full-day regression owns the heavy-rain and thunderstorm requirements.

The full-day test starts from TropicalEnvironment::new() and does not alter weather fields, wind, cloud cover, rain rate or shower position. Over 1,440 unattended logical minutes it requires fair, trade-wind, unsettled and wet regimes, heavy rain, storm cloud cover, lightning, at least one delayed audible-thunder interval, measurable accumulated rainfall and runoff. Weather and electrical events share the same seeded random clock. Two complete runs must compare identically.

- Weather evolution: [a85b57a](https://github.com/zharia/uews_simulation_vivarium/commit/a85b57a3addf5d98a3728e6bf59ebd625458ff13)
- Formatting: [6222950](https://github.com/zharia/uews_simulation_vivarium/commit/6222950078e210ff2d9fdd196f4bd4329c72450b)
- First-hour/full-day test separation: [03e0896](https://github.com/zharia/uews_simulation_vivarium/commit/03e0896c1b074acb3cea2828a960c0c997577548)
- Exact-head CI [52540986874](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52540986874) and CodeQL [52540986901](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52540986901) passed. Windows recorded 37 application tests and 43 core tests, including both unforced weather regressions.

### Cloud morphology: rejected captures and current candidate

The successful 03e0896 CI produced all four weather captures. Visual inspection rejected the cloud result: the central crown was pushed to the top edge and appeared as a tiny detached remnant, while the two side clouds remained disconnected. Automated image validity and pairwise-difference checks did not detect this morphological failure. The rejected image evidence is artifact [18153848185](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52540986874/artifacts/18153848185).

The current source candidate [932efd4](https://github.com/zharia/uews_simulation_vivarium/commit/932efd4ac4b42c5c8a5e43349957ca666cf1e1dd) brings the central lower plume back from vertical centre 6.1 to 4.8, lowers the side plume centres to layer 2.0, slightly narrows the side cores, thickens the lower condensate bridge, and moves the small elevated plume down to 7.8. The existing height-separation, vertical-taper, three-cell separation, bridge-liquid and upper-layer continuity thresholds have not been relaxed.

For 932efd4, Windows compilation/Clippy and all 80 tests passed (37 application; 43 core); MSRV, dependency policy and CodeQL passed. Linux formatting, compilation and Clippy passed; the live Bevy smoke/render stage is still running in [CI 52545833656](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52545833656). **No visual acceptance is claimed for 932efd4 until its own four-state images are inspected.**

### Performance evidence and its boundary

The completed 03e0896 benchmark artifact [18153608799](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52540986874/artifacts/18153608799) records 3,483.472 cloud-solver steps/s for the 24×12×24 grid (24.08 million cell updates/s) and 6.82 million 16-cell hydrology minutes/s. These are hosted-CPU domain benchmarks.

The corresponding rendering observations ran on Mesa llvmpipe software Vulkan: approximately 3.7 CPU cores consumed and 558–563 MiB RSS during the four-state windows. They are not target-GPU measurements, nor do they establish power draw or frame pacing on the intended hardware.

### M2 disposition

- Unforced seeded 24-hour weather evolution and deterministic replay: **implemented and CI-tested**.
- Staged weather/hydrology aftermath and recovery: **CI-tested**.
- Cloud morphology: **OPEN / NOT ACCEPTED**, pending manual review of the exact-head 932efd4 captures.
- Normal-speed unattended variation with recorded weather-state observations: **OPEN**. The full-day test is deterministic simulation evidence, not a normal-speed visual observation.
- Audible thunder on a real audio-capable output device: **OPEN**. WAV validity and logical one-shot/delay tests do not establish physical audibility; hosted Linux reported no audio device.
- Target-GPU frame pacing, memory and idle/active power: **OPEN**. llvmpipe evidence is not a substitute.
- Reduced warm-cloud model limitations remain explicit; this is not a complete or calibrated numerical weather model.

**M2 remains ACTIVE / NOT ACCEPTED. M3 remains PENDING.**


### Production-seed alignment follow-up — 29 December 2026, 17:13 SAST

The unforced 24-hour test presently uses validation seed 0x0057454154484552. The application's fixed WORLD_SEED is 0x564956415249554d. The separate first-hour cloud-onset regression already uses WORLD_SEED, but that does not prove the full-day storm/lightning/recovery sequence under the production seed. The full-day result remains a valid deterministic test-seed result; production-seed full-day verification is an outstanding acceptance subtask and must pass before claiming the application's default daily sequence is proven.

### Production-seed daily-cycle verification — 29 December 2026, 17:46 SAST

The full-day unattended weather regression has now been changed from the dedicated validation seed to the application's shared `DEFAULT_WORLD_SEED` (`0x564956415249554d`). The test requires deterministic replay, fair/trade-wind/unsettled/wet regimes, recovery to fair after the wet period, heavy rain, storm cloud cover, lightning, delayed audible-thunder intervals, rainfall and runoff. The duplicate application-local seed was removed; the Bevy runtime and domain regression now consume the same exported constant.

The exact-head Windows 2025 CI job for `e9ffc517` passed formatting, compilation, Clippy and all tests: 37 application tests and 43 core tests. In particular, `environment_tests::unforced_tropical_day_replays_fair_wet_trade_wind_and_natural_thunderstorms` passed using the production seed. MSRV and dependency-policy jobs also passed, and CodeQL [52553894155](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52553894155) passed. Linux exact-head CI [52553893970](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52553893970) remained in the Bevy smoke-render stage at the time of this update; the complete exact-head Linux result and its new render/weather artifacts are still pending.

### Cloud morphology visual review — 29 December 2026, 17:46 SAST

Four-state images in artifact [18156807128](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52545833656/artifacts/18156807128) have been inspected at 1280×720. The artifact was produced by source candidate [932efd4](https://github.com/zharia/uews_simulation_vivarium/commit/932efd4ac4b42c5c8a5e43349957ca666cf1e1dd). A source comparison from 932efd4 to e9ffc517 confirms that `crates/vivarium-core/src/cloud.rs`, `apps/vivarium/src/weather_visuals.rs` and `assets/shaders/cloud_volume.wesl` are unchanged; the cloud geometry and rendering implementation in the inspected artifact therefore remain current. Later application changes add normal-runtime weather observation and consolidate the production seed, without altering the cloud volume.

**Disposition: REJECTED / NOT ACCEPTED.** The condensate bridge is connected and the central crown is within the frame. However, overcast, rain and storm still present as a broad, smooth, horizontally extended two-lobed shelf. The central rise is insufficiently distinct at observer scale, and the silhouette lacks the vertical billow hierarchy and irregular cauliflower structure required by the visual style guide. Fair-state cloud wisps are too faint to establish a convincing form. This is a visual rejection despite passing solver morphology tests; no existing thresholds are waived.

The active task remains cloud morphology correction followed by fresh exact-head four-state capture and inspection. M2 remains ACTIVE / NOT ACCEPTED; M3 remains PENDING. Physical audio-device thunder verification and target-GPU frame-time, memory and power measurements remain separate hardware gates.

### Cumulus morphology refinement — 29 December 2026, 17:50 SAST

Following the visual rejection above, the seeded cloud geometry was adjusted in [6594cd8](https://github.com/zharia/uews_simulation_vivarium/commit/6594cd85f6d258169a1e71f4a807e49a10289adc). West/east plume radii were narrowed from 0.09×0.10 to 0.075×0.09; the central plume was tightened from 0.10×0.10 to 0.09×0.095; the side-column vertical centres were lowered from layer 2.0 to 1.55 and their vertical widths reduced from 1.65 to 1.35; and bridge-segment radius was narrowed from 0.09 to 0.075. The central crown height and all existing morphology acceptance thresholds were retained. The change targets the excessive side-lobe width and shallow saddle seen in the rejected captures; it does not replace the solver with decorative geometry.

A numerical reproduction of the initial-condition calculation gives west/central/east peak layers 2/5/2 and retains the existing bridge samples above their current thresholds. This is a local calculation of the seeded initial field, not a substitute for the Rust test suite or rendered evidence. Exact-head CI [52556530370](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52556530370) and CodeQL [52556530413](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52556530413) are running. The correction remains visually unaccepted until its own fresh four-state artifact is reviewed.

### Cloud-density headroom regression and correction — 29 December 2026

Exact-head Windows CI for [6594cd8](https://github.com/zharia/uews_simulation_vivarium/commit/6594cd85f6d258169a1e71f4a807e49a10289adc) exposed one regression: `weather_visuals::tests::volume_texture_contains_the_initial_solver_condensate_field` failed because the narrowed bridge concentrated enough initial condensate to exceed the existing texture headroom ceiling. The other 36 application tests passed. This was a real acceptance failure; the threshold was not relaxed.

Correction [dc9bf7d](https://github.com/zharia/uews_simulation_vivarium/commit/dc9bf7d1ddb15da376ab832e2347cc02470fc33c) reduces the bridge multiplier from 0.36 to 0.34 while retaining the narrower shoulder geometry and all existing tests. A local numerical reproduction of the initial-condition formula predicts a maximum liquid-water value of 3.948 g/kg, below the texture headroom limit, while all six existing lower/upper bridge sample values remain above their required minima. This calculation is diagnostic only; exact Rust CI and fresh render evidence are still required. The 6594cd8 CI run is superseded by dc9bf7d before its Linux stages completed.

The corrective source head is [dc9bf7d](https://github.com/zharia/uews_simulation_vivarium/commit/dc9bf7d1ddb15da376ab832e2347cc02470fc33c). Fresh exact-head CI [52557152152](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52557152152) and CodeQL [52557152036](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52557152036) have been queued. MSRV and dependency-policy jobs have passed; Linux and Windows quality jobs and Rust CodeQL analysis remain in progress. No pass is claimed yet.

### Exact-head partial verification — 29 December 2026

The Windows 2025 job for [dc9bf7d](https://github.com/zharia/uews_simulation_vivarium/commit/dc9bf7d1ddb15da376ab832e2347cc02470fc33c) has completed successfully: compilation, Clippy and all tests passed (37 application tests and 43 core tests). The formerly failing `volume_texture_contains_the_initial_solver_condensate_field` test now passes. MSRV and dependency-policy jobs also passed. Linux is still compiling; its Clippy, Bevy smoke render, four-state capture, full tests and benchmarks have not yet completed. Rust CodeQL remains in progress. Do not claim full exact-head CI or visual acceptance yet.

### Linux exact-head progress — 29 December 2026

For source [dc9bf7d](https://github.com/zharia/uews_simulation_vivarium/commit/dc9bf7d1ddb15da376ab832e2347cc02470fc33c), Linux formatting, action-pin validation, smoke-script validation, compilation and Clippy have passed. The Linux Bevy build/smoke/render-evidence step is now running. The Windows suite (37 application + 43 core tests), MSRV and dependency-policy jobs have passed. CodeQL Actions analysis has passed; Rust analysis remains in progress. Four-state captures, Linux tests and benchmark evidence are not yet available.


### Exact-head cloud correction verification — 29 December 2026

For source [dc9bf7d](https://github.com/zharia/uews_simulation_vivarium/commit/dc9bf7d1ddb15da376ab832e2347cc02470fc33c), the Windows 2025 quality job completed successfully: compilation, Clippy and all tests passed (37 application tests and 43 core tests). The formerly failing `volume_texture_contains_the_initial_solver_condensate_field` assertion now passes without changing its ceiling. Rust 1.97.1 MSRV and dependency-policy checks also passed.

Both CodeQL analyses (Actions and Rust) completed successfully in [run 52557152036](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52557152036).

Linux exact-head CI [52557152152](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52557152152) passed formatting, action-pin validation, smoke/runtime-script validation, locked compilation and Clippy. The Linux job remains in `Build, smoke-test and capture M1 scene`; no M1 render artifact, four-state weather artifact, Linux test result or benchmark has been published yet. The exact-head run is still in progress. The cloud-morphology change therefore remains **OPEN / NOT VISUALLY ACCEPTED**. M2 remains ACTIVE / NOT ACCEPTED; M3 remains PENDING.


### Linux smoke-evidence timing correction — 29 December 2026

The Linux job for [dc9bf7d](https://github.com/zharia/uews_simulation_vivarium/commit/dc9bf7d1ddb15da376ab832e2347cc02470fc33c) completed the application build (14m 19s), launched Bevy successfully on Mesa llvmpipe Vulkan, captured a complete 1280×720 island scene and completed the 60-second runtime measurement. The scene classifier passed (sky 0.00944, ocean 0.90521, sand 0.04896, vegetation 0.02174). Runtime telemetry recorded 587,716 KiB maximum RSS and 290.08% average CPU relative to one logical core. These are software-renderer observations, not target-GPU performance measurements.

The step failed only after the observation validator found five normal-speed weather samples (minutes 0, 10, 20, 30 and 40) rather than the required initial plus six subsequent samples. The final sample occurred before the 60-second measurement ended; the 50- and 60-minute samples would have arrived just after that window. The four-state capture step was consequently skipped and no new weather images were uploaded. The trace did establish a natural Fair-to-Unsettled transition and increasing cloud cover.

Correction [d17a2f1](https://github.com/zharia/uews_simulation_vivarium/commit/d17a2f1fda5ccdab54d3b972db68f06460f59f7f) extends the ordinary-launch observation and runtime measurement to 90 seconds, records 90 seconds in the natural-weather evidence JSON, and raises the minimum accepted duration to 89 seconds. The seven-sample requirement and all weather/model thresholds remain unchanged. Fresh exact-head CI [52560963824](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52560963824) and CodeQL [52560963873](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52560963873) are queued. Cloud morphology remains OPEN / NOT ACCEPTED pending the new four-state images.


### Runtime-duration invocation correction — 29 December 2026

Review of the first 90-second evidence-window correction found that the natural-weather report and minimum-duration assertions had been extended, but the actual `measure-runtime.py` invocation in `scripts/capture-window.sh` still requested 60 seconds. This was corrected in [88ee659](https://github.com/zharia/uews_simulation_vivarium/commit/88ee659c78c5257e4fc1344320675f2289f327a1): both the measured interval and recorded wall observation are now 90 seconds, and the smoke gate requires at least 89 seconds and seven weather samples. The intermediate d17a2f1 CI was superseded before completion. Exact-head CI [52561597390](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52561597390) and CodeQL [52561597389](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52561597389) are pending. No acceptance threshold was weakened.


### CodeQL completion for 88ee659 — 29 December 2026

Both Rust and Actions CodeQL analyses passed on source [88ee659](https://github.com/zharia/uews_simulation_vivarium/commit/88ee659c78c5257e4fc1344320675f2289f327a1) in [run 52561597389](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52561597389). The exact-head CI [52561597390](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52561597390) has passed Linux formatting, action-pin and smoke-script validation, compilation and Clippy; the Linux build/smoke/render-capture step remains active. Windows quality passed all 37 application and 43 core tests; MSRV and dependency-policy checks passed. Cloud morphology remains open pending fresh four-state images.


### Second Linux natural-weather evidence attempt — 29 December 2026

For source [88ee659](https://github.com/zharia/uews_simulation_vivarium/commit/88ee659c78c5257e4fc1344320675f2289f327a1), the Linux application built successfully, rendered and captured the complete scene, and completed a 90-second runtime measurement (18 samples, 601,052 KiB maximum RSS, 304.35% average CPU relative to one logical CPU). The weather trace still contained only minutes 0, 10, 20, 30 and 40. This runner's successive ten-minute logical observations arrived approximately 22–27 wall seconds apart; because the measurement begins after the first rendered frame, 90 seconds did not reach the required 50-minute sample. The four-state capture step was skipped and no cloud images were produced.

Correction [cb99a90](https://github.com/zharia/uews_simulation_vivarium/commit/cb99a90e39d87712e227d6bfd5a44ea9bef0b1f3) sets the ordinary unforced weather observation to 165 seconds and raises the smoke timeout to 240 seconds. Weather-preset capture observations remain 90 seconds. The natural-weather JSON records the actual duration; the validator requires at least 164 seconds and retains the seven-sample gate. No weather or morphology thresholds were relaxed. Exact-head CI [52566722101](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52566722101) and CodeQL [52566722200](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52566722200) are running.


### CodeQL completion for the 165-second evidence candidate — 29 December 2026

Both Rust and Actions CodeQL analyses passed on source [cb99a90](https://github.com/zharia/uews_simulation_vivarium/commit/cb99a90e39d87712e227d6bfd5a44ea9bef0b1f3) in [run 52566722200](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52566722200). Exact-head CI [52566722101](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52566722101) has passed Windows tests (37 application, 43 core), MSRV and dependency policy. Linux formatting, action-pin validation and smoke-script validation passed; its Bevy build/smoke/weather-evidence step remains active. No four-state images or Linux test/benchmark evidence are yet available. Cloud morphology remains open pending exact-head visual review.


### Cloud morphology acceptance and exact-head M2 evidence — 29 December 2026

The corrected natural-weather evidence recorder is implemented in `scripts/natural_weather_observation.py` with regression tests in `scripts/test_natural_weather_observation.py`. Exact-head CI validates the five-argument CLI contract and the acceptance rules before running the Bevy application. The 165-second normal-speed observation passed: nine ordered samples through world minute 80, Fair → Unsettled → Wet, cloud cover 0.380 → 0.662, rainfall reaching 16.55 mm/hour, 33 runtime samples, 602,772 KiB maximum RSS and 334.78% CPU relative to one logical core on llvmpipe. The application produced a valid 1280×720 initial scene and post-observation frame. Artifact [18168337572](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52572253219/artifacts/18168337572) contains the image and JSON evidence.

The four-state weather capture and runtime evidence is [artifact 18167339209](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52572253219/artifacts/18167339209). Fair, overcast, rain and storm frames are each 1280×720; each preset ran for 90 seconds with 18 telemetry samples. All six pairwise visual-difference checks passed, with deltas 0.023193–0.126177. Manual native-resolution review accepts the connected three-column cumulus morphology: the central turret is clearly elevated above the two lower connected shoulders, and the prior broad two-lobed shelf defect is resolved. No morphology, bridge or density-headroom threshold was relaxed.

The current exact-head CPU benchmark artifact [18169795598](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52572253219/artifacts/18169795598) records 2,041.208 solver steps/s and 14.11 million cell updates/s for the 24×12×24 cloud grid, plus 4.509 million 16-cell hydrology minutes/s for a 10,000-minute workload (2.218 ms). These are hosted CPU measurements. Runtime CPU/RSS and renderer evidence are from Mesa llvmpipe; they do not establish target-GPU cost, frame pacing or power.

Exact-head CI [52572253219](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52572253219) passed Windows and Linux (37 application + 43 core tests each), MSRV Rust 1.97.1, dependency policy, Linux shader/render capture, four-state evidence, Linux tests and benchmarks. CodeQL [52572253319](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52572253319) passed both Rust and Actions analyses. Spatial wind consumers, local ocean response and projected cloud shadows are now recorded as implemented and exact-head verified.

**M2 remains ACTIVE / NOT ACCEPTED.** The next task is real-device verification of audible distance-delayed one-shot thunder. The remaining exits are that audio check, an integrated application-level normal-speed and accelerated deterministic weather sequence, and target-hardware GPU/frame-pacing/memory/power measurements. Hosted CI has no audio device or physical target GPU. M3 remains PENDING.


### Real-device thunder verification prepared — 29 December 2026

The current M2 task is physical audibility verification. The app now has an opt-in `VIVARIUM_THUNDER_AUDIO_TEST=1` diagnostic: a seeded 2.5 km lightning strike produces a visible flash, then the synthesised four-second thunder source is expected after approximately 7.29 logical seconds. The diagnostic alone runs at 1× world time so the delay is audible in wall time; ordinary launches remain at 60×. The existing edge-trigger test is complemented by a deterministic delayed-event test. Runbook [RB-09](../runbooks/09-verify-thunder-audio.md) and `scripts/test-thunder-audio.sh` provide the real-device procedure. Hosted CI can validate the state and build but cannot verify physical audibility; maintainer listening confirmation remains outstanding.


### Thunder audio diagnostic implemented; physical audibility remains open — 29 December 2026

The application now supports the opt-in `VIVARIUM_THUNDER_AUDIO_TEST=1` diagnostic. It seeds one visible lightning flash at a known 2.5 km observer distance, sets the diagnostic-only world scale to 1×, and derives the delay from 343 m/s (approximately 7.29 seconds). The existing synthesised four-second WAV source is then played on the edge into the 2.4-second audible-thunder interval; the edge-trigger state prevents retriggering. Ordinary launches retain the 60× world-time scale and natural seeded weather.

The real-device procedure is [RB-09](../runbooks/09-verify-thunder-audio.md), invoked with `bash scripts/test-thunder-audio.sh`. It prints the audio-server/device state where available and launches the release application. The expected observation is one audible thunder roll after the visible flash, with no repeat during at least 30 seconds. The diagnostic does not itself prove audibility; a physical desktop/audio-device listening confirmation is still required. Hosted CI explicitly has no audio device.

Exact-head CI [52581228483](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52581228483) and CodeQL [52581228636](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52581228636) passed on [d96e69f](https://github.com/zharia/uews_simulation_vivarium/commit/d96e69faa8c643098c61822bb29b6ed105179814). Windows and Linux each passed 38 application tests and 43 core tests; MSRV Rust 1.97.1, dependency policy, shell syntax validation (including the new real-device script), natural-weather recorder tests, four-state captures and performance record all passed. Both Rust and Actions CodeQL analyses passed.

**M2 remains ACTIVE / NOT ACCEPTED.** The first remaining external gate is real-device thunder audibility. The integrated application-level normal-speed/accelerated sequence and target-hardware GPU/frame-pacing/memory/power measurements remain after it. M3 remains PENDING.


### Integrated lightning-to-thunder evidence — 30 December 2026

Source commits [8e0f413](https://github.com/zharia/uews_simulation_vivarium/commit/8e0f413883967a9b213e932ca650b49af553f532) and [b394762](https://github.com/zharia/uews_simulation_vivarium/commit/b394762e39080763a03b1fa09f6360a9ffefa86e) extend the accelerated production-seed Bevy evidence beyond classifying a thunderstorm from cloud/rain thresholds. The application now records each generated lightning strike and the actual transition into audible thunder, keyed by strike count and logical second. The evidence validator pairs arrivals with strikes and checks that the elapsed logical time is consistent with the distance-derived sound delay (within the one-second simulation-step quantisation). Invalid, missing, unmatched or prematurely arriving thunder fails the integrated trace. The integrated atmospheric event clock is also capped at exactly 86,400 logical seconds in evidence mode, preventing post-day events from contaminating the trace; ordinary application time remains unbounded.

The Python regression suite now covers a valid strike/arrival pair, premature thunder and unmatched arrivals. These changes are committed to `main`; no branches or pull requests were created. Exact-head CI [52628534734](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52628534734) and CodeQL [52628534712](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52628534712) are queued. On the immediately preceding source candidate [a42a89a](https://github.com/zharia/uews_simulation_vivarium/commit/a42a89a5727f4dc3c1e91e237239d51e9b93df6a), MSRV, Windows quality, dependency policy, Linux formatting, script validation, compilation and Clippy passed; CodeQL passed both analyses. Its Linux M1 application smoke/render step was still active when superseded, so no new exact-head render or integrated weather pass is claimed.

**M2 remains ACTIVE / NOT ACCEPTED.** The integrated application trace, virtual-ALSA playback check, physical-device thunder audibility and target-hardware GPU frame-pacing/cost/memory/power gates remain open pending evidence. Hosted CI cannot establish physical audibility or target-GPU performance. M3 remains PENDING.


### Evidence-validator CI correction — 30 December 2026

Exact-head CI [52628534734](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52628534734) exposed a missing `validate_physical_ranges` definition in the Python evidence recorder: the call sites and regression cases existed, but the function itself was absent. The failure occurred in the script/regression-validation step, before compilation, rendering or the integrated weather sequence. The validator definition has now been restored in [32b83dc](https://github.com/zharia/uews_simulation_vivarium/commit/32b83dca7b8e7fd9d52ea02b315f906969d60247). It checks known regimes, finite atmospheric values, bounded humidity/cloud fractions and non-negative rainfall. The latest exact-head CI [52628869907](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52628869907) and CodeQL [52628869867](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52628869867) are pending; no pass is claimed until the regression step and downstream gates complete.

### Integrated production-seed evidence and clearing-gate correction — 30 December 2026

Exact-head CI [52628869907](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52628869907) completed successfully across Linux and Windows quality, MSRV, dependency policy, both CodeQL analyses, renderer captures, workspace tests, virtual-ALSA playback, the accelerated application sequence and hosted CPU benchmarks. The normal-speed production-seed observation recorded 11 ordered samples through world minute 100 (Fair → Unsettled → Wet), with cloud cover reaching 0.7485. The four 1280×720 fair/overcast/rain/storm captures passed all six pairwise visual-distinction checks and were manually inspected; the connected central-rise/shoulder morphology remains consistent with the previously accepted shape. Virtual ALSA confirmed one thunder playback event at logical second 8 without retriggering.

The integrated Bevy application trace contains exactly 1,441 minute samples (0–1440), all four required weather regimes, first shower at minute 8, heavy rain at minute 67, first thunderstorm at minute 92, and 375 lightning strikes paired with 375 distance-delayed thunder arrivals. Artifact [18190264706](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52628869907/artifacts/18190264706) retains the trace and application log. Hosted CPU benchmark [18192586053](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52628869907/artifacts/18192586053) measured 2,696.23 cloud solver steps/s on the 24×12×24 grid and 5.214 million hydrology minutes/s (1.918 ms for 10,000 minutes). These are hosted CPU measurements, not target-GPU or power evidence.

A manual audit of the accepted trace found a false-positive in the sequence validator: it treated a return to the Fair regime as clearing even while rainfall remained around 3.5 mm/hour. The trace had no sustained post-storm dry interval. This is now treated as an acceptance defect, not a pass. Source [602dcac](https://github.com/zharia/uews_simulation_vivarium/commit/602dcac89fb07276190b4584394fd106393dad67) raises the light-shower cloud threshold from 0.42 to 0.44 so a thinning post-convective cloud field can stop generating persistent drizzle. Validator [59ecffa](https://github.com/zharia/uews_simulation_vivarium/commit/59ecffa7a398022bd7db3c73afe1ef2edf499d2b) now requires at least 60 consecutive post-thunderstorm minutes with rainfall ≤0.15 mm/hour, cloud cover ≤0.44 and Fair or TradeWind conditions. Regression [9752321](https://github.com/zharia/uews_simulation_vivarium/commit/9752321cea7dfbf58fe63a03dcb9c633c511013c) proves that a Fair label with persistent drizzle is rejected.

Exact-head CI for the correction is pending; no clearing pass is claimed until the new production-seed application trace meets the strengthened gate. M2 remains ACTIVE / NOT ACCEPTED. The remaining external exits are real-device thunder audibility and target-GPU frame pacing, GPU cost, memory and idle/active power. M3 remains PENDING.

### Integrated-day regime correction — 30 December 2026

The exact-head integrated application run rejected the first post-storm clearing correction because the production-seed application trace contained no `TradeWind` regime. Inspection found the classifier required wind magnitude above 0.62 although the ordinary prevailing breeze settles near 0.48. The classifier threshold is now 0.50, preserving a distinction between the ordinary breeze and stronger trade-wind episodes while allowing the production-seed day to express the regime. Source commit: [8fc0baa](https://github.com/zharia/uews_simulation_vivarium/commit/8fc0baa7c3fa1e47ed9fce0dccda7152f0174141). Exact-head CI [52645827342](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52645827342) and CodeQL [52645827277](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52645827277) are pending; no integrated-day pass is claimed. M2 remains ACTIVE and M3 PENDING. Physical-device thunder audibility and target-GPU profiling remain hardware acceptance gates.

### Regime-boundary correction and exact-head verification — 30 December 2026

Exact-head CI [52645827342](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52645827342) showed that lowering the TradeWind wind-speed threshold to 0.50 exposed an adjacent classifier defect: marginal cloud decks previously labelled Unsettled could be relabelled TradeWind. Windows compilation and Clippy passed, but one core regime-history assertion failed; Linux was cancelled by fail-fast. Both CodeQL analyses passed in [52645827277](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52645827277).

The classifier now keeps cloud cover above 0.42 in Unsettled and only permits TradeWind below that clearer-sky boundary, while retaining the 0.50 wind-speed threshold. This preserves the distinction between unsettled cloud conditions and genuinely clearer trade-wind episodes. Source commit [e63d7a9](https://github.com/zharia/uews_simulation_vivarium/commit/e63d7a9f6c77e6c461c1e6228f27d9b10aa6103c).

Exact-head CI [52649696702](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52649696702) and CodeQL [52649696698](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52649696698) are queued. The new integrated production-seed trace must still demonstrate all required regimes and the 60-minute post-storm clear/dry interval. No M2 acceptance is claimed. Physical-device thunder audibility and target-GPU frame pacing, memory and idle/active power remain mandatory M2 hardware gates; M3 remains pending.

### 2026-12-30 — Regime classifier regression correction

Exact-head Windows verification of `e63d7a9` passed compilation and Clippy but exposed a deterministic daily-replay regression: the 43-test core suite had one failure because the classifier labelled every clear interval as trade wind, leaving no fair interval. The classifier now requires both cloud cover below 0.36 and wind magnitude above 0.50 for `TradeWind`; cloud cover above 0.42 remains `Unsettled`, and intermediate conditions are `Fair`. This preserves the marginal-cloud distinction while giving fair and trade-wind regimes separate meteorological envelopes. New source commit: `8023b2729c908a9bafb22697bed051432ddec392`. Exact-head CI is required before treating the correction as verified. M2 remains active; physical-device thunder audibility and target-GPU profiling remain explicit acceptance gates, and M3 remains blocked.

### 2026-12-30 — Trade-wind eligibility refinement

Exact-head verification of `8023b27` confirmed the fair/unsettled/wet regimes and passed Windows compilation and Clippy, but the production-seed replay still did not enter `TradeWind`; all 43 core tests ran and one deterministic daily-regime assertion failed. The over-restrictive additional cloud-cover `<0.36` condition is removed. The classifier retains the decisive `cloud_cover >0.42` Unsettled boundary, then recognises TradeWind when wind magnitude exceeds `0.45` in the remaining clearer interval. This keeps marginal cloud decks out of TradeWind while allowing the model's prevailing breeze (approximately 0.48) to register. Source commit: `9e9ee812e7c1f4d4f8f5546d63fc91fdac399929`. Exact-head CI and CodeQL are required; no pass is claimed. M2 remains active and M3 remains blocked pending all acceptance gates.


### 2026-12-30 — Diurnal wind dynamics correction

Exact-head CI [52652653544](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52652653544) failed on both Linux and Windows in `unforced_tropical_day_replays_fair_wet_trade_wind_and_natural_thunderstorms`: the observed regime-presence vector was `[false, true, true, true]`, so Fair never occurred. Compilation, Clippy, renderer captures and CodeQL passed; the integrated-day and later stages were skipped. Source inspection identified the cause: wind relaxed towards a nearly constant 0.48 while TradeWind classification began above 0.45, making Fair dynamically unreachable during clearer conditions. Commit [dbf5e47](https://github.com/zharia/uews_simulation_vivarium/commit/dbf5e47528c009318ea98a9b4a5b72ab91117cfb) replaces the constant target with a solar-driven 0.32–0.56 prevailing-wind envelope, strengthens crosswind damping, and adds a full-day regression requiring both sub-0.45 nocturnal flow and above-0.50 daytime flow. The acceptance test remains intact. Exact-head CI is required; no pass is claimed. M2 remains ACTIVE and M3 PENDING.


### 2026-12-30 — Cloud dynamics and cloud-attached rainfall correction

Visual review exposed three real implementation defects, now corrected in source on `main`:
- The cloud initial condition explicitly composed three Gaussian lower columns, a central elevated turret and two connecting shoulders at fixed coordinates. Commit [2023f65](https://github.com/zharia/uews_simulation_vivarium/commit/2023f659fcdd3faa6d5f4f655f5448dab4f1221e) replaces that composition with a spatially perturbed moist boundary layer and buoyant updraft potential. Tests now check localisation, vertical concentration and actual solver evolution, not the old authored silhouette.
- The shader's billow noise depended only on world position. Commit [905301b](https://github.com/zharia/uews_simulation_vivarium/commit/905301b818b68cb32198dfac6a24169af61c8896) adds elapsed time and shared-wind advection/deformation between fixed solver updates.
- Rain particles previously cycled from a fixed `RAIN_TOP = 14.5` regardless of cloud position. Commit [c64f78e](https://github.com/zharia/uews_simulation_vivarium/commit/c64f78ec4f9720170aee40c7ac60a16cce4fcbac) maps rain particles into the cloud domain and derives each visible streak's starting height from the local lowest condensate-bearing or active-fallout layer. Clear columns cannot emit rain. Commit [0f8139c](https://github.com/zharia/uews_simulation_vivarium/commit/0f8139ca2ec857191ea7955c8476b258a4928d2e) removes the obsolete tests that required the former fixed silhouette.

Exact-head CI [52666046722](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52666046722) is in progress. No pass is claimed. The previous cloud morphology acceptance is superseded: new normal/overcast/rain/storm captures must be inspected for organic solver-driven development, visible movement, and precipitation visibly descending from cloud base. M2 remains ACTIVE / NOT ACCEPTED; M3 remains PENDING.

### 2026-12-30 — Temporal cloud evidence and test correction

Added a normal-runtime cloud morphology check to `scripts/capture-window.sh`: compare edge maps from the same 1280×300 upper-sky crop at startup and after a 165-second ordinary weather observation; require a non-trivial mean difference and record it in `vivarium-natural-weather-observation.json`. This rejects a completely static silhouette but is not sufficient to establish physical plausibility; frame inspection remains mandatory. The Linux job in [52672455674](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52672455674) passed compile and Clippy and reached the M1 runtime capture, but Windows failed 1/40 tests: a cloud-shadow test required `shadow[0] < peak`, an arbitrary corner assumption incompatible with spatially irregular cloud seeding. The test now asserts spatial non-uniformity using the field minimum and peak, retaining the sparse-shadow bound. Correction [10a1045](https://github.com/zharia/uews_simulation_vivarium/commit/10a1045b37de4f6a64855e3ffadad2983fcf87a8). Exact-head CI [52672912669](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52672912669) is running. At this point no runtime capture or visual acceptance is confirmed; four-state rendering, complete tests, integrated-day replay, and performance measurements remain open. M2 remains ACTIVE / NOT ACCEPTED; M3 remains PENDING.


## CI runtime build duplication correction — 30 December 2026

The Linux CI job previously invoked `cargo build --locked --package vivarium` independently in the smoke, four-state capture and integrated-day scripts. This duplicated orchestration and could trigger repeated Cargo fingerprint checks for the same debug executable.

Corrected the workflow to perform one explicit application build, then set `VIVARIUM_SKIP_BUILD=1` for the job. The three runtime scripts now reuse the existing `target/debug/vivarium` in that mode and fail immediately if it is missing. When run locally without that variable, each script retains its standalone build behaviour. The all-target test harness and release-profile benchmark remain distinct builds.

Changes on `main`:
- `smoke-launch.sh`: [773d4fa](https://github.com/zharia/uews_simulation_vivarium/commit/773d4fa54cf58ba4093846ec8f9f110b7d71102a)
- `capture-weather-states.sh`: [433d416](https://github.com/zharia/uews_simulation_vivarium/commit/433d416adb1f1f406bbd4cba5171c1eaaff3e6ca)
- `test-integrated-weather-sequence.sh`: [ba0ff29](https://github.com/zharia/uews_simulation_vivarium/commit/ba0ff298b5053f0333bdf95aaf6c0a176d228989)
- CI workflow: [9de443a](https://github.com/zharia/uews_simulation_vivarium/commit/9de443a80c660d13d3b3ff044e90570d9ca52efe)

This removes repeated application build invocations from the Linux runtime-capture path. It does not claim that the test harness or release benchmark can reuse the debug executable. Exact-head CI validation remains outstanding at the time of this record.


### Natural weather cycle regression found and corrected — 30 December 2026

The run [52674490593](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52674490593) verified the one-build runtime path: the single application build, smoke capture and four-state weather captures all passed. It then failed in the same deterministic tropical-day test on Linux and Windows. The observed regimes were `[false, true, true, true]`: Fair was absent. The integrated 24-hour step and later dependent checks were consequently skipped.

Corrected post-convective humidity recovery in `TropicalEnvironment::advance_minute` by strengthening rain-cooled downdraft/outflow drying from `0.000012` to `0.000020` per mm/h. This restores a natural clearing path rather than weakening or skipping the acceptance test. The test still requires the production-seed day to include Fair, TradeWind, Unsettled and Wet, to return to Fair after Wet, and to produce storm conditions, lightning, audible thunder, rainfall and runoff. Code change: [11984c0](https://github.com/zharia/uews_simulation_vivarium/commit/11984c016dd5c5a2cf62dcb2d38be22414117e50).

A deterministic model replay using the production seed and updated coefficient reaches all four regimes and returns to Fair after Wet. **The correction is not yet CI-verified**: the preceding run tests the pre-fix commit, and no run for `11984c0` has yet been observed. M2 remains ACTIVE / NOT ACCEPTED; full Linux/Windows test success and the integrated 24-hour sequence remain outstanding.


### Final runtime-script audit: virtual audio build reuse — 30 December 2026

The first CI build-deduplication pass missed an unconditional `cargo build` in `scripts/test-thunder-audio-virtual.sh`. Since this script is executed in the same Linux runtime job, that invocation would rebuild/check the debug application after the shared build. This was corrected on `main` in [194d53f](https://github.com/zharia/uews_simulation_vivarium/commit/194d53f0d1ad356d8ec2b4868dc9cabbbadc1ec1): standalone mode retains its build, while CI's existing `VIVARIUM_SKIP_BUILD=1` setting requires and reuses the prebuilt `target/debug/vivarium`.

The preceding run [52679619500](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52679619500) passed Linux compilation, Clippy, the one explicit debug build, smoke capture, four-state weather captures and the complete Rust workspace test suite. It was superseded before the virtual-audio and integrated-day steps completed. The authoritative exact-head run [52683870173](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52683870173) must pass all Linux runtime stages to close the CI correction. Do not infer virtual-audio, integrated-day or benchmark success from the superseded run. M2 remains ACTIVE / NOT ACCEPTED; physical-device thunder audibility and target-hardware GPU profiling remain separate outstanding gates.


**Verification update — 30 December 2026:** CodeQL [52683869909](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52683869909) passed both Rust and Actions analyses. Exact-head CI [52683870173](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52683870173) has passed Windows compilation, Clippy and tests; MSRV; dependency policy; and Linux formatting, runtime-script validation, compilation and Clippy. The one explicit shared debug application build is still in progress. The new four-script runtime path, including the virtual-ALSA no-rebuild branch, is not yet CI-verified. Do not close this item until Linux smoke, four-state captures, workspace tests, virtual audio, integrated-day sequence and benchmark complete.

**Runtime verification update — 30 December 2026:** On exact-head CI [52683870173](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52683870173), the shared debug executable build passed once; M1 smoke/capture passed; fair/overcast/rain/storm render captures and evidence upload passed; the complete Rust test suite passed; and thunder playback through virtual ALSA passed. The integrated 24-hour Bevy weather sequence is currently running. Integrated evidence upload and the cloud-solver/surface-hydrology benchmark are not yet complete. The acceptance gate remains open pending those final steps.


### Final verification — CI build reuse and natural weather recovery — 30 December 2026

**The corrective work requested in this execution record is complete and verified.** All changes are on `main`; no branches or pull requests were created. Final source head: [194d53f](https://github.com/zharia/uews_simulation_vivarium/commit/194d53f0d1ad356d8ec2b4868dc9cabbbadc1ec1).

Exact-head [CI 52683870173](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52683870173) completed successfully: Linux and Windows quality/test jobs; MSRV; dependency policy; formatting; script validation; Clippy; exactly one shared debug application build; M1 smoke and normal-speed observation; all four weather-state renders and evidence; full workspace test suite; virtual-ALSA thunder playback; integrated 24-hour Bevy sequence; cloud solver and surface hydrology benchmark; all evidence uploads. [CodeQL 52683869909](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52683869909) passed both Rust and Actions analyses.

The integrated trace is production-seeded and uses no weather presets. It contains 1,440 world minutes / 1,441 samples, all four weather regimes, Fair after Wet, a 60-minute clearing interval, 268 lightning events and 268 corresponding thunder arrivals. The benchmark artifact records cloud solver: 24×12×24 grid, 360 steps / 3,600 simulated seconds, 132.953 ms, 2,707.731 steps/s and 18.72M cell updates/s; hydrology: 16 cells over 10,000 minutes, 1.937 ms and 5.16M cell-minutes/s.

Artifacts from the final run: [M1 render and natural observation](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52683870173/artifacts/18214460815), [four-state validation](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52683870173/artifacts/18213234037), [integrated 24-hour sequence](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52683870173/artifacts/18213963223), [weather performance](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52683870173/artifacts/18214676743).

This closes the build-duplication and seeded natural-weather-recovery corrections. **It does not accept M2 as a whole.** Physical-device thunder audibility and target-hardware GPU frame pacing, GPU cost, memory and idle/active power remain open M2 exit criteria. Hosted llvmpipe rendering and virtual ALSA playback are not substitutes for those measurements.


### Visual fidelity refinement from maintainer review — 30 December 2026

The latest visual review identified two M2 presentation requirements that must be treated as acceptance criteria, not optional polish:

1. **Rainbow optics:** the current rainbow reads too clearly and too sharply as a defined object. The target is a rare, geometrically conditioned atmospheric arc with feathered boundaries, continuous spectral blending, restrained saturation/contrast and attenuation into the surrounding sky. Hard discrete bands, uniform opacity and neon-like colour are rejected.
2. **Cloud-field evolution:** visible cloud cover must evolve as a spatial field, not merely as a moving shader texture or a globally changing opacity. Review must show coherent wind advection, buoyant growth, deformation, turbulent mixing, edge softening/diffusion, evaporation, fragmentation and dissipation over time. Large-scale cloud masses should retain continuity while their smaller structures change naturally.

These are refinements within the existing M2 weather and visual-fidelity scope; they do not authorise a higher-resolution atmospheric model, full CFD, resolved cloud microphysics or a new weather subsystem. The existing warm-cloud approximation remains the authoritative source for cloud shape. Shader detail remains subordinate presentation. Exact-head captures must be inspected at normal speed and across calm, overcast, rain, storm and clearing conditions. Automated temporal-difference checks are necessary guards, not visual acceptance. No acceptance is claimed by this documentation update alone.


### Cloud mixing and rainbow softening implementation — 30 December 2026

The source refinement is now committed directly to `main`:
- [9102777](https://github.com/zharia/uews_simulation_vivarium/commit/9102777a8d044fcbc959653e27e4c9c674924c54) adds a bounded, conservative six-neighbour sub-grid mixing step for vapour, liquid condensate, temperature and momentum. Horizontal boundaries are periodic and vertical boundaries are no-flux. A regression test checks that a local condensate peak spreads to its neighbour while total vapour and liquid remain conserved.
- [0cd8f2d](https://github.com/zharia/uews_simulation_vivarium/commit/0cd8f2d48ed80b16b215d45c9c48b630e36c35ab) replaces the seven discrete constant-alpha rainbow strips with a continuous radial spectral gradient, feathered inner/outer and arc-end boundaries, subdued spectral colours and lower material contribution.
- [0681284](https://github.com/zharia/uews_simulation_vivarium/commit/0681284e7c372107ed7526b88c416dec4054086a) updates geometry regression coverage for the denser rainbow mesh and its transparency profile.

Exact-head CI and CodeQL for the current source head are queued. No source correctness or visual acceptance is claimed until they complete and the fresh captures are inspected. In particular, the mixing approximation is not resolved turbulence; the existing bounded warm-cloud model and M2 exclusions remain unchanged.
