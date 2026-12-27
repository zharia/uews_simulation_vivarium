# Vivarium M1 — Candidate Review Brief

**Review date:** 28 December 2026  
**Current source candidate:** `e84d2420bb366316e959081edb8713a972e8d993` (translucent, animated shallow-water material; compile correction applied)  
**Last fully evidenced candidate:** `4340ff1569acfc862ebacc7c977295e7c23e2027`  
**Milestone:** M1 — first rendered tropical-island vertical slice  
**Disposition:** **ACTIVE — NOT ACCEPTED**  
**Current verification:** [CI 52184008195](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195) · [CodeQL 52184008134](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008134)  
**Last fully evidenced candidate:** [CI 52180010127](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52180010127) · [CodeQL 52180010151](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52180010151) · [artifact 18003199653](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52180010127/artifacts/18003199653)

---

## 1. Executive assessment

The current M1 candidate is a compact, fixed-observer tropical island scene with a continuous sculpted landform and coastline-conforming shallow-water annulus. The latest source increment replaces the opaque static shelf treatment with a translucent material that reveals the underlying ocean through a shore-to-offshore opacity gradient, plus two restrained low-frequency wave fields evaluated in the fragment shader.

The previous source candidate `4340ff1` has complete automated evidence. The new water-material candidate `bf02d1e` is awaiting its own exact-head CI, shader/render smoke capture and CodeQL results. The new material has not yet been visually accepted. Native desktop behaviour and target-GPU performance remain unverified.

**What this candidate is:** a carefully composed rendered environment with a lightweight, animated coastal-water treatment.

**What it is not:** a weather, fluid-dynamics or general-purpose simulation engine. The shelf mesh remains static; each frame updates one material time uniform while the broad wave pattern is evaluated on the GPU.

## 2. Design intent and invariants

The scene retains the approved miniature-world composition:

- A compact, irregular island with a softly sculpted green interior.
- A warm sandy perimeter rather than a hard green-to-water boundary.
- Broad blue negative space around the island.
- A fixed observer and restrained atmospheric daylight.
- A legible, naturalistic form without robotic or mechanically repeated motion.

The following established parameters remain unchanged by the coastal-shelf work:

| Parameter | Current value |
|---|---:|
| Camera position | (0, 13, 24) |
| Camera target | (0, 1, 0) |
| Vertical field of view | 60° |
| Island scale | (5.5, 1.0, 4.0) |
| Island translation | (0, −0.59, 0) |
| Ocean datum | −1.12 m world-space |
| Beach shoreline | −0.53 m local-space |
| Ocean plane extent | 240 m |
| Terrain mesh | 256 angular × 64 radial segments |
| Terrain tonal treatment | 6 bands; softened within-band transitions |

The terrain source remains the pinned RootCause R16 output from the mandated upstream repository. The application consumes the generated asset; RootCause is not added to the runtime Cargo graph.

## 3. Coastal shelf implementation

The shelf is a static annular mesh that follows the same angular coastline profile as the island.

| Property | Value |
|---|---:|
| Angular segments | 256 |
| Radial intervals | 12 |
| Vertices | 3,328 |
| Quad cells | 3,072 |
| Triangles | 6,144 |
| 32-bit triangle indices | 18,432 |
| Inner radius | 1.00 × coastline profile |
| Outer radius | 1.22 × coastline profile |
| Local surface height | −0.526 m |
| Height above ocean plane | 0.004 m |
| Generation | Once at startup |
| Per-frame shelf update | None |

The vertex-colour ramp moves from lagoon turquoise at the shoreline to the authored open-ocean colour at the outer edge. A source audit found that the current implementation interpolates the authored sRGB components first and linearizes the interpolated result; despite the source comment, this is not true linear-light interpolation. Correct endpoint conversion followed by linear interpolation is a pending source correction.

The shelf and ocean now share the same material roughness (0.32) and metallic value (0.08). This removes the known material-parameter mismatch at the colour-matched boundary. It is a seam-reduction measure, not proof of a visually seamless result.

### Resource estimate

| Buffer | Raw payload |
|---|---:|
| Positions (float3) | 39,936 bytes |
| Normals (float3) | 39,936 bytes |
| Colours (float4) | 53,248 bytes |
| Indices (u32) | 73,728 bytes |
| **Total** | **206,848 bytes (202 KiB)** |

This is the raw geometry payload only. It excludes allocator capacity, Bevy asset bookkeeping, GPU alignment, upload staging and driver allocations. It must not be read as total GPU memory consumption or as a frame-time measurement.

## 4. Rendering construction

