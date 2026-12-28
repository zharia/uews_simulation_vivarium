# M1 coastal-shallows review

**Status:** Candidate implementation; visual acceptance pending  
**Implementation:** [0585ce0](https://github.com/zharia/uews_simulation_vivarium/commit/0585ce0d2517a8e0d3f03d9748a1e3d941b57444)  
**Milestone:** M1 — First rendered tropical-island vertical slice

## Purpose

Improve the transition between the approved sandy shoreline and the open tropical ocean. The previous scene placed a single deep-ocean plane directly beneath the beach. The landform itself was coherent, but the water offered no intermediate shallow-water cue.

## Implemented treatment

A dedicated annular mesh follows the island's existing irregular coastline profile. It is not a perfect circle and does not introduce another terrain generator.

| Property | Value |
|---|---:|
| Angular segments | 256 |
| Radial intervals | 12 |
| Inner radius | 1.00 × coastline profile |
| Outer radius | 1.22 × coastline profile |
| Local surface height | −0.526 m |
| World-space offset above ocean | 0.004 m |
| Generation | Once at application startup |
| Per-frame CPU work | None |

The vertex-colour gradient moves from lagoon turquoise at the beach to the existing open-ocean blue-green at the shelf's outer edge. The shelf shares the island's transform and shoreline radius function, so its inner contour remains coupled to the actual landform rather than to a separately approximated circle.

## Geometry and rendering constraints

- The approved observer camera and island footprint are unchanged.
- The RootCause R16 heightfield, source revision, provenance and terrain adaptation are unchanged.
- The beach waterline and open-ocean datum remain unchanged.
- The small vertical offset prevents the shelf and ocean plane from being coplanar.
- The shelf is opaque and uses a restrained rough material; no transparency sorting or particle effects are introduced.
- The mesh is static. It is not a wave simulation, weather system or early implementation of M2.

## Regression coverage

The application test module now verifies:

1. Expected mesh vertex count and matching position/colour attribute lengths.
2. Finite positions and colours, with fully opaque vertex colours.
3. A turquoise-to-blue colour progression from inner to outer edge.
4. Inner-edge conformity to the island's irregular coastline function.
5. A world-space surface offset of exactly 0.004 m above the ocean plane.

## Visual acceptance checklist

- [ ] The shelf reads as shallow coastal water at the approved 1280×720 observer composition.
- [ ] The turquoise gradient is visible but restrained; it does not become a bright outline.
- [ ] The outer boundary blends into the open ocean without reading as a detached annulus.
- [ ] The beach remains continuous and the shoreline does not exhibit gaps, z-fighting or intersections.
- [ ] The shelf does not compete with the green upland or consume the ocean's negative space.
- [ ] A direct side-by-side comparison confirms a net improvement over the previous render.

## Verification status

The source implementation and two regression tests are committed. Exact-head CI, fresh capture and native-resolution visual inspection are required before acceptance. The previous llvmpipe measurements are not a performance comparison for this change. Because the shelf is generated once and has no update system, its expected incremental runtime CPU cost is zero; GPU geometry cost is small but still requires observation on the rendered build.

**Decision:** candidate only. M1 remains ACTIVE / NOT ACCEPTED. M2 remains NOT STARTED.

## Automated review corrections — 2026-12-27

The first candidate run identified two source-quality issues before rendering:

- CI [52171272766](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52171272766) stopped at rustfmt. The formatter corrections were applied in [c75e2ef](https://github.com/zharia/uews_simulation_vivarium/commit/c75e2ef6331f62996ce07e55db830b07b72a6e6b); the corrected run passed formatting, provenance validation, action-pin checks and smoke-script validation.
- Windows compilation then passed, but Clippy identified an unnecessary index-expression parenthesis and a range loop indexing the position array. Both were corrected without suppressing lints in [24833a6](https://github.com/zharia/uews_simulation_vivarium/commit/24833a624e323e9ee3268109f20716c486bafc74).

The next exact-head CI [52171637354](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52171637354) and CodeQL [52171637375](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52171637375) are queued on the corrected source. The preceding c75e2ef run is not acceptance evidence because Windows Clippy failed and Linux compilation/capture had not completed. The coastal-shallows candidate remains unverified and unreviewed until the corrected run produces its render artifact.


## Corrected exact-head verification checkpoint — 2026-12-27

The corrected implementation head `24833a624e323e9ee3268109f20716c486bafc74` has passed the following checks in [CI 52171637354](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52171637354): formatting, action SHA pins, asset provenance, smoke/telemetry script validation, Linux workspace compilation and Clippy, Windows workspace compilation/Clippy/all-target tests, Rust 1.97.1 MSRV compilation, and dependency policy. [CodeQL 52171637375](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52171637375) passed both Rust and GitHub Actions analyses.

At this checkpoint the Linux `Build, smoke-test and capture M1 scene` step is still running. The required PNG + runtime JSON upload and Linux all-target tests have not yet run. There is no new render artifact to inspect. This is an honest partial verification checkpoint, not a green exact-head result and not visual acceptance. M1 remains ACTIVE / NOT ACCEPTED.


## Engineering review and hardening — 27 December 2026

A source-level review identified a potential material discontinuity at the shelf's outer edge. Although the outer vertex-colour endpoint matches the ocean's authored base colour, the shelf previously used different perceptual roughness (0.42 vs 0.32) and metallic response (0.02 vs 0.08). The shelf material now matches the ocean's BRDF parameters. This is a deliberate seam-reduction measure; the resulting render still requires visual inspection and no claim is made that it is visually seamless.

The mesh regression suite has also been strengthened beyond vertex and coastline checks. It now verifies the complete indexed triangle count, index bounds, finite upward normals, and the winding of a representative triangle. These checks guard against incomplete annular topology, invalid indices and back-facing geometry.

The hardening change is commit [bee9db6](https://github.com/zharia/uews_simulation_vivarium/commit/bee9db67c692cb16298947228631524bfed3aecc). It supersedes the earlier candidate implementation for acceptance purposes. A new exact-head CI run must complete before the additional regression test or material adjustment is considered verified.

**Current disposition:** M1 ACTIVE / NOT ACCEPTED. The image-level checklist, native desktop resize/F11 validation, target-GPU frame-pacing and idle-resource observations, and maintainer visual sign-off remain outstanding. M2 remains NOT STARTED.


## Geometry and memory budget

The mesh dimensions provide a small, bounded static rendering cost:

| Measure | Derived value |
|---|---:|
| Vertices | 3,328 |
| Quad cells | 3,072 |
| Triangles | 6,144 |
| Triangle indices | 18,432 |
| Position attribute (float3) | 39,936 bytes |
| Normal attribute (float3) | 39,936 bytes |
| Colour attribute (float4) | 53,248 bytes |
| 32-bit index buffer | 73,728 bytes |
| Raw attribute + index payload | 206,848 bytes (202 KiB) |

These figures are derived directly from the mesh constants and attribute formats. They exclude allocator capacity, Bevy asset bookkeeping, GPU alignment, upload staging and driver-specific allocation. They are therefore a useful geometry payload estimate, not a claim about total GPU memory consumption. The mesh is constructed once at startup and has no per-frame update system.

The additional topology regression test verifies the expected index count and index bounds, checks every shelf normal for finite upward orientation, and confirms upward winding for a representative triangle. Exact-head CI is the authority for whether this test compiles and passes.


## Exact-head verification run — 27 December 2026

The hardening source commit [bee9db6](https://github.com/zharia/uews_simulation_vivarium/commit/bee9db67c692cb16298947228631524bfed3aecc) triggered [CI run 52174249451](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52174249451) and [CodeQL run 52174249409](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52174249409). At the latest checkpoint, dependency policy had passed; Linux compilation, Windows quality checks, MSRV verification and Rust CodeQL analysis were still running. GitHub Actions CodeQL analysis had passed. The Linux render/capture, two-file evidence upload and Linux tests had not yet run. No new candidate image is available at this checkpoint.

This section is a live evidence ledger, not a completion claim. M1 remains ACTIVE / NOT ACCEPTED.


### Verification correction — test namespace

The first hardening CI [52174249451](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52174249451) exposed a compile error in the new topology test: the Indices enum was not visible through the test module's imports. This was a test namespace issue, not a runtime mesh failure. The test now qualifies the enum through its parent module (super::Indices). Correction: [cbcdca8](https://github.com/zharia/uews_simulation_vivarium/commit/cbcdca8d1dfdc78c678103cde706c7a1760d6309).

The failed run is not acceptance evidence. A fresh exact-head CI and CodeQL run is required for this correction and the full candidate.


### Corrected exact-head run

The namespace correction at [cbcdca8](https://github.com/zharia/uews_simulation_vivarium/commit/cbcdca8d1dfdc78c678103cde706c7a1760d6309) triggered [CI 52174417229](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52174417229) and [CodeQL 52174417331](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52174417331). Both are running against the corrected source. No result from the earlier failed/cancelled run is carried forward as evidence for this head.


### Corrected run checkpoint — automated gates progressing

In corrected exact-head CI [52174417229](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52174417229), formatting, action-pin validation, smoke/telemetry script validation, dependency policy and Rust 1.97.1 MSRV all pass. Linux workspace compilation and Windows quality checks are still running; render capture, artifact publication and tests remain downstream. [CodeQL 52174417331](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52174417331) has passed GitHub Actions analysis; Rust analysis remains in progress. No capture or full CI pass is claimed yet.


### Corrected run checkpoint — cross-platform checks

The corrected exact-head run [52174417229](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52174417229) has now passed dependency policy, Rust 1.97.1 MSRV, formatting, action pins, asset provenance, smoke/telemetry script validation, Windows compilation and Windows Clippy. Windows all-target tests are running. Linux workspace compilation remains in progress; Linux Clippy, render/smoke, evidence upload and Linux tests are downstream. CodeQL Actions analysis has passed; Rust analysis remains in progress. The render artifact is not yet available.


## Current candidate review entry point — 27 December 2026

The consolidated [M1 Candidate Review Brief](m1-candidate-review-2026-12-27.md) is now the recommended entry point for reviewing this feature in context. It includes the design invariants, construction diagram, mesh budget, test coverage, exact-head evidence ledger and visual acceptance protocol.

For candidate `cbcdca8d1dfdc78c678103cde706c7a1760d6309`, the corrected exact-head CI has passed Linux compilation and Clippy, Windows compilation/Clippy/all-target tests, MSRV and dependency-policy checks. Both CodeQL analyses have passed. The Linux render/smoke/runtime-capture step is still running; no fresh PNG/JSON artifact or Linux all-target test result is yet confirmed. The shelf is therefore an engineering candidate, not a visually accepted feature.

## Exact-head evidence and source-audit update — 28 December 2026

The corrected candidate `cbcdca8d1dfdc78c678103cde706c7a1760d6309` completed the full automated evidence path in [CI 52174417229](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52174417229), with [CodeQL 52174417331](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52174417331) passing both analyses.

The Linux job built and launched the Bevy application on Mesa llvmpipe Vulkan, captured a non-blank 1280×720 frame, sustained a 60-second unattended observation, verified a second frame and clean shutdown, validated the runtime report (12 samples over 60 seconds), uploaded both evidence files and passed all-target tests (19 application + 2 core tests). Windows compilation/Clippy/tests, Rust 1.97.1 MSRV and dependency policy also passed. [Artifact 18003870254](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52174417229/artifacts/18003870254) contains the PNG and runtime JSON. Software-renderer measurements are not target-GPU performance evidence.

### Corrected source audit

The shelf palette conversion defect is fixed in [0a1322e](https://github.com/zharia/uews_simulation_vivarium/commit/0a1322e64ee31ed0561c2fc318a78ff1db623b7c): each sRGB endpoint is now converted to linear light before interpolation. Regression coverage now checks the conversion and midpoint, every triangle's upward/non-degenerate winding, finite position/colour attributes, and wraparound indices for every radial strip.

Exact-head CI [52179422996](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52179422996) and CodeQL [52179422989](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52179422989) are running against this corrected head. The earlier artifact belongs to `cbcdca8d`; it is not a render of the linear-light correction.

The visual compliance gap is unchanged: this remains an opaque, static annulus. It does not yet deliver transparent-looking substrate influence or broad slow water motion. A fresh corrected-head render must be examined before the shelf can be accepted. M1 remains ACTIVE / NOT ACCEPTED.

### Formatting correction and replacement verification head — 28 December 2026

The first exact-head run for the linear-light source correction, [CI 52179422996](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52179422996), stopped at `cargo fmt --check`. The reported difference was limited to rustfmt's preferred one-line layout for the new sRGB conversion helper; provenance validation, dependency policy and MSRV had passed. The helper has been formatted without changing its behaviour in [7221a94](https://github.com/zharia/uews_simulation_vivarium/commit/7221a943cc699daa1d118feb1d24e9fba45971ac).

Replacement exact-head CI [52179624660](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52179624660) and CodeQL [52179624691](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52179624691) are queued against `7221a94`. The prior run is not a passing verification of the corrected candidate. Await the replacement run's full Linux render/evidence/tests and cross-platform gates before treating this source revision as verified.

### Clippy correction and current replacement head — 28 December 2026

Replacement CI [52179624660](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52179624660) reached Windows Clippy and identified one compatibility lint: the all-triangle regression loop used `chunks_exact(3)`, while the active Clippy recommends `as_chunks::<3>()`. This was a lint failure, not a compiler or mesh assertion failure. The loop now uses `as_chunks::<3>()`; the slice length is asserted divisible by three immediately beforehand.

The same source correction also moves the sRGB helper documentation onto the helper itself and the shelf-builder documentation onto the builder, and precomputes the two converted palette endpoints once rather than evaluating the transfer function for every generated vertex. Implementation: [b9214bc](https://github.com/zharia/uews_simulation_vivarium/commit/b9214bc56f2f997a101eb1fd49f6dfdefc9c7906).

Current exact-head verification: [CI 52179917238](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52179917238) and [CodeQL 52179917229](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52179917229), queued against `b9214bc`. The earlier `7221a94` run is not a complete pass. M1 remains ACTIVE / NOT ACCEPTED pending the replacement gates and a fresh corrected-head render.

### Final rustfmt alignment and replacement verification — 28 December 2026

The `b9214bc` candidate passed Windows compilation but the Linux formatting gate found one remaining line-wrap difference in the shelf interpolation expression. The expression has now been aligned with rustfmt's exact output, with no behavioural change. Current source: [4340ff1](https://github.com/zharia/uews_simulation_vivarium/commit/4340ff1569acfc862ebacc7c977295e7c23e2027).

Replacement exact-head CI [52180010127](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52180010127) and CodeQL [52180010151](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52180010151) are queued against `4340ff1`. The `b9214bc` run is not a passing verification because the formatter gate stopped its Linux job. The next run must clear formatting, Windows Clippy, Linux/Windows tests, MSRV, dependency policy, CodeQL and the rendered-scene/telemetry evidence gates before the corrected candidate is considered verified.

## Translucent, animated coastal-water candidate — 28 December 2026

The current source replaces the opaque shelf material with a dedicated `ExtendedMaterial` and WESL fragment shader. The underlying open-ocean plane remains in place and contributes through alpha blending.

- Vertex opacity grades linearly from 0.58 at the shoreline to 0.30 at the outer shelf.
- Two broad, low-frequency directional wave fields modulate fragment luminance by no more than ±3.5%.
- The annular mesh remains static; one elapsed-time material uniform is updated per frame. There is no CPU-side mesh deformation, fluid solver, wave grid, extra geometry or new dependency.
- Regression coverage now verifies opacity endpoints, monotonic offshore fade and midpoint interpolation. The linear-light colour ramp, all-triangle upward winding, non-degenerate area, finite attributes and radial seam checks remain.

Implementation commits: [81937a8](https://github.com/zharia/uews_simulation_vivarium/commit/81937a823cdc0c6b5bba46b46d253a3afdb33041), [shader c9e5c9a](https://github.com/zharia/uews_simulation_vivarium/commit/c9e5c9aec28d90962d2c089cb44450ceb5d8db04), [rustfmt correction bf02d1e](https://github.com/zharia/uews_simulation_vivarium/commit/bf02d1e38f00918eb8a3aaf9f6a52128fa69374b).

The first exact-head run [52183753732](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52183753732) stopped at rustfmt. The reported differences were limited to the plugin tuple layout, a blank line and a test assertion layout. They were corrected in bf02d1e without changing behaviour. Replacement [CI 52183853012](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52183853012) and [CodeQL 52183853061](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52183853061) are pending.

This is a candidate treatment, not a visual acceptance. The fresh render must show that the shelf reveals the underlying ocean without washed-out colour, alpha-sorting artefacts, an obvious annular rim or excessive shimmer. M1 remains ACTIVE / NOT ACCEPTED.

### Material-uniform mutability correction — 28 December 2026

The first replacement CI reached the MSRV compile and exposed a Rust mutability error in the time-uniform update: the material asset returned by `Assets::get_mut` must be bound as mutable before changing its extension field. Corrected directly in [e84d242](https://github.com/zharia/uews_simulation_vivarium/commit/e84d2420bb366316e959081edb8713a972e8d993). This is a compile correction; no shader, material response or geometry values changed.

The prior `bf02d1e` CI [52183853012](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52183853012) is not a pass: its MSRV check failed on this error. Current exact-head [CI 52184008195](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195) and [CodeQL 52184008134](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008134) are queued against `e84d242`. No render or visual acceptance is claimed until those gates and the fresh capture complete.


## Exact-head verification update — 28 December 2026

Current source head: [e84d2420bb366316e959081edb8713a972e8d993](https://github.com/zharia/uews_simulation_vivarium/commit/e84d2420bb366316e959081edb8713a972e8d993).

- Exact-head CI [52184008195](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195): Windows compilation, Clippy and tests **PASS**; Rust 1.97.1 minimum-version check **PASS**; dependency policy **PASS**; Linux workspace compilation and Clippy **PASS**. The Linux build/smoke/capture step is still running. Artifact publication and Linux all-target tests have not yet run; no artifact is currently listed.
- Exact-head CodeQL [52184008134](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008134): GitHub Actions analysis **PASS**; Rust analysis remains in progress.
- No fresh render, runtime JSON, or visual judgement of the translucent-water candidate is available yet. The earlier 4340ff1 artifact remains historical evidence for the previous opaque-shelf candidate only and must not be presented as evidence for this water shader.
- M1 remains **ACTIVE / NOT ACCEPTED**. M2 remains **NOT STARTED**. Native desktop window/F11 validation, target-GPU frame-pacing/idle observations and maintainer visual acceptance remain open.

The water candidate itself is unchanged by this verification update. Its purpose is to keep the verification ledger current without conflating source compilation with rendered-scene acceptance.



## Superseding verification result — 28 December 2026

This section supersedes the earlier pending/in-progress status above. The exact source candidate [e84d2420bb366316e959081edb8713a972e8d993](https://github.com/zharia/uews_simulation_vivarium/commit/e84d2420bb366316e959081edb8713a972e8d993) is now fully green:

- [CI run 52184008195](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195): all jobs passed, including Windows quality, Rust 1.97.1 MSRV, dependency policy, Linux compile/Clippy, rendered-scene smoke/capture, mandatory artifact upload and Linux tests.
- [CodeQL run 52184008134](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008134): Rust and GitHub Actions analyses both passed.
- Linux test results: **21 application tests passed; 2 core tests passed; zero failures**. This includes coastal mesh topology, linear-light palette, shoreline tracking, outward opacity fade and presentation-mode transition coverage.
- Fresh candidate artifact: [vivarium-m1-render, artifact 18005578584](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195). It contains the 1280×720 PNG capture and runtime JSON; artifact SHA-256: 768fa5d444472e30499ba09eeb0675dbfea45637f0381293fb18d3cf2779c947. GitHub expiry is 3 January 2027; retain a local copy if needed.
- The capture harness verified a full-scene frame (sky, ocean, sand and vegetation), then a second non-blank 1280×720 frame after the 60-second observation. Runtime telemetry: 12 samples over 60.0 seconds; average CPU **276.95% of one logical CPU**; maximum RSS **515,604 KiB**.
- **Interpretation limit:** these resource figures are from Mesa llvmpipe software Vulkan on a GitHub-hosted Linux runner. They are diagnostic software-renderer measurements, not target-GPU performance, power or frame-pacing claims.

The new translucent-water render now exists as a CI-produced candidate. The capture's automated checks establish that the application rendered the expected broad scene components; they do not establish aesthetic quality, correct transparency perception, absence of visual artefacts, or compliance with the approved water art direction. The PNG has not yet received human visual inspection. M1 therefore remains **ACTIVE / NOT ACCEPTED**. Outstanding acceptance work is actual image inspection, native desktop resizable-window/F11 validation, and target-GPU frame-pacing/idle-resource observations. M2 remains **NOT STARTED**.


## Current implementation and evidence status — 28 December 2026

This entry supersedes earlier descriptions of the shelf as opaque/static and earlier statements that the translucent candidate's exact-head verification was merely queued.

### Current water implementation

The current source candidate is [4c308807d25505852ee5c9e6763c653f286c5992](https://github.com/zharia/uews_simulation_vivarium/commit/4c308807d25505852ee5c9e6763c653f286c5992). The shelf uses a dedicated alpha-blended `ExtendedMaterial` and WESL fragment shader. Vertex opacity grades from 0.58 at the shoreline to 0.30 offshore, exposing a contribution from the underlying ocean plane. Two low-frequency directional wave fields modulate luminance by at most ±3.5%. The annular mesh remains static; there is no fluid solver, per-frame CPU mesh deformation, wave grid, extra geometry or dependency.

The latest source refinement replaces the shared elapsed-time uniform and arbitrary 4,096-second reset with two independent phase values, each wrapped by its own (2\\pi) period. The shader's spatial fields and amplitude are unchanged. A regression test exercises phase bounds, finiteness, large elapsed-time values and sine/cosine continuity across each wrap boundary.

### Exact-head verification

The first attempt [CI 52191807607](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52191807607) stopped at rustfmt. The formatting-only correction is [4c30880](https://github.com/zharia/uews_simulation_vivarium/commit/4c308807d25505852ee5c9e6763c653f286c5992). Replacement [CI 52191916560](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52191916560) and [CodeQL 52191916491](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52191916491) are still in progress at this review update. The replacement CI has passed formatting, provenance, action-pin and smoke-script validation, dependency policy, MSRV, and Windows quality. Linux compilation and Rust CodeQL analysis have not yet completed. The earlier `e84d242` result does not verify this new phase-continuity code.

### Review decision

No fresh render or visual acceptance is claimed for `4c30880`. The prior render artifact belongs to `e84d242`, not this source candidate. M1 remains ACTIVE / NOT ACCEPTED. The next evidence must be a fresh exact-head capture and full CI/CodeQL completion, followed by actual image inspection. Native desktop resize/F11 validation and target-GPU frame-pacing/idle-resource observations remain open. M2 remains NOT STARTED.
