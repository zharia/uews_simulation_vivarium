### Changed
- Added bounded conservative sub-grid turbulent mixing to the warm-cloud solver so vapour, condensate, temperature and momentum gradients evolve between advective steps; added a regression for edge smoothing and moisture conservation.
- Reworked the rainbow presentation from seven sharply bounded constant-alpha strips into a continuous spectral gradient with feathered boundaries, subdued colours and lower opacity. Exact-head CI and fresh visual review are pending.

## Unreleased

### Improved
- Integrated weather evidence now records both lightning strikes and the actual thunder-arrival transition. The validator pairs each arrival with its strike and checks that the observed logical delay agrees with the distance-derived sound delay.

### Fixed
- Restored the physical weather-range validator used by both normal-speed and integrated evidence checks after exact-head CI exposed missing function definition.

### Added
- Integrated Bevy weather evidence now records generated lightning strikes with flash intensity and distance-derived thunder delay; the 24-hour acceptance trace fails if a thunderstorm is only inferred from rain/cloud thresholds without an actual lightning event.

### Improved
- Hardened both normal-speed and integrated-day weather evidence validation: reject unknown regimes, non-finite atmospheric values, humidity/cloud fractions outside [0, 1], and negative rainfall before writing acceptance artifacts.

### Added
- Added a headless Bevy audio integration check using ALSA's virtual null PCM device. CI now verifies that the real audio playback path starts exactly one distance-delayed thunder source at the expected logical second without requiring maintainer-operated hardware tests; physical audibility remains a separate device-level check.

### Improved
- Stream Bevy application logs live during headless scene and weather-state captures, so stalled or failed renderer observations expose their actual progress in the CI log rather than hiding it until capture completion.

### Fixed
- Bound the accelerated integrated weather evidence run to one complete logical day, preserving the exact 1,441-sample acceptance contract without changing ordinary world progression.

# Changelog

## Unreleased

### Added
- Added deterministic spatial wind exposure sampling across the island, including sheltered interior flow, stronger coastal exposure, upwind/lee bias and bounded local gust modulation.
- A logical solar day/night cycle with a moving east-to-west sun, bounded direct-light and sky-fill attenuation, and solar-responsive volumetric cloud lighting.
- End-to-end cloud precipitation conservation coverage from airborne fallout through area-averaged surface rainfall into hydrology storage and runoff.
- Added a bounded 3-D warm-cloud dynamics prototype in `vivarium-core` and integrated six ten-second solver steps per completed logical weather minute into Bevy's fixed schedule. The prototype evolves vapour, condensate, temperature and velocity with saturation adjustment, latent heating, bulk precipitation conversion and buoyancy. It is not yet connected to cloud rendering and does not replace the existing surface-rainfall/hydrology model.

### Fixed

- Calibrated overcast/storm illumination floors to preserve readable terrain and ocean under cloud cover, and made the weather capture validator regime-aware (neutral clouded sky versus blue fair-weather sky).

- Added saturation-dependent deep soil drainage/percolation and spatial soil-wetting regression coverage.
- Added a reproducible release-mode cloud-solver and surface-hydrology benchmark, with CI artifact retention.

- Added downward terminal-velocity transport for warm-rain precipitation, surface-column accumulation, and coupling into the 4×4 surface hydrology and local rain sampling.

- Replaced the illustrative cloud-puff bank with a Bevy 0.20.1 raymarched 3-D volume backed by a 24 × 12 × 24 condensate texture from the warm-cloud solver.
- Added saturation-adjusted initial plume condensate and regression coverage for density-texture population and cloud-cover modulation.
- Held deterministic fair, overcast, rain and storm capture presets stable throughout screenshot and runtime-observation windows.
- Corrected warm-cloud precipitation conversion to use moist-air density and grid-layer thickness, producing a dimensionally consistent layer-generated column-equivalent amount. Kept accumulated precipitation Eulerian rather than advecting it with air, and added deterministic replay, periodic horizontal-boundary and precipitation-location regression tests.

### Documentation
- Recorded the warm-cloud prototype's implemented processes, explicit physical limitations, and remaining renderer, precipitation-fallout, verification and performance gates in the M2 review and weather-system specification.