```mermaid
flowchart TD
    A[RootCause R16 pinned output] --> B[Offline terrain asset]
    B --> C[Continuous island heightfield]
    C --> D[Six-band natural terrain material]
    E[Shared coastline profile] --> C
    E --> F[Static shallow-water annulus]
    F --> G[Ocean-matched material response]
    H[Open ocean plane] --> I[Rendered island scene]
    D --> I
    G --> I
    J[Atmosphere and daylight] --> I
    K[Fixed camera] --> I
```

The terrain and shelf are deterministic startup geometry. The atmosphere is a rendering environment, not a time-varying weather model. The shelf uses an opaque, colour-graded surface over the ocean plane. It is not a physically simulated or transparent fluid layer. This is a deliberate limitation of the present candidate, not a claim that the full water art direction is complete.

### Visual-style compliance gap

The canonical [Visual Style Guide](../style/visual-style-guide.md) asks shallow water to use transparent-looking colour layering, visible substrate influence and gentle value transitions; it also calls for distinct open-ocean, coastal-water and lagoon cues, with broad slow wave structure where visible. The present shelf delivers coastline conformity and a static turquoise-to-ocean colour ramp, but does not yet provide a true transparent/substrate-aware material, nor animated water motion. It therefore satisfies only part of the water-treatment brief.

This gap is now an explicit review item. The fresh render must be examined for whether the static gradient reads convincingly at the intended viewing distance. If it reads as an opaque turquoise plate, the feature is not visually adequate and requires a revised material/shoreline treatment before M1 acceptance. No physical fluid simulation is required; the target is a low-overhead illustrative approximation.

## 5. Regression coverage

The shelf tests now check:

- Expected vertex and index counts.
- Triangle-list index count divisibility and index bounds.
- Finite, upward-facing vertex normals.
- Upward winding for a representative triangle.
- Coastline conformity and the intended world-space waterline offset.
- Vertex-colour and position attribute consistency and finite colour values.

These are geometry and data-integrity checks. They do not substitute for visual inspection, shader validation on target hardware or frame-pacing measurements.

## 6. Verification ledger

The table below records the completed verification ledger for `4340ff1`, the last fully evidenced source candidate. It does not verify the current translucent-water candidate `bf02d1e`; current-head verification is tracked in the latest addendum below.

| Gate | Current result | Evidence |
|---|---|---|
| Formatting | PASS | CI 52180010127 |
| Action SHA pin validation | PASS | CI 52180010127 |
| Asset provenance validation | PASS | CI 52180010127 |
| Smoke/telemetry script validation | PASS | CI 52180010127 |
| Linux workspace compilation | PASS | CI 52180010127 |
| Linux Clippy | PASS | CI 52180010127 |
| Windows compilation | PASS | CI 52180010127 |
| Windows Clippy | PASS | CI 52180010127 |
| Windows all-target tests | PASS | CI 52180010127 |
| Rust 1.97.1 MSRV | PASS | CI 52180010127 |
| Dependency policy | PASS | CI 52180010127 |
| CodeQL Rust analysis | PASS | CodeQL 52180010151 |
| CodeQL Actions analysis | PASS | CodeQL 52180010151 |
| Linux rendered-scene smoke and runtime capture | PASS (`4340ff1`) | CI 52180010127 |
| PNG + runtime JSON publication | PASS — both files (artifact 18003199653) | CI 52180010127 |
| Linux all-target tests | PASS — 20 app + 2 core | CI 52180010127 |
| Native desktop resize and F11 validation | NOT RUN | Requires desktop validation |
| Target-GPU frame pacing and idle-resource observation | NOT RUN | Requires target hardware |
| Maintainer visual acceptance | NOT GRANTED | Fresh render required |

For `4340ff1`, Linux build, rendered-scene smoke, 60-second observation, second-frame verification, clean shutdown, two-file artifact publication and all-target tests completed successfully. The current `bf02d1e` candidate has not yet cleared its own gates.

## 7. Visual acceptance protocol

When the exact-head capture is available, inspect it against the approved visual reference and answer these questions:

1. Does the island retain the intended irregular miniature-world silhouette and broad blue negative space?
2. Does the green upland remain softly sculpted, with a natural sandy rim?
3. Does the shelf read as shallow coastal water rather than an opaque turquoise plate?
4. Is the transition from shelf to open ocean visually quiet, without a ring, hard boundary, specular discontinuity or visible polygonal contour?
5. Does the coastal treatment preserve the existing composition, terrain relief and camera framing?
6. Are there rendering artefacts, z-fighting, holes, unexpected shadows or colour discontinuities?

A passing CI run is necessary but not sufficient. A technically correct annulus can still fail the visual brief.

## 8. Remaining M1 acceptance gates

M1 may be accepted only after all of the following are complete:

- [ ] Exact-head CI completes successfully.
- [ ] CI publishes both the fresh PNG capture and runtime JSON.
- [ ] Linux all-target tests complete successfully.
- [ ] The fresh image is inspected against the approved reference and passes the visual protocol.
- [ ] Native desktop resizing and F11 borderless-fullscreen transitions are validated.
- [ ] Target-GPU frame pacing and idle resource use are measured.
- [ ] Maintainer explicitly accepts the visual result.

M2 remains **NOT STARTED**. No subsequent milestone should obscure or bypass these outstanding M1 gates.

---

## 9. Source and review links

- [Current source candidate](https://github.com/zharia/uews_simulation_vivarium/commit/e84d2420bb366316e959081edb8713a972e8d993)
- [Last fully evidenced source commit](https://github.com/zharia/uews_simulation_vivarium/commit/cbcdca8d1dfdc78c678103cde706c7a1760d6309)
- [Exact-head CI run](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52174417229)
- [Exact-head CodeQL run](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52174417331)
- [Coastal-shallows engineering dossier](m1-coastal-shallows.md)
- [M1 visual-review history](m1-visual-review.md)
- [Implementation roadmap](../implementation-roadmap.md)

**Review conclusion:** the previous candidate's automated render, runtime-evidence publication and Linux test gates are complete. The corrected source candidate is under exact-head verification; its water treatment remains under visual and art-direction review. M1 is still active and unaccepted.


## 10. Explicit art-direction compliance assessment

| Visual-style requirement | Candidate state | Assessment |
|---|---|---|
| Distinguish open ocean from coastal shallows | Separate shelf mesh and colour ramp | Partial implementation |
| Gentle value transition at water boundary | Twelve radial colour intervals | Implemented structurally; visual result pending |
| Transparent-looking colour layering | Opaque StandardMaterial | Not implemented |
| Visible substrate influence | No underwater substrate geometry/material contribution | Not implemented |
| Broad slow water motion | Static shelf and static ocean plane | Not implemented in this candidate |
| Avoid hard waterline boundary | Annular colour gradient and matched outer BRDF parameters | Intent addressed; image review required |

This assessment is based on the source and the canonical style guide, not a subjective judgement of an unavailable candidate screenshot. It prevents a technically valid mesh from being mistaken for complete art-direction compliance.


### Additional source-review finding: colour interpolation

The shelf builder's comment claims linear-light interpolation, but the current implementation blends the authored sRGB endpoint values and then converts that blended value to linear. Correct linear-light interpolation requires converting each endpoint to linear first, then blending those linear values. The difference is limited to the colour ramp, but the code and documentation should agree and the mathematically correct operation is straightforward. This correction is queued behind the currently running exact-head render job so it does not cancel the active evidence run. The present candidate's render must not be treated as the final colour-ramp candidate after that correction is made.


### Additional source-review finding: winding-test coverage

The topology test verifies the expected index count and bounds and checks the winding of the first triangle. Its inline comment currently describes a broader per-quad check than the assertion actually performs. This does not invalidate the mesh-count assertions, but the regression test should be strengthened to evaluate every triangle (including both triangles in every quad) and explicitly verify the angular wrap at the coastline seam. This test improvement is queued behind the active exact-head render job to avoid cancelling the current evidence run.

## 11. Exact-head evidence close-out and source-audit correction — 28 December 2026

The previous candidate `cbcdca8d1dfdc78c678103cde706c7a1760d6309` has now completed its full automated evidence path:

- Linux provenance, formatting, action-pin checks, telemetry-script integration, workspace compilation and Clippy passed.
- Bevy application build and Vulkan startup passed on Mesa llvmpipe.
- The scene produced a non-blank 1280×720 application-window capture; the application remained alive for the full 60-second observation, produced a second verified frame and shut down cleanly.
- Runtime telemetry JSON passed schema validation with 12 samples over 60 seconds.
- The mandatory artifact uploader published both files in [artifact 18003199653](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52174417229/artifacts/18003870254): the PNG and `vivarium-m1-runtime.json`.
- Linux all-target tests passed: 19 Vivarium application tests and 2 core tests.
- Windows compilation, Clippy and all-target tests; Rust 1.97.1 MSRV; dependency policy; and both CodeQL analyses passed.

Evidence: [CI 52180010127](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52174417229) · [CodeQL 52180010151](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52174417331).

The runtime capture used Mesa llvmpipe software Vulkan. It proves the automated Linux render/startup/stability/evidence path; it is not representative target-GPU performance evidence. The 60-second report recorded 276.06% average CPU relative to one logical CPU and 548,748 KiB maximum RSS across 12 samples. This is software-renderer diagnostic data from a two-vCPU CI runner, not a target-GPU efficiency, power or thermal result. The previous candidate's image is not a visual acceptance of the corrected source below.

### Corrected source candidate

A source audit found that the shelf colour ramp blended authored sRGB components before converting the result to linear. The builder now converts each endpoint first and interpolates in linear-light space. A new regression test checks known conversion values and the midpoint result.

The shelf topology test now checks both triangles in every quad, rejects degenerate or downward-facing triangles, validates finite position/colour attributes and checks the wraparound indices on every radial strip. This replaces the former single-triangle winding assertion.

Implementation: [0a1322e](https://github.com/zharia/uews_simulation_vivarium/commit/0a1322e64ee31ed0561c2fc318a78ff1db623b7c). The first exact-head run [CI 52179422996](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52179422996) stopped at rustfmt; its result is not a pass. The rustfmt-corrected source is [7221a94](https://github.com/zharia/uews_simulation_vivarium/commit/7221a943cc699daa1d118feb1d24e9fba45971ac). Windows Clippy found one `chunks_exact_to_as_chunks` lint; the corrected source is [b9214bc](https://github.com/zharia/uews_simulation_vivarium/commit/b9214bc56f2f997a101eb1fd49f6dfdefc9c7906), with [CI 52179917238](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52179917238) and [CodeQL 52179917229](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52179917229) queued. A new exact-head render and telemetry artifact are required; the earlier PNG/JSON pair is evidence for `cbcdca8d` only.

**Disposition remains M1 ACTIVE / NOT ACCEPTED.** The coastal shelf is still an opaque static material and does not yet meet the full transparent-looking/substrate-aware water treatment or broad slow-motion art direction. The corrected render must be inspected before deciding the next visual revision. Native desktop resize/F11 validation, target-GPU frame pacing and idle-resource observations, and maintainer visual sign-off remain open. M2 remains NOT STARTED.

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

## 11. Translucent shallow-water candidate — 28 December 2026

Source implementation is on `main` in [81937a8](https://github.com/zharia/uews_simulation_vivarium/commit/81937a823cdc0c6b5bba46b46d253a3afdb33041), with shader [c9e5c9a](https://github.com/zharia/uews_simulation_vivarium/commit/c9e5c9aec28d90962d2c089cb44450ceb5d8db04) and rustfmt correction [bf02d1e](https://github.com/zharia/uews_simulation_vivarium/commit/bf02d1e38f00918eb8a3aaf9f6a52128fa69374b).

- The shelf retains its existing 256-segment, 12-strip static geometry and coastline conformity.
- Vertex alpha now grades from 0.58 at the shore to 0.30 offshore. The material uses alpha blending so the deep-ocean plane beneath it contributes to the visible coastal colour; this is the first implementation of substrate/ocean influence, not a physically based underwater model.
- A dedicated WESL material evaluates two broad, low-frequency directional wave fields. Their combined luminance modulation is restrained to ±3.5%; the mesh is not displaced and no CPU-side wave grid is updated.
- One elapsed-time uniform is advanced per frame. Time is wrapped at 4,096 seconds to avoid unbounded growth. No new dependency, fluid solver, texture or additional geometry was introduced.
- A regression test verifies monotonic shore-to-offshore opacity, endpoint values and midpoint interpolation; the existing linear-light palette, full-triangle winding, finite-attribute and seam tests remain in place.

The first exact-head CI [52183753732](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52183753732) stopped at rustfmt only; the reported differences were formatting in the plugin tuple, one blank line and an assertion layout. These were corrected without behavioural changes in [bf02d1e](https://github.com/zharia/uews_simulation_vivarium/commit/bf02d1e38f00918eb8a3aaf9f6a52128fa69374b). Replacement CI [52183853012](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52183853012) and CodeQL [52183853061](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52183853061) are queued against the corrected source.

**Visual disposition remains pending.** The alpha blend and wave treatment must be judged from the fresh exact-head render. A successful shader compile is not sufficient: inspect for a visible turquoise plate, excessive transparency, alpha sorting artefacts, an obvious annular edge, noisy shimmer or a water treatment that competes with the island. M1 remains ACTIVE / NOT ACCEPTED.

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