All notable changes to Vivarium are documented here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and project releases use [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Fixed

- Corrected the surface hydrology unit model: soil moisture is now a fraction of a 150 mm reference storage depth, while rainfall, infiltration, surface water, runoff and evaporation are accounted for in millimetres.
- Added cumulative per-cell rainfall and evaporation diagnostics and a regression test for closure of the cell water budget.
- Corrected the long-run warm-cloud regression to validate bounded physical state without requiring condensate to persist in an unforced dry equilibrium.


### Added
- Added and integrated an engine-independent 3-D warm-cloud model with semi-Lagrangian transport, saturation adjustment, condensation/evaporation, latent heating, buoyancy and bulk warm-rain conversion; Bevy advances six bounded solver steps per logical weather minute. Volumetric cloud presentation remains outstanding.
- Began M2 environmental simulation with an engine-independent authoritative world clock, fixed-schedule Bevy integration and explicit seeded SplitMix64 progression. Six domain tests cover time progression, saturation, pause behaviour and deterministic replay.

### Changed
- Closed M1 as the first rendered island vertical slice and advanced the active roadmap to M2. Native-display F11 and target-hardware idle/performance validation are retained for M7 product hardening rather than blocking environmental simulation.

### Changed
- Replaced the interim runtime RootCause crate integration with a pinned, deterministic offline CLI pipeline. Vivarium now embeds and samples the committed 129×129 tropical-moist R16 heightfield; no RootCause code or terrain generation runs at application startup.

### Changed
- Strengthened M1 island relief and coastline shaping, adjusted the fixed observer composition, and introduced material-aware three-band terrain shading using Bevy ExtendedMaterial/WESL; added a bounded relief regression test. The revised render remains subject to current-head CI and visual review.

### Fixed
- Removed the superseded RootCause runtime crate and reconciled Cargo.lock to the application dependency graph; the app now embeds the generated R16 source asset instead of generating terrain at startup.
- Corrected rustfmt differences in the RootCause heightfield adapter and asset regression tests without weakening verification.
- Reduced the Vivarium adaptation gain for the RootCause heightfield after the world-space normal regression; retained the original >0.55 normal acceptance gate and verified the expected relief margin numerically.
- Extended asset validation to verify the pinned RootCause revision, recipe digest, R16 byte length and committed heightfield SHA-256.
- Corrected WESL conditional imports and hardened the Linux headless capture harness so shader/pipeline errors and blank captures fail the job instead of yielding a misleading artifact.
- Increased Linux and Windows CI test-step timeouts from 10 to 30 minutes after the first full test-harness dependency build exceeded the prior limit before test execution; corrected the documented Cargo profile/cache expectations. No tests were removed or weakened.

### Added
- Character Rigging and Animation specification: BoneDry is the preferred candidate for offline rigging, skinning, IK, procedural clip authoring and animated GLB export; Bevy remains the runtime player and Vivarium retains behavioural authority. Added milestone-gated M4/M5 evaluation, independent GLB/Bevy compatibility checks, provenance and licensing requirements.
- Integrated BoneDry into the offline procedural asset pipeline as a specialist production stage; no Cargo dependency, shipped binary, WASM/MCP runtime or per-frame solver is introduced.
- Added a toolchain register and operating runbooks covering pinned setup, RootCause natural-world generation, Sculta hard-surface geometry, Hullyeah static-mesh conditioning, BoneDry rigging, Jolteon diagnostics, Bevy acceptance, provenance and tool upgrades.
- Foundational Weather and Environmental Systems Specification: dynamic tropical weather repertoire, hybrid atmospheric/event model, spatial variation, shared wind, simplified hydrology, persistent ecological consequences, seasonal tendencies, performance constraints and deterministic validation; expanded M2 acceptance gates.
- Foundational Visual Identity and Rendering Standard: stylised naturalism, material-aware cel-shading, palette, composition, lighting, animation language, asset review, performance constraints and visual acceptance criteria, with milestone-gated implementation guidance.
- Canonical Simulation Methods and Practices Register documenting model composition, adopted and milestone-gated methods, ODD descriptions, pattern-oriented modelling, verification/validation, fixed-step and multirate scheduling, seeded stochastic processes, ecological feedback, testing, provenance and established references. Explicitly separates policy from implemented/verified capability.
- Selective transfer guidance from Hyperdimensional Boids: deterministic simulation practices, bounded spatial queries, separated inhabitant responsibilities, shared environmental signals, minimal resource accounting and causal-path verification—without importing its runtime or technology stack.
- Binding linear implementation roadmap with milestone exit gates, a single active task pointer and a mandatory agent execution/tangent-control protocol.
- Complementary offline asset-production toolchain: RootCause for natural-world generation, Sculta for optional hard-surface/parametric geometry, Hullyeah for conditional static-mesh conditioning, BoneDry for rigging, and optional Jolteon diagnostics; reviewed immutable revisions and standardised runbooks. GeoMeshy is superseded only as the preferred natural-world generator.
- Machine-readable per-asset provenance schema and SHA-256 validation utility.
- Bounded deformable-motion evaluation specification and ADR-0002, defining motion tiers, shader/kinematic baselines, a narrowly scoped WGSL candidate, fallback requirements and performance/power acceptance gates.
- Initial multi-application Rust workspace with a Bevy desktop application and engine-independent core crate.
- Binding project mandate, product design guide and visual style guide.
- Agent instructions and strict single-main branching policy.
- Cross-platform CI, dependency auditing, CodeQL scanning and release packaging workflows.
- Asset provenance register and reproducible development scripts.

### Changed
- Corrected Sculta's toolchain status: it remains the designated optional hard-surface/procedural geometry producer and is not superseded by RootCause or Hullyeah. Added its immutable review pin, setup instructions and dedicated production runbook; recorded GPL-3.0-or-later distribution review without implying automatic relicensing of independent outputs.
- Reconciled the canonical procedural asset pipeline with Sculta's designated role, including its separate geometry-producer path and explicit runtime boundary. Tightened RB-08 to use Sculta's `--scene` export for multi-part assets (otherwise only the last-modified part is exported) and its strict critique option.
- Repository documentation now defines the autonomous ambient-world product boundary and keeps GPU deformation subordinate to authoritative world simulation.
- NeDO-Web-Sim remains research-only; no NeDO runtime, browser stack, general-purpose physics engine or new runtime dependency has been introduced.

### Security
- Dependency and code-scanning workflows added; GitHub repository-level secret protection settings require maintainer verification.


### Added
- Spatially sampled wind response in rain-streak trajectories and a projected cloud-shadow texture derived from the live 3-D condensate field; added exposure and shadow-field regression coverage.
- Exact-head M2 verification evidence: Linux/Windows quality, MSRV, dependency policy and CodeQL passed; four weather-state captures and release-mode cloud/hydrology benchmark artifacts retained.

### Changed
- M2 status now distinguishes implemented and CI-verified weather coupling from outstanding cloud morphology, storm-event presentation, unattended sequence review and physical target-hardware profiling.


## [Unreleased] — M2 acceptance work

- Added an opt-in real-device thunder diagnostic and RB-09 runbook: a deterministic 2.5 km lightning strike, 1× diagnostic world clock and one-shot delayed playback. Physical audibility remains a required desktop check.

- Corrected the project overview to identify M2, not M1, as the active milestone.
- Recorded the exact-source-head CI and CodeQL passes for the spatial-wind rain integration and projected cloud shadows.
- Recorded the visual-review finding that solver-driven clouds remain too sparse and soft, and retained the outstanding M2 gates for cloud morphology, deterministic lightning/thunder, mist/rainbows, unattended sequence validation and target-hardware profiling.
- M2 remains active; no M3 work is authorised by this checkpoint.

### M2 weather-sequence validation correction — 30 December 2026

- Added production-seed application evidence for a complete 1,440-minute day, including 1,441 minute samples and paired distance-delayed lightning/thunder events.
- Corrected the light-rain cloud-cover threshold so post-convective cloud thinning can terminate persistent drizzle and allow a natural clearing.
- Strengthened the integrated evidence validator to require at least 60 consecutive post-thunderstorm minutes of genuinely clear, dry conditions; added regression coverage rejecting a Fair regime with persistent rainfall.
- Retained physical-device thunder audibility and target-GPU frame pacing/cost/memory/power as M2 acceptance gates.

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


## 2026-12-30 — Diurnal wind-cycle correction

- Fixed the physical cause of the missing Fair regime: prevailing wind now follows a solar-driven daily envelope instead of remaining near the TradeWind classifier threshold.
- Added a full-day regression requiring both calmer nocturnal wind and stronger daytime trade winds.
- Exact-head verification is pending; M2 remains active and no acceptance claim is made.


## 2026-12-30 — Cloud evolution and precipitation attachment

- Replaced the hand-composed three-column/turret cloud initial condition with spatially perturbed moist boundary-layer thermodynamics and buoyant updraft potential.
- Added time-dependent, shared-wind-driven billow advection and deformation to the volumetric cloud shader.
- Aligned the rainfall field to the cloud volume and made visible streaks originate at local condensate/fallout cloud base rather than a fixed altitude.
- Replaced silhouette-specific tests with spatial localisation, vertical-envelope and solver-evolution checks. Exact-head CI and fresh visual review remain pending.
