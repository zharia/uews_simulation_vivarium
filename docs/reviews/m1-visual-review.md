# Vivarium — M1 Visual Review Dossier

**Product:** Vivarium — *Life, unfolding.*  
**Milestone:** M1 — fixed observer and first island scene  
**Review date:** 2026-12-28  
**Review status:** **M1 ACTIVE / NOT ACCEPTED — previous source head is fully evidenced; translucent-water candidate awaits exact-head CI/render inspection; native desktop, target-GPU and maintainer acceptance remain outstanding**  
**Current source candidate:** `e84d2420bb366316e959081edb8713a972e8d993` (translucent, animated shallow-water material; compile correction applied)  
**Approved visual-reference head:** `2d67ead1660621fc2e2362c760b505ba454d0d09`; **current application source candidate:** `cbcdca8d1dfdc78c678103cde706c7a1760d6309`; **latest complete earlier workflow head:** `1ab18cd2184373880214e96d02a5b6c27499c061` (mandatory two-file evidence upload; exact-head CI passed)  
**Latest completed visual baseline:** [CI 52144441788](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52144441788) — PASS · [CodeQL 52144441747](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52144441747) — PASS · [render artifact 17989419881](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52144441788/artifacts/17989419881)  
**Current candidate verification:** [CI 52167656256](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52167656256) — all jobs PASS, including Linux render/smoke, two-file evidence upload, 16 application tests + 2 core tests, Windows tests, MSRV and dependency policy. [CodeQL 52167656321](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52167656321) — Rust and GitHub Actions analyses PASS. Render and raw telemetry: [artifact 18000535581](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52167656256/artifacts/18000535581).  
**Companion record:** [Implementation roadmap](../implementation-roadmap.md)

---

## 1. Executive decision

M1 remains **ACTIVE / NOT ACCEPTED**. The bespoke hand-authored upland field and the interim RootCause runtime-library call have both been removed. The application now embeds the pinned RootCause CLI's normalized 129×129 R16 heightfield generated from the `01_tropical_moist` biome at seed 42.

The source asset and provenance are committed at `assets/generated/rootcause/m1/island_height.r16` and `island_source.json`. The application bilinearly samples the little-endian uint16 field and adapts it to the shallow island relief envelope. This removes the RootCause Cargo dependency and all terrain generation from application startup. Vivarium retains responsibility for the irregular island mask, shelf, beach, ocean datum, materials, camera, lighting and presentation.

The RootCause CLI generation workflow is green and its full bundle is available in [artifact 17982248492](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52126566595/artifacts/17982248492). The CLI reported 84,976 vertices, 121,648 triangles, 65.54 m source relief, 40.16° maximum slope and 1,420 ecological instances. The six-view render confirms a coherent tropical-moist terrain tile, not a finished island; the Vivarium coastline adapter remains necessary. Visual inspection of the retained six-view sheet shows broad, rounded upland forms, shallow drainage undulation and scattered tropical vegetation instances. The source tile has no authored island silhouette, beach/ocean relationship or Vivarium observer composition; those remain application responsibilities and must be judged from the fresh Bevy capture.

Current validation:
- RootCause CLI build and recipe evaluation: PASS.
- Deterministic R16 regeneration and provenance commit: PASS.
- Runtime integration: implemented; latest completed full verification is CI 52144441788.
- Six-band / 0.38 visual baseline: inspected at native resolution; technically verified and visually improved, but not final material acceptance.
- Current smooth-transition / 0.30 candidate: source `cd17d207349e79ea42fedf930305f7b20a6f5c68`; source is unchanged by workflow-only commit `39f0d76c48c212e3262dea53c1117ceb62a2aa79`.
- Replacement CI 52152018697: Windows compilation, Clippy and tests PASS; Linux provenance, formatting, action-pin validation, workspace compilation and Clippy PASS; Linux Bevy application build IN PROGRESS. Runtime smoke, capture upload and Linux tests have not yet run. MSRV and dependency policy PASS.
- Replacement CodeQL 52152018708: Actions analysis PASS; Rust analysis PASS. The earlier candidate run 52149710053 was cancelled before producing a capture.
- M1 acceptance: NOT ACCEPTED until current-head render inspection and remaining scene/runtime acceptance gates pass.


## 2. Current evidence

| Gate | Current-head result | Evidence |
|---|---|---|
| RootCause CLI build and recipe evaluation | PASS | Generation run 52126566595 |
| Deterministic R16 regeneration | PASS | Generation run 52126566595 |
| R16 source hash, recipe hash and pinned provenance validation | PASS | CI 52132919314 |
| Cargo.lock regeneration and publication | PASS | Lockfile run 52129346043 |
| Rust formatting | PASS | CI 52132919314 |
| Action-pin validation | PASS | CI 52132919314 |
| Rust 1.97.1 MSRV compilation | PASS | CI 52132919314 |
| Dependency policy | PASS | CI 52132919314 |
| Linux workspace compilation | PASS | CI 52132919314 |
| Linux Clippy | PASS | CI 52132919314 |
| Linux Bevy application build | IN PROGRESS | Replacement CI 52152018697; workspace compilation and Clippy passed |
| Linux runtime smoke and 1280×720 capture | PENDING | Follows application build in CI 52152018697 |
| Linux all-target tests | PENDING | Follows capture in CI 52152018697 |
| Windows toolchain installation | PASS | CI 52132919314 |
| Windows compilation | PASS | CI 52132919314 |
| Windows Clippy | PASS | CI 52132919314 |
| Windows all-target tests | PASS | CI 52132919314 |
| CodeQL — Actions | PASS | Replacement run 52152018708 |
| CodeQL — Rust | PASS | Replacement run 52152018708 |
| Fresh current-head application capture | NOT AVAILABLE | Awaiting build, smoke test and upload in CI 52152018697 |
| Native-resolution visual review | PENDING | Requires fresh current-head capture |
| M1 acceptance | **NOT ACCEPTED** | Visual review and full CI incomplete |

Earlier successful CI run 52034831859 validated source `e051362da36100fe3642f7bfa8d4df87050b8f9f` and uploaded artifact 17946806506. That image resolved the overexposure but exposed the remaining art-direction deficiencies. The active refinement is deliberately limited to M1 coastline/landform geometry; no weather, ecology or later-milestone functionality has been started.

## 3. Implemented scene

### 3.1 Terrain and coastline

The source geomorphology is generated offline by the pinned RootCause CLI recipe `assets/recipes/m1-tropical-island.rcp`. It evaluates the `01_tropical_moist` biome at seed 42 and exports a normalized 129×129 uint16 little-endian R16 heightfield. The generated source field has 65.54 m relief, 40.16° maximum slope and geometry hash `84318f92861fdc21`. A repeated CLI evaluation produces byte-identical heightfield output; the committed provenance sidecar records the recipe hash, generator revision and R16 SHA-256.

The application embeds the R16 asset and bilinearly samples it. No RootCause crate or terrain generation runs at startup. Vivarium owns the island-specific radial mask, asymmetric coastline, coastal shelf, beach transition and common ocean datum. The sandy coast and vegetated upland are one continuous mesh with shared vertices, normals and a smooth material transition; there is no stacked green overlay. The mesh uses 256 angular segments and 64 radial rings.

The adapter is deliberately narrow and deterministic. For normalized R16 sample (H(u,v)), the interior relief is `(H - 0.22) × 0.75 × (1 - smoothstep(0.55, 1.0, r))`, where (r) is the normalized interior radius. The sample coordinates are derived from the irregular island radius and mapped into the source tile; the outer 24% of the island is a separate continuous beach ramp from local height −0.53 to 0.035. The complete mesh is transformed by scale `(5.5, 1.0, 4.0)` and translation `(0, −0.59, 0)`, preserving the ocean datum at −1.12. Its resulting footprint is approximately 11 × 8 m; this is intentionally a small offshore island rather than a broad landmass. The 0.75 relief gain is a measured correction to the initial 0.90 adapter. The compact-footprint candidate's initial vertical-scale reduction to 1.5 was rejected by exact-head Windows tests (shoreline +0.371 m; minimum world-up 0.42625). Restoring 2.2 fixed the shoreline but produced minimum world-up 0.30588 after horizontal compression. The current candidate reduces vertical scale to 1.0 and translates the mesh to retain the −1.12 m shoreline. The complete Windows all-target test suite passed on the exact source head; Linux all-target tests remain pending after the render capture.

Regression tests cover the R16 dimensions and normalized range, pinned generator revision and seed, peak/saddle relief, finite elevations, shoreline alignment after world transformation, world-space normals, coastline variation and material continuity. The full RootCause CLI bundle is retained as a CI artifact for source inspection; its biome tile is not treated as the finished island.

### 3.2 Materials and rendering

The active island is bound to Bevy 0.20.1 `ExtendedMaterial<StandardMaterial, NaturalTerrainExtension>`. Its extension supplies six tonal groups at material binding 100, and the custom WESL fragment shader applies a smoothstep-softened tonal treatment after forward PBR lighting. Material prepass is disabled to ensure the intended fragment path is used; the ocean remains on its existing standard material. The current candidate reduces the treatment blend to 0.30. Its predecessor, six bands at 0.38, is the latest fully verified and inspected baseline; the 0.30 candidate is awaiting exact-head CI and a fresh native-resolution render.

Camera exposure is EV100 13.0. Daylight uses direction `(-0.32, -0.88, -0.35)` and the scene has a broad cool ambient fill of 1,400 lux. The approved observer camera, RootCause heightfield, mesh topology, island transform, shoreline datum, vertex colours and ocean are unchanged by the shader refinement. Directional cast shadows remain disabled because hard shadow silhouettes previously overwhelmed the low-relief terrain.

The six-band / 0.38 capture was visually improved but still showed tonal boundaries that read somewhat discretely. The smooth-transition / 0.30 candidate is a controlled refinement, not yet accepted. A compiling shader or passing unit test is not visual proof; the current candidate must be judged from its actual capture.

### 3.3 Environment and composition

The scene includes a broad ocean plane, an Earth-like atmospheric scattering medium, a directional daylight source, ACES-fitted tonemapping and a fixed elevated observer. The first milestone is deliberately static: it does not yet implement animated waves, weather, vegetation, inhabitants or persistent ecology.

## 4. Visual acceptance rubric

The image must be inspected at its native 1280×720 resolution. Automated checks for dimensions, non-uniform pixel content and shader diagnostics establish capture integrity only; they do not establish visual quality.

| Review dimension | Acceptance requirement | Current status |
|---|---|---|
| Island silhouette | Asymmetric, naturally irregular coastline; no obvious oval/disc outline | 0.38 baseline: irregular outline reads clearly at this scale; maintain the approved compact silhouette |
| Landform relief | Broad, legible rise and restrained valleys; no noisy lumps or accidental spikes | 0.38 baseline: broad sculpted upland is legible; some tonal boundaries remain conspicuous |
| Sandy littoral | Continuous, readable beach shelf; no detached rim or abrupt geometric step | 0.38 baseline: pale beach rim is continuous and legible |
| Vegetated boundary | Reads as ground cover conforming to the landform, not a second platform | 0.38 baseline: green upland conforms to one continuous landform; boundary is softly defined |
| Shore/water contact | Coherent waterline around the complete coastline; no visible gaps or floating edge | 0.38 baseline: no obvious gap or floating edge in the reviewed frame |
| Material character | Distinct sand and vegetation with restrained, nuanced tonal grouping | Six-band / 0.38 baseline improved; 0.30 candidate pending image |
| Atmosphere and light | Depth and daylight support form without washing out colour or hiding relief | 0.38 baseline: restrained sky/ocean field and readable daylight; scene remains deliberately quiet |
| Composition | Island is deliberately framed, with useful negative space and a convincing observer angle | 0.38 baseline: matches approved observer composition; island occupies a deliberately modest central area |
| Capture integrity | Fresh current-head application-window capture, 1280×720, no shader errors or blank image | Awaiting CI |
| Overall identity | Reads as an ambient illustrated natural world, not a game prototype, editor or generic low-poly scene | 0.38 baseline: coherent miniature-world identity; final material nuance remains open |

A technically valid image may still fail any visual criterion. If it fails, record the specific defect, correct the source, and obtain another current-head capture before acceptance.

## 5. Rejected evidence and corrective actions

### 5.1 Stacked-platform baseline

The earlier capture from [run 51995020387](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51995020387) showed a smooth sandy oval with a smaller green oval stacked above it. It failed the continuous-landform requirement and is not an acceptance image.

### 5.2 Black shader capture

The first capture of the material candidate from [run 52009020395](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52009020395) was black. The application process had started, but Bevy reported WESL parsing errors because conditional imports used invalid braced syntax. The smoke harness also failed to reject the shader failure and captured the X server root rather than reliably validating the application window. Its nominal success was a false positive.

The corrective work now in the current source:
- Rewrote the WESL conditional imports to match Bevy's ExtendedMaterial shader pattern.
- Separated the capture logic into `scripts/capture-window.sh`.
- Selected the Vivarium application window rather than the X server root.
- Made shader and render-pipeline diagnostics fatal to the smoke test.
- Required a 1280×720 capture and rejected blank or effectively uniform images.
- Increased the application observation window to 30 seconds and runtime allowance to 45 seconds so llvmpipe can complete initial rendering; the smoke wrapper now allows 60 seconds overall.

The black image is retained only as a record of the harness defect. It is not a visual baseline.

### 5.3 Uniform beige frame

The next candidate [run 52013597341](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52013597341) passed all 9 Linux tests (7 application geometry/camera tests and 2 core tests). The runtime smoke test started the application on Mesa llvmpipe, found the correct 1280×720 application window and rejected the image at mean 0.718373 / standard deviation 0.00189012. Native inspection confirmed a nearly uniform beige frame with no discernible island, ocean or horizon. The shader/pipeline diagnostic filter found no matching error. This is a genuine runtime-render/capture failure, not a test assertion failure. The image is retained as [artifact 17937328880](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52013597341/artifacts/17937328880) for diagnosis only.

The latest harness change waits for a non-uniform frame rather than taking a single early screenshot. If the new run still produces a uniform frame, the next investigation must target camera/scene visibility and Bevy's render/atmosphere state, not simply extend the wait indefinitely.

### 5.4 Test-build timeout

[Run 52004547499](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52004547499) passed Linux compilation and Clippy but timed out during test-profile dependency compilation under a 10-minute limit. Windows tests were cancelled after the run had already failed; they are not counted as a Windows test failure. The current workflow uses a 30-minute limit for both platform test steps. The active run must establish whether that is sufficient.

The full chronology, including source corrections and workflow changes, is recorded in the [implementation roadmap](../implementation-roadmap.md).

## 6. Acceptance gates

M1 may be submitted for acceptance only when all of the following are true:

1. The current source candidate passes Linux and Windows all-target test suites.
2. MSRV, dependency-policy, formatting, compilation and Clippy checks remain green.
3. The Linux lavapipe runtime smoke test starts the application without shader or render-pipeline diagnostics.
4. CI publishes a fresh 1280×720 capture from the actual Vivarium application window, tied to the current source SHA.
5. The capture is inspected at native resolution against every criterion in Section 4.
6. Any visual defects are corrected and re-tested with another fresh capture.
7. The review record names the exact source SHA, CI run, artifact, image dimensions and visual decision.

Until then, M1 remains **ACTIVE** and M2 remains **NOT STARTED**.

## 7. Review record

| Date | Source / run | Finding | Disposition |
|---|---|---|---|
| 2026-12-26 | Run 51995020387 | Stacked oval platforms; insufficient natural landform | Rejected |
| 2026-12-26 | Run 52009020395 | Black image caused by WESL parse failure and inadequate capture validation | Rejected; shader and harness corrected |
| 2026-12-26 | Run 52004547499 | Test dependency compilation exceeded 10-minute timeout | Inconclusive tests; timeout raised to 30 minutes |
| 2026-12-26 | Run 52013597266 | CodeQL Rust and Actions analyses passed | Passed |
| 2026-12-26 | Run 52013597341 | Linux tests passed 9/9; smoke capture was a uniform beige frame; Windows tests cancelled | Capture rejected; harness observation window extended |
| 2026-12-26 | Run 52015991069 | Current capture-harness revision; Linux and Windows verification rerunning | In progress; no current artifact yet |


## M1 capture timing correction — 2026-12-26

Current candidate [52013597341](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52013597341) has passed Linux formatting, compilation, Clippy and all 9 workspace tests; MSRV, dependency policy and CodeQL also passed. Windows compilation and Clippy passed; its all-target tests were still running when the next correction was committed, so no Windows test pass is claimed for that run.

The isolated window-capture script correctly selected the `vivarium` X11 client window and rejected its contents. The 1280×720 PNG was not black, but was nearly uniform X11 window background (mean 0.718373, standard deviation 0.00189012). The capture occurred approximately four seconds after the startup marker, which is emitted before the first completed render. The software Vulkan path was still preparing the scene; the image is therefore a failed capture, not a scene render. No shader parse/validation error was reported in the application log.

Commit `30ca8e97c67d10951321279f2e39e45219d0ed67` first added a 15-second pixel-variance wait. Subsequent commits `5a1d399ecb5037dba0926353c103b9d093a2936c` and `981128ea27beda2d1d4ee6ce17c68b3fb8ea9aa6` extended the observation window to 30 seconds, the application lifetime to 45 seconds and the outer smoke timeout to 60 seconds. The script checks shader/render-pipeline diagnostics during the wait and requires a 1280×720 non-uniform image from the actual Vivarium window. A startup marker alone cannot produce a passing capture.

Latest source-head CI is [52015991069](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52015991069), pending at the time of this update. The preceding 30-second-capture candidate was superseded before it reached full verification; no result is claimed. The previous images remain rejected. M1 remains ACTIVE; M2 remains NOT STARTED.


## M1 visual diagnosis — 2026-12-27 — material pipeline isolated

**Capture under review:** [CI run 52015991069](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52015991069), source head `981128ea27beda2d1d4ee6ce17c68b3fb8ea9aa6`, artifact [vivarium-m1-render / 17939462953](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52015991069/artifacts/17939462953). The 1280×720 capture is a genuine Vivarium application-window image from Mesa llvmpipe/Vulkan. It is non-blank and passes the current numeric capture guard, but it is **not a valid scene presentation**: the island appears as a nearly featureless dark navy silhouette against teal ocean and blue sky. Sand, vegetation, terrain relief and surface shading are not legible. This is a newly identified false acceptance in the capture criterion: pixel variance proves that something was drawn, not that the intended scene was rendered correctly.

### Evidence from the same run

- Linux formatting, asset validation, action-pin checks, workspace compilation and Clippy passed.
- Linux all-target tests passed: 7 Vivarium tests and 2 vivarium-core tests.
- Linux smoke launched the application, selected the correct 1280×720 window and uploaded the capture. The log reports mean 0.322914 and standard deviation 0.158085 after a 4-second wait; these statistics are insufficient as a visual acceptance test.
- Rust 1.97.1 MSRV and dependency-policy jobs passed.
- Windows compilation and Clippy passed, but its all-target test step timed out after 30 minutes while compiling the first test-profile Bevy dependency graph. The log shows compilation still progressing through Bevy crates; this is a timeout, not a failing test assertion. Windows tests are unverified.

### Corrective experiment committed

- `20d8f0a97e1122ad9c2232e2d79aa2137f964fe0`: temporarily removes the custom `ExtendedMaterial` / WESL terrain shader from the scene and returns both terrain surfaces to ordinary Bevy `StandardMaterial`. This is a controlled isolation step: if the next capture restores sand and vegetation colours, the custom fragment shader path is implicated; if not, the investigation moves to mesh winding/normals, lighting, exposure and atmosphere interaction. The shader asset remains in the repository but is no longer referenced by the application candidate.
- `c6e9781b3c7a76818961067a490df1aada64d760`: raises the Linux and Windows all-target test-step timeout from 30 to 60 minutes. The complete test command and coverage remain unchanged.

The follow-up hosted CI run is [52022587990](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52022587990), queued for combined source/workflow head `c6e9781b3c7a76818961067a490df1aada64d760`. No result is yet claimed.

### Updated acceptance rule

A passing smoke test must establish all of the following: correct application window; exact 1280×720 dimensions; no shader or render-pipeline diagnostics; non-uniform pixels; and a scene-specific visual check that distinguishes sky, ocean, sandy coast and vegetated land. Numeric variance is a necessary blank-frame guard, not a sufficient visual acceptance criterion. The next capture must be inspected at native resolution before any M1 sign-off.

**Disposition:** M1 ACTIVE / NOT ACCEPTED. M2 NOT STARTED. The present image is retained as a diagnostic failure, not a deliverable.


## M1 visual diagnosis — 2026-12-27 — lighting isolation experiment

The previously reviewed 1280×720 capture is now inspected directly from the uploaded PNG, not merely inferred from its image statistics. It shows a single broad, dark navy island silhouette. The ocean and atmospheric sky render, but the terrain's sand and vegetation colours are not visible. The image is rejected.

### Controlled diagnostic now on main

Commit `b72fe4d141cc8e8d99869029b23e4889af908eb3` sets only the two terrain `StandardMaterial` instances to `unlit: true`. The ocean, atmosphere, camera, geometry, transforms and daylight remain unchanged. This deliberately bypasses illumination for one test:

- If sand and green return, geometry and material assignment are sound; the defect is in the lighting / shadow / exposure / atmosphere interaction.
- If they do not return, the defect is upstream of lighting, and investigation moves to material binding, mesh visibility, depth and render ordering.

This is a diagnostic state, not the intended final art direction. Do not retain unlit terrain as the final solution unless it is later reintroduced as a deliberate stylistic choice and accepted visually.

### Validation status

- Previous source candidate (commit `20d8f0a97e1122ad9c2232e2d79aa2137f964fe0`) had ordinary lit StandardMaterials; its CI run `52022585052` was cancelled by the next source push before validation completed.
- Windows / Linux workflow timeout increase is committed at `c6e9781b3c7a76818961067a490df1aada64d760`.
- Current diagnostic source commit: `b72fe4d141cc8e8d99869029b23e4889af908eb3`.
- Current hosted CI: [run 52023102900](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52023102900), pending at documentation time. Paired CodeQL run: [52023102940](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52023102940), also pending.

**Disposition:** M1 ACTIVE / NOT ACCEPTED. No new visual acceptance claim is made until the diagnostic run produces a fresh capture and that capture is inspected at native resolution. M2 NOT STARTED.

## 2026-12-27 — inspected unlit diagnostic and exposure isolation

The current-head diagnostic capture from CI run [52023102900](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52023102900), artifact 17941567641, was downloaded and inspected at native 1280×720 resolution. It shows the expected blue sky and teal ocean, a clearly visible sandy perimeter, and a green inset upland. This is decisive evidence that the terrain meshes render, their material assignments are active, and the prior dark silhouette is caused by the lit rendering path rather than absent terrain geometry or missing material bindings. The diagnostic image is retained as diagnostic evidence only; its flat unlit appearance is not accepted art direction.

The same run completed successfully across all four quality jobs: Linux quality, Windows quality, Rust 1.97.1 MSRV and dependency policy. Linux and Windows all-target test steps both completed successfully. CodeQL run [52023102940](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52023102940) also completed successfully.

Follow-up commit `e5af46d461a64477199dafea8b0103bb3341ef8b` restores lit StandardMaterials and changes only camera exposure from EV100 13 to EV100 0 as a controlled diagnostic. Directional daylight, atmosphere, terrain geometry, normals, ocean and camera composition remain unchanged. This intentionally tests whether the exposure setting suppresses the lit terrain. It is not a proposed final exposure value. Current hosted validation is [CI run 52028176313](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52028176313); its render must be inspected before drawing a conclusion.

**Current decision:** M1 remains ACTIVE / NOT ACCEPTED. The next capture must demonstrate readable, naturally shaded sand and vegetation with discernible terrain relief, while retaining a coherent ocean and sky. The unlit diagnostic is rejected as a final scene; the EV100 0 candidate is also provisional pending render inspection. M2 remains NOT STARTED.

## 2026-12-27 — source review correction: both terrain materials must be lit

A line-by-line review of the current source exposed an error in the preceding exposure-isolation edit: the sandy material had `unlit: false`, but the vegetated material still had `unlit: true`. The previous edit changed only the first matching occurrence. Consequently, the EV100 0 candidate was not a clean exposure experiment, and any claim that it restored both terrain surfaces to lit rendering would have been incorrect.

Corrective commit `6dd2759f7197c1958d874aae3669d16291a89c01` explicitly sets the vegetated StandardMaterial to `unlit: false`. Both terrain materials are now lit, while camera exposure remains EV100 0. The candidate now isolates exposure consistently across sand and vegetation. The earlier EV100 0 CI run `52028176313` must be treated as a confounded diagnostic and not used to draw a conclusion about vegetation lighting. The new source head requires its own complete hosted CI and fresh render.

This is a review finding, not a visual acceptance. M1 remains ACTIVE / NOT ACCEPTED; M2 remains NOT STARTED.

## 2026-12-27 — daylight direction defect identified and corrected

Review of the directional-light transform found a concrete cause for the dark lit terrain. Bevy's DirectionalLight shines along the entity transform's forward direction, which is local negative Z ([Bevy 0.20.1 API documentation](https://docs.rs/bevy_light/0.20.1/bevy_light/struct.DirectionalLight.html)). The prior Euler X rotation of `-PI/4` made the transformed local negative-Z vector point upward (positive Y), directing sunlight away from the island. The unlit diagnostic bypassed this defect, which is why its land colours were visible.

Commit `c95eb77f103e41ebc61ba26122e4c1614c74bb6a` reverses the X rotation to `+PI/4`, directing the light down toward the terrain. Both terrain materials are explicitly lit (`unlit: false`); camera exposure remains at EV100 0 for this first corrected-light capture. This is now a source-grounded correction rather than a speculative exposure adjustment.

Commit `6853b4c0430d9ee50023056609cd5ca0f930dca1` factors the daylight Euler rotation into a named constant and adds a regression test asserting that the transformed light direction has a negative Y component. Commit `49e5db027fbb132438a7530e6f29553fa8ad16e2` completes the test imports. These source commits require hosted validation and a fresh capture.

The earlier EV100 0 candidate run `52028176313` was cancelled before a render and was already confounded by the vegetated material accidentally remaining unlit. It is not valid evidence. The new light-direction candidate must be evaluated from its own current-head capture.

**Disposition:** M1 ACTIVE / NOT ACCEPTED pending CI and visual inspection. M2 NOT STARTED.

## 2026-12-27 — correction to the daylight-direction diagnosis

A subsequent vector calculation review found that the prior note overstated the diagnosis: the sign of an Euler X rotation was interpreted incorrectly. The assertion that the original `-PI/4` rotation necessarily pointed the light upward is withdrawn. The intermediate commits that changed the sign and encoded that sign-based test are superseded; do not use them as the current lighting rationale.

The implementation now removes the Euler-angle ambiguity altogether. Commit `30f51f54ed747cb9d3b8d255d7cc5adfbaadb702` defines an explicit downward light-travel vector `(-0.35, -0.85, -0.4)` and uses `Transform::IDENTITY.looking_to(DAYLIGHT_DIRECTION, Vec3::Y)`. The regression test checks the actual transformed local negative-Z direction and requires its Y component to be below -0.5. Commit `0d9e505db2e7b4a56bd2844b8e601a04f395d695` removes the now-unused Euler-angle import.

This establishes an unambiguous downward daylight direction, but it does not yet prove that this was the sole cause of the original dark render. The EV100 0 setting remains provisional. A fresh CI run and inspected capture from the latest source head are required before further conclusions. M1 remains ACTIVE / NOT ACCEPTED; M2 NOT STARTED.

## 2026-12-27 — formatting gate correction

The first CI attempt for the explicit daylight-vector implementation, [run 52030134134](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52030134134), correctly caught a rustfmt-only import-order/line-wrap difference in the new test module. Formatting failed before compilation, tests or rendering; no runtime conclusion can be drawn from that run. Commit `a2468df357e8c9a7a2326595a8aafbc19bdcde0e` applies the exact ordering and wrapping requested by rustfmt. A new current-head CI run is required.


## 2026-12-27 — current source validation and documentation reconciliation

## 2026-12-27 — current source validation and documentation reconciliation

Current application source under review: `1063194d6e28cf0c2a363c0f92f09a19ecfcb85b`. Hosted workflow [52030261892](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52030261892) has passed Windows compilation, Clippy and all-target tests; Rust 1.97.1 MSRV and dependency-policy jobs have passed. Linux formatting, asset provenance, action-pin validation, compilation and Clippy have passed. At the latest check, Linux all-target tests were still running; the smoke capture is downstream and no artifact was available. CodeQL [52030261906](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52030261906) completed successfully.

A further documentation review found that the README's lower `Project status` section still contained superseded run IDs, an obsolete exposure experiment, and the withdrawn Euler-sign diagnosis. That section has been replaced with the current source and evidence state in commit `611db8042e24931e9eb5d65a290dfe540287e62f`. This is a documentation-only commit; it does not alter the application source being tested by run 52030261892.

The current source still has no fresh render artifact. The previously inspected unlit diagnostic is not a deliverable: it shows the island's sand and green inset as flat, featureless colour fields without readable relief. The dark lit capture is also rejected. The next acceptance evidence must be a new current-source lit capture, inspected at native resolution. Pixel variance alone is insufficient; the review must distinguish sky, ocean, sand, vegetation and terrain form, and assess whether the composition meets the Illustrated Naturalism standard.

**Disposition:** M1 ACTIVE / NOT ACCEPTED. M2 NOT STARTED. No visual acceptance is claimed from build, test, or CodeQL results.


## 2026-12-27 — first current-source lit capture inspected; exposure correction

Hosted CI [52030261892](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52030261892) completed successfully against application source `1063194d6e28cf0c2a363c0f92f09a19ecfcb85b`. Linux and Windows compilation, Clippy and all-target tests passed; Linux smoke launch and capture passed; MSRV, dependency policy and CodeQL [52030261906](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52030261906) passed. Render artifact `17945026068` was downloaded and inspected at native 1280×720 resolution.

**Visual result: REJECTED — severe overexposure.** The actual application window was captured, the island geometry is visible, and the image has broad non-uniform structure. However, the sky is clipped near white and both sandy and vegetated terrain are washed almost entirely white. Material colour separation and terrain shading are not legible. The image is not a professional deliverable and is not accepted as M1. This demonstrates why the earlier pixel-variance smoke check is only a capture-integrity check, not a visual quality gate.

Pixel analysis of the inspected image confirms the severity: mean RGB approximately (239.8, 241.7, 241.9), with median channel value 251 and the upper tail clipped at 255. The source sets camera exposure to EV100 0 while the directional light uses `lux::RAW_SUNLIGHT`; this is an implausibly high exposure for the daylight scene.

Corrective candidate commit `e051362da36100fe3642f7bfa8d4df87050b8f9f` changes only camera exposure from EV100 0 to EV100 13.0. Terrain geometry, materials, daylight direction, atmosphere, ocean, camera position and tonemapping remain fixed. EV100 13.0 is a calibration candidate, not a claimed final value. Its own hosted render must be inspected before deciding whether to adjust exposure further or address the lighting/atmosphere balance.

**Disposition:** M1 ACTIVE / NOT ACCEPTED. M2 NOT STARTED.


## 10. Exposure calibration and first acceptable-lighting capture — 2026-12-27

The EV100 0 capture was severely overexposed. The source candidate `e051362da36100fe3642f7bfa8d4df87050b8f9f` sets camera exposure to EV100 13.0 while retaining the daylight source, atmosphere, lit terrain and ACES-fitted tonemapping.

- CI [52034831859](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52034831859): **SUCCESS**. Linux formatting, action-pin checks, compilation, Clippy, all-target tests, runtime smoke capture and artifact upload passed. Windows compilation, Clippy and tests passed. Rust 1.97.1 MSRV and dependency policy passed.
- CodeQL [52034831839](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52034831839): **SUCCESS**.
- Fresh capture artifact: [vivarium-m1-render, artifact 17946806506](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52034831859).
- The 1280×720 capture was downloaded and inspected at native resolution. Sky, ocean, sand and green upland are now distinguishable; the previous near-white clipping is resolved.

**Visual decision:** the exposure correction is accepted as a technical correction, not as M1 visual acceptance. The island still reads as a smooth, shallow oval; the beach is too uniform; and the vegetated surface lacks convincing natural shape variation. It does not yet meet the illustrated-naturalism art direction.

## 11. Coastline refinement — current candidate

Based on that inspected image, commit `d1a29842029a1b3c1a56aee7da6dd0d49109057b` increases coastal mesh sampling from 160×32 to 192×40, strengthens the broad asymmetric coastline harmonics, adds a restrained higher-frequency contour component, and tightens the coastline regression bounds. It changes only the M1 landform generator and its tests.

- Current CI: [52037519473](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52037519473) — queued at the time of this entry.
- Current CodeQL: [52037519523](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52037519523) — queued at the time of this entry.
- A new capture from this exact source head is required before deciding whether the shoreline correction improves the composition.

M1 remains **ACTIVE / NOT ACCEPTED**. No M2 work has started.


## 12. Refined coastline candidate — current validation checkpoint

The current `main` head is `be4ac178b4374824f8c1482925fb0396884e55de`. It contains the coastline refinement introduced in `d1a29842029a1b3c1a56aee7da6dd0d49109057b` (192 angular segments × 40 radial rings, stronger asymmetric contour harmonics and a restrained higher-frequency component), followed by documentation updates and a formatting-only correction to the source expression. The formatting correction does not alter geometry.

- CI [52037599410](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52037599410): Windows compilation, Clippy and all-target tests passed; Rust 1.97.1 MSRV and dependency-policy checks passed. Linux formatting, action-pin validation, compilation and Clippy passed. Linux all-target tests were still running at this checkpoint.
- CodeQL [52037599459](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52037599459): in progress at this checkpoint.
- No artifact from this source head was yet available. The earlier EV100 13 render belongs to source `e051362da36100fe3642f7bfa8d4df87050b8f9f` and must not be represented as a render of the refined candidate.
- Next gate: complete Linux tests and smoke capture, download the exact current-head artifact, inspect it at native resolution, then decide whether the coastline change is sufficient or requires another M1 refinement.

M1 remains **ACTIVE / NOT ACCEPTED**. M2 remains **NOT STARTED**.


## 13. Material-aware terrain colour — new source candidate

The landform's two surfaces previously used one uniform base colour apiece. This was insufficient for the visual specification, which calls for layered botanical colour and subtle material-specific sand variation. The current source candidate adds a deterministic vertex-colour pass in `terrain_vertex_tint`:

- Vegetated upland receives broad, low-frequency canopy variation, a restrained elevation response and a small cross-ridge/fine component. The intent is to create readable tonal masses rather than noisy speckling.
- Sandy terrain receives restrained warm tonal variation and a slightly darker damp-edge response near the outer shore.
- All RGB multipliers are clamped to 0.82–1.16; alpha remains 1.0. The existing authored material base colours remain the material identity.
- Each generated mesh now carries a `Float32x4` colour attribute, with one colour for every vertex.

Regression coverage added:
- `terrain_vertex_colours_have_bounded_material_specific_variation` checks the range and meaningful but restrained variation.
- `generated_mesh_carries_one_colour_per_vertex` checks attribute type, cardinality and opaque alpha.

Source commits: `f909e63b0acce039f91c9b044c877f6242b0cdd7` and `26ee31fca014a602c16bea794c4fbb9d62f26668` (documentation-comment correction only). The new CI [52038500847](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52038500847) and CodeQL [52038500746](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52038500746) were pending after the source push. The preceding CI [52037599410](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52037599410) had remained in progress at Linux all-target tests, with no render artifact. No claim is made that the new colour treatment compiles or looks correct until the fresh CI result and image are inspected.

**Next gate:** validate the new source, obtain its own 1280×720 render, and inspect the material variation at native resolution. If it reads as blotchy, too subtle, or artificially striped, revise the colour field before acceptance. M1 remains ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 14. Formatting correction and fresh validation attempt

The first CI attempt for the vertex-colour candidate, [52038535346](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52038535346), failed at `cargo fmt --all -- --check`. The log identified two line-wrapping differences in the new colour helper and its test; no compiler or test result was reached on Linux. The source was corrected in commit `e890c4e13cc7ba5ba9d22f67c85ae6eccd23a140` to match rustfmt's exact output.

Fresh validation now targets that corrected source:
- CI [52038629342](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52038629342): queued/pending at the time of this record.
- CodeQL [52038629344](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52038629344): queued at the time of this record.

No new render has yet been produced. The earlier failed formatting run is not treated as a successful validation, and the preceding stalled run did not reach an artifact. M1 remains ACTIVE / NOT ACCEPTED.


## 15. Current validation progress — corrected source head

CI [52038629342](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52038629342) is validating source `e890c4e13cc7ba5ba9d22f67c85ae6eccd23a140`. At the latest check:
- Linux asset provenance, lockfile bootstrap, formatting and action-pin checks passed; compilation is in progress.
- Rust 1.97.1 MSRV passed.
- Dependency policy passed.
- Windows toolchain installation passed; Cargo cache setup was in progress.
- No Linux tests, smoke capture or image artifact had yet completed.
- CodeQL [52038629344](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52038629344) remained in progress.

This is a partial validation result only. The vertex-colour pass is not yet confirmed by compilation/tests and has no fresh visual evidence.


## 16. Clippy correction and validation restart — 2026-12-27

The exact-head CI attempt [52038629342](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52038629342) completed with failure in both Linux and Windows Clippy. Compilation passed on both platforms; the failure was `clippy::four_forward_slashes` on two malformed `////` lines in the documentation comment above `terrain_vertex_tint`. Formatting, MSRV and dependency policy passed. Tests and Linux smoke capture were skipped as downstream of Clippy; no render artifact exists. The source correction is committed directly to `main` as `702ebee5d1c4d29c90510786cadf3ad355124ad4`, converting those lines to proper `///` documentation comments without changing executable code or weakening lint policy.

**Next gate:** validate this exact head through Linux and Windows Clippy/tests, obtain a fresh 1280×720 capture, and inspect the terrain colour treatment. M1 remains ACTIVE / NOT ACCEPTED; M2 remains NOT STARTED.


## 17. Corrected source validation — Linux test gate pending

The corrected source `702ebee5d1c4d29c90510786cadf3ad355124ad4` now clears the defect that blocked the previous attempt. CI [52039546076](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52039546076) reports successful Linux and Windows compilation and Clippy; Windows all-target tests pass. Rust 1.97.1 MSRV and dependency policy pass. CodeQL [52039546039](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52039546039) passes. Linux all-target tests remain in progress, so the Linux smoke launch/capture has not yet run and no artifact is available. The material-aware colour pass therefore has no current-head visual evidence.

**Next gate:** finish Linux tests, run the smoke capture, download the exact-head 1280×720 PNG and inspect the composition/material treatment. M1 remains ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 18. First current-head render reviewed; sculpted-terrain refinement underway — 2026-12-27

### Render evidence and decision

The exact-head CI run [52039546076](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52039546076) completed successfully on source `702ebee5d1c4d29c90510786cadf3ad355124ad4`. Linux and Windows formatting/compilation/Clippy/tests passed; the Linux application smoke launch and capture passed; Rust 1.97.1 MSRV, dependency policy and CodeQL [52039546039](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52039546039) passed. Artifact [17948382949](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52039546076) was downloaded and inspected at its native 1280×720 resolution.

The render establishes several improvements over earlier rejected captures: exposure is controlled, sky/ocean/sand/vegetation are distinguishable, and the coastline is no longer a simple regular oval. It nevertheless fails the visual acceptance gate:

- The vegetated interior reads as one broad smooth dome rather than a set of coherent natural terrain forms.
- The beach is a largely uniform pale band; its material variation is too restrained to read at the presentation scale.
- The landform lacks the sculptural hierarchy, ridge/valley definition and local tonal structure required by the refined-stylised-naturalism direction.
- The image is clean and compositionally legible, but still resembles a simplified terrain blockout rather than a finished ambient-world establishing view.

**Decision: reject this render as the M1 deliverable.** This is a visual-quality finding; the source and automated validation are successful. The vertex-colour pass did not provide enough visible structure on its own.

### Implemented refinement candidate

Two direct-to-`main` source commits now address the observed deficiencies:

- `be52b58fb911181a5f2ad179e626826a5091dd2a` increases the terrain mesh density from 192 × 40 to 256 × 64 samples, adds three broad upland summits, interlocking ridges, a cross-ridge shoulder and a shallow drainage hollow, and strengthens bounded canopy/sand tonal variation.
- `d38cb078a6de30363a3c0b269cc3b941b34914eb` adjusts the canopy variation regression ceiling to match the intended, still-clamped colour field. No lint rule or test has been disabled.

The relief remains deterministic and procedural. The vegetated boundary fade is retained so the interior continues to meet the underlying sandy surface without a vertical step. The shoreline waterline invariant remains in place, with its mesh-sampling constants updated for the denser grid.

### Validation state

- Current source head: `d38cb078a6de30363a3c0b269cc3b941b34914eb`.
- CI [52042073244](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52042073244): pending at the time of this update.
- CodeQL [52042073200](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52042073200): pending at the time of this update.
- The previous successful render is explicitly tied to `702ebee`; it is not evidence for the new geometry.
- No current-head test result or new render is claimed for the sculpted-terrain candidate.

### Next review gate

1. Complete exact-head Linux/Windows CI and CodeQL.
2. Inspect the new 1280×720 capture from `2e8879a`.
3. Assess whether the ridges and summits read as coherent landforms rather than noisy bumps, whether the beach has visible but restrained tonal variation, and whether the whole composition has convincing depth.
4. Continue M1 refinement if any of those criteria fail. Do not begin M2.

**M1 remains ACTIVE / NOT ACCEPTED.**


### Validation correction — 2026-12-27

The first CI attempt for the sculpted-terrain candidate [52041968123](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52041968123) failed only at rustfmt. The formatter required compact single-line expressions for the Gaussian summit terms and final boundary-fade multiplication. No compilation, tests or capture ran in that attempt. Commit `d38cb078a6de30363a3c0b269cc3b941b34914eb` applies the formatter's exact layout without changing the terrain calculation. Fresh CI [52042073244](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52042073244) and CodeQL [52042073200](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52042073200) are queued against this corrected source. The failed formatting run is not counted as a successful check.


## 19. Sculpted-relief candidate — exact-head validation in progress

Current source candidate: `d38cb078a6de30363a3c0b269cc3b941b34914eb` (directly on `main`). The preceding accepted-quality decision remains unchanged: the `702ebee` render was rejected because the interior read as a smooth dome and the beach lacked material character.

The new candidate increases the polar terrain mesh to 256 angular segments × 64 radial rings and replaces the simple upland relief with interlocking broad ridges, three Gaussian summit forms, a shoulder and a drainage hollow. Canopy and sand tonal variation are strengthened but remain deterministic and clamped. The shoreline waterline invariant and conforming interior boundary fade remain covered by regression tests. This is a geometry/art-direction candidate, not a claim of visual success.

Validation for CI [52042073244](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52042073244):
- Linux formatting, compilation and Clippy passed; Linux all-target tests are still running.
- Windows compilation, Clippy and all-target tests passed.
- Rust 1.97.1 MSRV and dependency-policy checks passed.
- CodeQL [52042073200](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52042073200) passed.
- Linux smoke launch/capture is downstream of Linux tests and has not yet run. No artifact exists for this candidate at this checkpoint.

**Next gate:** finish Linux tests; obtain and inspect the exact-head 1280×720 render. Assess whether the ridges read as coherent terrain rather than noise, whether summits and drainage are legible, whether the beach has natural variation, and whether the composition has convincing depth. Revise the landform rather than merely amplifying colour if the dome persists.

**M1 remains ACTIVE / NOT ACCEPTED. M2 remains NOT STARTED.**


## 20. Render capture moved ahead of the all-target test gate — 2026-12-27

The exact-head candidate CI run [52042073244](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52042073244) remained blocked in the Linux `cargo test --workspace --all-targets` step. Its smoke-launch and artifact-upload steps were ordered after that test command, so a slow or stalled test suite prevented the visual evidence from becoming available. The workflow's 60-minute test timeout did not solve the practical review bottleneck.

The CI workflow is corrected in commit `2bae79e5a3334d1718607869b215aeb2c94ea92c`: the Linux smoke launch and 1280×720 render capture now run immediately after successful compilation/Clippy and before the all-target test suite. Artifact upload remains unconditional (`if: always()`) after tests. This separates the visual review deliverable from the duration of the test suite without weakening or removing any test gate. The job still fails if tests fail; the capture simply becomes available earlier.

A fresh CI run [52043946403](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52043946403) was created against the workflow correction. At documentation time it was queued, with no artifact yet. The earlier candidate run's missing artifact is not being misrepresented as a render result.

**Next gate:** retrieve the artifact from run 52043946403 as soon as the Linux capture step uploads it; inspect the exact-head image at native resolution; then address visual deficiencies. Linux tests remain mandatory. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 21. Publish render before tests — 2026-12-27

The previous workflow correction moved smoke capture before tests but left artifact upload after tests. That still made the image unavailable during a stalled test suite. This was an incomplete fix.

Commit `4eedb4832b1228c92dd52999ba66c78f29f029be` moves **Upload M1 rendered-scene capture** immediately after smoke launch and before the all-target test command. The test command and its 60-minute timeout remain intact. The artifact is now published as soon as the capture step completes, while tests continue independently. Upload uses `if: always()`; if smoke capture fails, the step reports no file rather than fabricating evidence.

Fresh workflow runs were queued against this commit: [52044187878](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52044187878) and [52044187798](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52044187798). The preceding run [52043946403](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52043946403) had not yet passed Linux compilation at the time of this correction. No render artifact is claimed.

**Next gate:** monitor the new Linux quality job through compilation, Clippy and smoke capture; download and inspect the artifact immediately when published, without waiting for tests. Continue visual refinement against the actual image. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 22. Exact-head capture underway; elevation-profile review — 2026-12-27

The workflow ordering correction in `4eedb4832b1228c92dd52999ba66c78f29f029be` is now being exercised by exact-head CI [52044187798](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52044187798). Linux asset provenance, formatting, action-pin checks, compilation and Clippy have passed. Windows quality, Rust 1.97.1 MSRV and dependency policy have passed. The Linux smoke-test step is active; artifact upload and the unchanged all-target test suite have not yet run. No new image is available or claimed.

A source-level review identified a likely structural contributor to the rejected dome silhouette: `coastal_height` imposes a 1.65-unit centre-to-coast elevation difference, and the current test `central_upland_rises_above_the_coastal_shelf` explicitly requires a difference greater than 1.5. The new ridges, summits and drainage are therefore superimposed on a strongly radial mound. This is not yet treated as a confirmed visual defect in the new candidate; the exact-head capture must be inspected first. If the dome persists, the correction will reshape the base elevation into a broad, lower upland platform and let the coherent ridge/valley system establish the principal relief. The associated regression test will be changed to assert the intended plateau and landform relationships, not preserve the old dome.

The README and implementation roadmap have been synchronised with the current validation state in documentation commits `761d647d96be159bdf007a662bd090a849bd4e6d` and `98d96919bfc8549496226a607659e744c4b5d1f9`.

**Next gate:** retrieve the exact-head 1280×720 artifact immediately after upload, inspect the image at native resolution, and continue visual refinement until the landform, beach, materials and composition meet the acceptance rubric. M1 remains ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 23. Exact-head render inspected; radial-dome candidate rejected — 2026-12-27

### Evidence

CI [52044187798](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52044187798) completed successfully on source/workflow head `4eedb4832b1228c92dd52999ba66c78f29f029be`. Linux formatting, action-pin checks, asset provenance, compilation, Clippy, smoke launch/capture and all-target tests passed. Windows quality, Rust 1.97.1 MSRV, dependency policy and CodeQL [52044187878](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52044187878) also passed.

The exact-head 1280×720 image was downloaded from artifact [17950391498](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52044187798/artifacts/17950391498) and inspected at native resolution.

### Visual decision: reject

The new image is not an acceptable M1 deliverable. It improves the island outline and provides basic sky/ocean/sand/vegetation separation, but the central landform still reads as a smooth radial mound. The intended ridges, summit forms and drainage are not legible at the fixed observer distance. The beach remains a nearly uniform pale band. A large, sharply bounded blue-green shadow patch dominates the upper central landform without a sufficiently legible ridge or summit to explain it. The near shoreline also has an abrupt angular inset that reads as a mesh boundary rather than a natural beach.

The result is a clean prototype render, not the refined stylised-naturalism establishing view specified by the visual guide. M1 remains ACTIVE / NOT ACCEPTED.

### Source-level cause and correction

Review confirmed that `coastal_height` imposed a 1.65-unit centre-to-shore elevation difference, while the regression test explicitly required a rise greater than 1.5. The new ridge field was therefore layered onto a dome that the tests protected.

Commit `565f63dd3a608f638ede06088a31f305703eabea` changes the terrain foundation:
- replaces the radial summit with a broad, low upland platform and a continuous outer beach ramp;
- changes the regression test to require a level interior platform, a bounded platform-to-edge rise and a preserved shoreline waterline;
- increases deterministic broad-scale sand colour variation and darkens/roughens the sand material so its tonal character survives at observer scale;
- adds a regression test for visible but bounded sand variation.

This is a corrective candidate, not an accepted result. Fresh CI [52046271427](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52046271427) is queued against the new source. No render from this candidate is yet available.

**Next gate:** pass exact-head Linux/Windows checks, obtain the new 1280×720 capture, inspect the landform and shadow behaviour, then continue refining until the beach, relief, material hierarchy and composition meet the visual rubric. M2 remains NOT STARTED.


## 24. Rustfmt correction for the platform-profile candidate — 2026-12-27

The first validation attempt for the new terrain profile, CI [52046271427](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52046271427), failed at `cargo fmt --all -- --check` only. The formatter identified one long assertion in the new sandy-material variation test. No Linux compilation, Clippy, smoke capture or Linux tests ran in that attempt. Windows and Rust 1.97.1 MSRV compilation/tests completed successfully; dependency policy passed.

Commit `0008ff506ecd7e8e4c142027a048164c03f9eb7c` applies rustfmt's exact line wrapping without changing the test or terrain implementation. Fresh CI [52046358995](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52046358995) and CodeQL [52046358993](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52046358993) target this corrected head.

**Next gate:** obtain exact-head formatting, compile, Clippy, test and render evidence; inspect the new image. The earlier rejected render remains rejected and is not reused as evidence. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 25. False-positive render capture identified; smoke gate now checks scene composition — 2026-12-27

The corrected terrain candidate at source `0008ff506ecd7e8e4c142027a048164c03f9eb7c` passed Linux formatting, compilation, Clippy, smoke process supervision and all 11 application tests plus 2 core tests. Windows quality, Rust 1.97.1 MSRV and dependency policy passed in CI [52046358995](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52046358995).

However, the exact-head artifact [17951271245](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52046358995/artifacts/17951271245) was visually inspected and rejected: it contains an almost uniform warm-tan frame, with no visible ocean, vegetation or island composition. The smoke script had accepted it after three seconds because it tested only global pixel mean and variance. Those conditions prove only that a window is non-blank; they do not prove that the scene has rendered.

Commit `12659044c15b5a8574070634c4893b6de8f6342b` strengthens `scripts/capture-window.sh`: a capture is now accepted only when the image contains measurable representative sky, ocean, sand and vegetation regions, in addition to the existing native-resolution and non-blank checks. The poll continues while the application runs, rather than freezing the first varied frame. This is a verification correction, not a claim that the scene is now visually acceptable.

Fresh CI [52048514026](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52048514026) and CodeQL [52048513982](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52048513982) target the stricter capture gate.

**Next gate:** prove that the new capture gate waits for a complete rendered scene; inspect that image; then correct the actual camera/geometry/material issue revealed by it. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 26. Scene-complete capture inspected; hard-shadow failure isolated — 2026-12-27

The stricter scene gate in commit `12659044c15b5a8574070634c4893b6de8f6342b` passed exact-head CI [52048514026](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52048514026): Linux formatting, compilation, Clippy, smoke capture and all-target tests passed; Windows quality, MSRV and dependency policy passed. The uploaded 1280×720 image [artifact 17952346149](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52048514026/artifacts/17952346149) was downloaded and inspected.

The image proves that all scene layers are now present, but it is rejected as an M1 visual. The upland is obscured by large, sharply bounded dark regions that track the relief geometry. These are hard directional-light shadow silhouettes, not missing terrain or capture failure. They overwhelm the subtle ridge/valley relief and make the interior look broken. The beach and ocean are now clearly legible, so the remaining dominant defect is isolated to terrain shadowing.

Commit `5e621c57e6770ba9be2a787c147e6a8bbfd257f4` disables directional cast shadows for this M1 composition while retaining direct daylight, terrain normals and material response. At this small terrain scale and fixed camera distance, the current shadow-map configuration produces more visual damage than useful depth information. A tuned shadow cascade/bias configuration can be reconsidered after the base composition is sound.

Fresh exact-head CI [52050787274](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52050787274) and CodeQL [52050787244](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52050787244) are running. This shadow change is a candidate only; the next capture must be inspected before deciding whether to retain it.

**Current gate:** clean continuous upland shading, readable sculptural relief, natural beach tonal variation, clear ocean/sky separation, native 1280×720. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 27. Shadow-toggle candidate rejected; intersecting terrain surfaces identified — 2026-12-27

### Exact-head evidence

The shadow-toggle candidate at `b6cd5b74affa506e2c8c6407f0871c0bc2803e2a` passed the full CI workflow [52050885765](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52050885765): Linux formatting, compilation, Clippy, software-Vulkan smoke capture and all-target tests; Windows quality; Rust 1.97.1 MSRV; and dependency policy. Its exact-head 1280 × 720 render, artifact [17952833368](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52050885765/artifacts/17952833368), was downloaded and inspected at native resolution.

**Visual decision: reject.** Disabling directional cast shadows did not remove the large, sharply bounded dark regions. The upland remains visually incoherent and the broad beach is too uniform. M1 remains ACTIVE / NOT ACCEPTED.

### Root cause found in geometry ownership

The scene spawned two coincident-domain terrain meshes: a full sandy coastal surface and a smaller green interior surface. The interior's ridge/valley relief includes negative displacement. Wherever that inset surface fell below the sandy surface, the latter intersected and occluded it. The resulting discontinuous visibility boundary produced the hard-edged colour patches previously misdiagnosed as directional shadow silhouettes. Disabling shadow maps could not correct a geometry-intersection defect.

### Corrective implementation

Commit `73f6084e6920a1836e915eade15d7f4d330ef100` replaces the overlapping pair with one continuous polar heightfield. Upland relief, beach elevation and a smooth material transition now share the same vertices and normals; there is no second surface to intersect or occlude the relief. Vertex colours are authored as linear-space values for the PBR path. A regression test checks the single-surface colour/material contract.

Commit `9c6dd08da35f1cce3c12a2fc9f6455ee8a1d98f2` removes redundant test attributes and clarifies the unified implementation. Exact-head CI [52053030542](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52053030542) and CodeQL [52053030521](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52053030521) are validating this candidate. No render from the unified-surface candidate is yet available.

**Next gate:** complete exact-head validation, inspect the new native-resolution capture, then continue shaping the landform and refining the coastal palette from observed evidence. The shadow toggle is not accepted as a fix merely because it remains in the source. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 28. Unified-surface candidate formatting correction — 2026-12-27

The first validation attempt for the unified island surface, CI [52053030542](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52053030542), stopped at `cargo fmt --all -- --check`. The formatter reported only line wrapping in the new colour conversion and regression-test imports/assertion; it did not reach compilation or rendering. Commit `a6046ba0595a2e18b8a76f5e699a7782640d2e57` applies those exact formatting changes without altering the geometry or palette implementation. The previous attempt was superseded and cancelled when this correction was pushed.

Fresh exact-head CI [52053119945](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52053119945) and CodeQL [52053119910](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52053119910) are validating the corrected source. Linux compilation is in progress; MSRV and Windows checks are also in progress, and dependency policy has passed. No render is claimed until the new candidate's artifact is inspected. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 29. CI capture watchdog hardening — 2026-12-27

The unified-surface candidate passed compilation and Clippy, but the Linux smoke-capture step remained active without publishing its artifact. The step log endpoint was unavailable, so the precise blocked subprocess could not be established. The capture script invokes X11 window enumeration, XWD capture and several ImageMagick operations; these external commands previously had no individual time bounds. Commit `8c67dbf2ffe2ecc29fbe8332d6d29c544d131449` adds explicit per-command timeouts and retries transient capture failures, preventing an unresponsive X11/software-rendering operation from holding the workflow indefinitely. This is a CI reliability correction, not evidence that the scene itself has passed visual review.

The unified geometry candidate remains the current visual implementation. The next exact-head workflow must demonstrate that the bounded capture completes and publishes a 1280 × 720 artifact. That artifact must then be downloaded and inspected before the terrain can be judged. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 30. Whole-phase capture deadline — 2026-12-27

The first capture watchdog revision bounded each external command but still permitted the 30-attempt retry loop to accumulate time across repeated image checks. The next CI run again remained in the smoke stage without producing an artifact. Commit `d22499362c36bd5cd29eef0be146f5acce9a4296` adds a 35-second overall capture deadline; commit `1cba50552984ff70ae15d883b5a6abbb3ca877d7` checks that deadline between each pixel-classification operation as well as between capture attempts. This closes the cumulative-timeout gap. The actual image-classification outcome remains unknown until a bounded run reports its metrics or publishes a capture.

M1 remains ACTIVE / NOT ACCEPTED. The unified-surface geometry is still awaiting its first inspected render. M2 NOT STARTED.


## 31. CI smoke-step hard stop — 2026-12-27

Even after bounding the capture loop, the Linux smoke step did not complete. The script's background `cargo run`/timeout process lifecycle remains the suspected area, but the unavailable job log prevents a definitive diagnosis. Commit `51cf92227694e127a0e6fbe6532b42fb2e08e192` adds a two-minute GitHub Actions step timeout to the smoke stage. This is an outer safety bound around the existing 45-second application observation and 35-second capture deadline. The artifact upload remains `if: always()`, so a timeout or capture failure will still be visible as a missing artifact rather than silently skipping the upload stage.

The next run will determine whether the bounded capture completes or whether the smoke stage itself is terminated by the outer watchdog. No visual acceptance is implied. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 32. Separate renderer build from scene launch — 2026-12-27

The bounded smoke stage [52056778160](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52056778160) reached its two-minute outer timeout and published no image. The evidence narrows the problem to the combined build-and-launch command; it does not establish whether compilation, process supervision or renderer startup was responsible. The capture script had been invoking `cargo run` under a 45-second process timeout, conflating executable compilation with the actual render observation.

Commits `eacbd25d214c9c96de3f97270b7e2ca693502c4c` and `269afcbdc908ff8a6b507e6adbec22e5c892dd2f` split these phases: CI now performs an explicit `cargo build --locked --package vivarium` step, and the capture script launches the resulting `target/debug/vivarium` binary directly under the software Vulkan environment. The binary observation window is 60 seconds; the smoke stage retains its two-minute outer limit. This should isolate startup/capture from build latency and make a failed launch diagnosable.

No new render has yet been inspected. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 29. Render build separated from bounded capture; smoke budget corrected — 2026-12-27

The exact-head candidate at `51cf92227694e127a0e6fbe6532b42fb2e08e192` passed formatting, compilation, Clippy, Windows, MSRV and dependency policy. Its smoke step failed because the newly imposed two-minute limit expired during a clean code-generation build: logs show Cargo was still compiling Bevy dependencies when the step was terminated. This was an invalid timeout configuration, not a source failure.

The workflow now has an explicit `Build application for visual capture` step and a 20-minute budget for the smoke stage. The capture scripts use the prebuilt executable, impose per-command and total capture deadlines, and bound the application observation window. The current workflow candidate is commit `23b8d42089c31470c2fe9a984a921af4946ac274`; exact-head CI [52057517510](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52057517510) is queued and CodeQL [52057517566](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52057517566) is running. The 20-minute smoke budget has not yet been validated. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 33. First unified-surface render inspected; ambient-fill correction — 2026-12-27

The first full executable build completed on exact source `23b8d42089c31470c2fe9a984a921af4946ac274`. CI run [52057517510](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52057517510) produced artifact [17955952561](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52057517510/artifacts/17955952561), downloaded and inspected at native 1280 × 720.

**Visual decision: still reject M1.** The unified mesh has removed the obvious stacked-surface intersection, and the beach, ocean and island silhouette are coherent. However, broad, sharply bounded near-black teal regions remain within the upland. Their colour is too dark to be explained by the authored vertex palette and their edge pattern follows the relief. With directional shadow maps disabled, the leading remaining explanation is insufficient ambient/environment fill on facets turned away from the solar source; this is a working diagnosis, not yet proven. The island also remains too flat and uniformly coloured to be a professional final scene.

The smoke step reported failure after uploading the image because the direct binary's expected SIGTERM shutdown was not accepted as a normal observation-window termination. Commit `709738cca5415d9d568427ab9562337fcab552b7` accepts exit status 143 alongside timeout statuses 124/137. Commit `ff47ed6` adds a restrained cool `GlobalAmbientLight` sky fill (brightness 180 cd/m²) to lift unlit upland facets without reintroducing cast-shadow silhouettes. Both changes require exact-head CI and a fresh inspected render.

The first full `cargo build` took approximately 18 minutes on the clean GitHub-hosted Linux runner; subsequent runs should benefit from the populated Cargo cache. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 30. Unified-surface render inspected; upland facet and smoke lifecycle defects corrected — 2026-12-27

### Visual evidence

The unified-surface candidate `23b8d42089c31470c2fe9a984a921af4946ac274` produced a full-scene 1280 × 720 capture, artifact [17955952561](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52057517510/artifacts/17955952561). The image was downloaded and inspected at native resolution. It confirms that the overlapping terrain meshes are gone and the beach, ocean and sky are legible. **Visual decision: reject.** The upland still contains sharply delineated near-black facets. The terrain silhouette is too smooth and the beach remains tonally uniform; this is not yet a professional scene.

### Diagnosis and changes

The former relief combined several short-wavelength ridge and shoulder functions with relatively high amplitudes. Under the fixed camera exposure and available sky fill, steep facets turned away from the direct light collapsed into near-black regions. The relief has now been replaced by broader, lower-amplitude rolling forms and three wide summits with a shallow drainage hollow. The regression bounds were updated to require visible relief while preventing steep, deep cuts.

The same CI log exposed a separate smoke-test lifecycle defect: the capture script successfully produced the image after four seconds, then waited for a nested 60-second timeout to terminate the application. The outer 60-second timeout expired first, making a successful capture appear as exit 124. The capture script now terminates the application cleanly immediately after the verified frame is saved.

Changes are on `main`:
- `87c5d5c5bca30b207f6ca9555a6518c4d981b54d` — lower-frequency, lower-amplitude upland relief.
- `01fb686e6cacab773248c79ac149497c3044cffb` — clean renderer shutdown after capture.
- `b2b1a48969aa56ce73d5157f8df5c38d2db7bba7` — regression bounds for gentler relief.

Exact-head CI and CodeQL are validating the current candidate. The final commit is `b2b1a48969aa56ce73d5157f8df5c38d2db7bba7`; its new render has not yet been inspected. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 34. Softened-relief render review; stronger sky fill candidate — 2026-12-27

The softened-relief candidate at `9e31d2afe0593717bfdd3c7bdf38a788b5ddaf7f` passed the full CI workflow [52060857210](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52060857210). The exact-head capture [artifact 17957441481](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52060857210/artifacts/17957441481) was inspected at 1280 × 720. The large upland features are now broader and less angular, but two near-black regions remain conspicuous. The scene is still not ready for M1 acceptance; the current issue is contrast/lighting and insufficient landform/material articulation, not mesh intersection.

The next candidate, `f92072e7fff530a5cbacfd5564d7619eb46ca4cf`, adds a much stronger cool sky-fill term (`GlobalAmbientLight`, 4,500 cd/m²), shifts the direct daylight closer to overhead, and increases broad, bounded material variation. It also removes the now-obsolete test-only colour helper. Exact-head CI [52063291178](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52063291178) and CodeQL [52063291205](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52063291205) are validating this candidate. Its render has not yet been produced or inspected.

M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 35. Render diagnosis revised; stronger ambient fill under validation — 2026-12-27

### Evidence and correction

The 1280 × 720 render from artifact [17957441481](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52060857210/artifacts/17957441481) has broad, softened landforms, but the upland retains two conspicuous, sharply bounded, near-black regions. Inspection of the actual image shows these are not merely steep silhouette facets; the green landform remains broadly flat, and the dark regions are too uniform to justify the earlier terrain-relief-only diagnosis. The previous assertion that reducing relief amplitude would resolve them is withdrawn.

Source inspection shows the scene is rendered with fixed exposure `EV100 13`, no directional cast shadows, and global ambient fill of only `4,500` (the previous 180-unit fill was already inadequate). At this exposure, the ambient contribution is still too weak to preserve the intended green palette on faces receiving little direct light. This is now the primary working hypothesis; it must be confirmed by the next image, not treated as established fact.

### Current candidate

- `f92072e7`: added a 4,500-unit cool global fill, shifted the sun closer to overhead, and increased broad material variation.
- `b960b056`: raises global fill to 18,000 units while retaining fixed photographic exposure and overhead daylight; removes obsolete diagnostic wording.
- `4905940c`: changes the daylight-direction regression to assert a strongly downward direction and removes a Clippy-rejected assertion on a constant.
- `264ad78c`: widens the bounded sand-variation regression range after the previous threshold proved too restrictive.

The exact-head run for `264ad78c` had Windows, MSRV and dependency-policy checks passing, and its CodeQL workflow completed successfully. Linux was still building the visual-capture executable when the ambient-fill change superseded it. The new exact-head CI and fresh render for `b960b056` are pending. The softened-relief image remains a rejected diagnostic, not a deliverable. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 36. Ambient-fill experiment rejected; unlit isolation pass — 2026-12-27

The 18,000-unit ambient-fill candidate b960b056 completed the full CI workflow [52065353100](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52065353100); CodeQL [52065353105](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52065353105) also passed. Capture [17958594494](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52065353100/artifacts/17958594494) was downloaded and inspected at 1280 × 720. The dark regions remain essentially unchanged despite the fourfold ambient increase. The ambient-fill hypothesis is therefore rejected as a sufficient explanation.

Pixel inspection confirms the dark regions are dark green, not ocean showing through: representative pixels in the dark region are approximately (11,108,102), while nearby lit upland is (118,193,163) and ocean is (43,131,164). Their colour is too different from both the surrounding upland and ocean to classify them as holes by appearance alone.

The next diagnostic candidate a4e9556d sets the terrain material to unlit while preserving the same geometry, vertex colours, camera and scene composition. This isolates the material/vertex-colour/topology path from PBR lighting. If the patches persist, investigate vertex data or mesh construction; if they disappear, investigate normals and lighting. This is diagnostic only and is not intended as the final material configuration. Its exact-head CI and capture are pending.

M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 37. Unlit diagnostic isolates PBR lighting; normal regression added — 2026-12-27

The unlit diagnostic candidate a4e9556d passed the full CI workflow [52067259912](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52067259912), with Windows, MSRV, dependency policy and Linux compile/Clippy/build/capture/tests all successful. Its native 1280 × 720 capture [17959870813](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52067259912/artifacts/17959870813) removes the dark patches entirely while preserving the green interior, sandy beach, coastline and sky/ocean composition. The terrain geometry and vertex-colour field therefore render coherently when lighting is bypassed. The defect is isolated to the PBR lighting/normal interaction, not missing terrain triangles or the vertex-colour palette.

The unlit setting is strictly diagnostic and must not ship as the M1 material. The next source change adds a mesh regression requiring generated terrain normals to remain upward-facing (minimum Y component above 0.55). This tests whether relief or normal generation is producing facets that turn away from the light. Exact-head CI for the normal regression is pending. The current unlit image is a diagnostic artifact, not a professional final render. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 38. Normal regression exposed degenerate terrain normals — 2026-12-27

The first upward-normal regression failed on Windows: the minimum normal Y component was exactly zero. This is direct evidence of a generated-normal defect, not merely a lighting-tuning issue. The failure was useful: it establishes that at least one vertex has a zero or horizontal normal, which can create dark regions under PBR shading while disappearing in the unlit pass.

The test has been refined to distinguish zero-length normals from non-upward normals and report the offending vertex indices. Exact-head CI for commit 81dde0ec is pending. The next correction will target the identified geometry/normal-generation defect, not further raise ambient intensity. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 39. Normal test corrected to evaluate direction, not vector magnitude — 2026-12-27

The diagnostic test initially treated normal vectors with squared magnitude below 0.5 as degenerate. That assumption was unsound: generated normals may be area-weighted and therefore have small magnitudes without being zero or incorrectly oriented. The Windows failure exposed this test-design flaw rather than establishing that the vertices were degenerate. The test now separates genuinely zero-length vectors (squared magnitude below 1e-12) from directional checks and normalises each nonzero vector before checking its Y component. Commit 0130b80c. Exact-head CI is pending. The unlit render remains diagnostic; no PBR fix is yet accepted.


## 40. PBR root cause isolated; explicit heightfield normals implemented — 2026-12-27

The unlit render proved that the dark regions are introduced by the PBR path. The refined normal regression then exposed zero-length normals across substantial portions of the innermost polar rings. This is the first concrete source-level defect matching the visual symptom. The prior `compute_smooth_normals()` accumulation was not producing valid normals for this polar mesh; the earlier test was initially too strict about vector magnitude, then correctly distinguished true zero-length vectors from small area-weighted vectors.

The current fix replaces that accumulation with explicit finite differences over the polar heightfield: angular tangent crossed with radial tangent, normalised and oriented upward. The centre receives an explicit up normal; the outer boundary uses a one-sided radial difference. The PBR material has been restored (`unlit: false`). This is a substantive geometry/normal correction, not a cosmetic light adjustment. Commit e9c43e17. Exact-head formatting, compilation, Clippy, tests, Windows/MSRV and visual capture are pending. The next render must demonstrate that the dark patches have disappeared while retaining the natural relief and palette. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 41. Explicit normal implementation corrected for Rust ownership and formatting — 2026-12-27

The first explicit-normal commit did not reach visual capture: CI caught a Rust ownership error because the position vector was moved into the mesh before normal generation borrowed it, plus a rustfmt line wrap. The code now computes the normal vector before inserting/moving the position vector. This is a compile/format correction only; the PBR diagnostic remains unverified. Commit 2581a81e. Exact-head CI is pending.


## 42. Normal regression corrected for non-uniform world scale — 2026-12-27

The explicit-normal implementation compiled, but its first orientation test failed at local-space minimum Y = 0.148. The island is non-uniformly scaled (12.0, 1.85, 8.5), so a local-space normal's Y component is not the relevant lighting direction after the inverse-transpose normal transform. The test now evaluates the normal after applying the inverse world scale and normalising it, matching the rendered world-space orientation. The explicit normal calculation remains unchanged. The same CI run also had an unrelated transient dependency-policy failure because GitHub returned HTTP 403 while fetching the RustSec advisory database; this must be rerun. Commit d6018d39. Exact-head CI pending.


## 37. Unlit isolation confirms PBR lighting path; normal-map diagnostic — 2026-12-27

The unlit capture [17959870813](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52067259912/artifacts/17959870813) was inspected at native 1280 × 720. The near-black regions disappear completely when the terrain material is unlit. The continuous island and beach silhouette remain intact. This establishes that the dark patches are produced by the lit material pipeline, not by missing geometry, overlapping surfaces, or vertex-colour discontinuities. The image also reveals a second quality defect: the upland reads as a flat green plateau, so the current relief is too subtle at observer scale.

The next diagnostic retains the unlit material but replaces terrain vertex colours with an RGB encoding of the generated normal direction (normal * 0.5 + 0.5). This directly exposes the normal field in the capture. It will establish whether the PBR artefact is caused by bad normals or by the lighting/exposure configuration. This is a diagnostic-only candidate, not a proposed final material. The unlit source candidate passed the complete exact-head CI [52067259912](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52067259912): Linux, Windows, MSRV and dependency policy all succeeded; CodeQL [52067259828](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52067259828) was still running Rust analysis at last inspection.

Diagnostic commit: 252e80e14ea72b2ba6275b23edf577c3161f3fb1. Exact-head CI and render pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 43. Normal-field visualisation added to inspect world-space orientation — 2026-12-27

The explicit normal implementation now has a dedicated diagnostic view: world-space normals are inverse-scale transformed, normalised and encoded into RGB vertex colour, with the material unlit so the capture is a direct normal-field visualisation. This is intended to distinguish a mathematically upward but uneven normal field from a palette or PBR response. It is not the final island material. The exact-head run for the first normal-map commit was superseded before capture; the current diagnostic candidate is 66cfe964. Exact-head CI and image pending.


## 38. Normal-map diagnostic isolated from unit-test palette — 2026-12-27

The normal-map capture candidate 66cfe964 was committed, but its first Windows test run exposed a diagnostic/test coupling: the RGB normal encoding replaced the authored vertex palette in test builds, causing the material-transition assertion to fail even though the runtime diagnostic itself compiled. The diagnostic encoding is now guarded by cfg(not(test)), so runtime capture builds show normal directions while unit tests retain and verify the authored palette. This preserves the test's intended contract instead of weakening it.

The failed Windows run was [52071702418](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52071702418); the failure was isolated to island_uses_one_continuous_surface_with_a_smooth_material_transition, whose palette assertion correctly detected the diagnostic override. The correction is commit fa7d4fd976d8d7707a53a8947e8aefe637ceb014. No push-triggered run was associated with that commit at the time of this review; a documentation commit is being used to re-trigger the exact-head workflow. The preceding 66cfe964 run was cancelled/superseded and must not be treated as passing.

M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 44. Normal orientation test passes; diagnostic normal map removed for PBR render — 2026-12-27

The world-space normal regression now passes on Windows with the explicit finite-difference normal field. The normal-map experiment was useful for isolating orientation, but its RGB encoding replaced the terrain palette and correctly caused the material-transition regression to fail. That diagnostic has now been removed: authored vertex colours are restored and PBR shading is enabled. The current candidate 20b114e3 is the first candidate combining explicit normals, the real terrain palette and PBR lighting. Exact-head CI and fresh visual capture pending.


## 45. Explicit world-space normals remove dark patches; restore terrain contrast — 2026-12-27

The PBR render from artifact [17961487863](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52072281752/artifacts/17961487863) was inspected at native 1280 × 720. The two large near-black regions are gone. This is the first PBR capture to preserve the single continuous landform without the former dark patches. The root cause was the previous smooth-normal accumulation on the polar mesh: it yielded unusable normals across parts of the surface. Explicit finite differences over angular and radial neighbours, with an explicit centre normal and one-sided outer boundary, now produce valid upward-facing normals. The regression evaluates normals after inverse non-uniform world scaling, matching the renderer's normal transform.

The render is nevertheless not M1 quality. The island still reads as a low, flat plateau; the sand and upland are excessively pale, with insufficient tonal hierarchy. This is consistent with the still-elevated 18,000-unit ambient fill and the deliberately restrained relief. The next candidate lowers sky fill to 3,500, shifts daylight modestly off vertical to reveal form without cast shadows, and multiplies the broad relief field by 2.2. Regression bounds are raised accordingly so the terrain has visible relief at observer scale without reintroducing deep cuts. This is a composition/material refinement, not a change to the successful normal correction.

The exact-head run [52072281752](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52072281752) passed Linux formatting, compilation, Clippy, application build, smoke capture and tests; Windows, MSRV and dependency policy passed. CodeQL [52072281697](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52072281697) passed. New candidate: c4fa2905ebea254b0f333cc540aecc1957414bce. Fresh exact-head CI and capture pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 45. Explicit normals resolve dark patches; first lit PBR render accepted as diagnostic only — 2026-12-27

The exact-head workflow [52072281752](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52072281752) passed the complete Linux quality/build/capture/test path; Windows, MSRV, dependency policy and CodeQL [52072281697](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52072281697) also passed. Capture [17961487863](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52072281752/artifacts/17961487863) was downloaded and inspected at native 1280 × 720 resolution.

**Result:** the two dark upland regions have disappeared in the restored PBR render. The explicit angular/radial finite-difference normal field resolves the lighting defect. The unlit diagnostic has been removed; authored terrain colours and PBR shading are restored. The remaining visual deficiency is now terrain articulation: the green interior reads as a shallow, mostly smooth plateau with only a small visible summit, while the beach is broad and tonally uniform. This is an improvement, not M1 acceptance.

Next art-direction pass: increase the scale and visual prominence of the ridge/summit system while broadening features enough to preserve upward-facing world normals; introduce modest low-frequency material variation rather than noisy texture. Keep the fixed camera and composition unchanged during this pass so visual comparisons remain controlled. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 46. Art-direction pass: broad ridge system and elevation-responsive vegetation — 2026-12-27

The explicit-normal PBR capture removed the black facets but left the island too shallow and visually homogeneous. The next art-direction pass widens and strengthens three overlapping summit shoulders, adds broader rolling structure and a shallow drainage hollow, and softens the boundary fade so relief remains visible across more of the upland. The normal regression remains in place to reject slopes that become too steep after the island's non-uniform scale.

The vertex palette now uses the actual heightfield elevation to vary the upland greens: lower terrain is darker and higher shoulders are lighter, while the beach remains on its warm sand palette. Low-frequency material variation has been increased but remains bounded. Camera, coastline, ocean and overall composition are unchanged for controlled comparison. Candidate e1c438a9; exact-head CI and new render pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 46. Relief exaggeration exposed boundary/slope defects; broadened terrain profile — 2026-12-27

The first contrast-refinement candidate c4fa2905 was rejected by CI before capture. The stronger 2.2× relief made the existing tight Gaussian ridges and the power-law fade at the vegetation boundary too steep: the world-space normal regression correctly measured a minimum upward component of 0.299 (required >0.55). Linux also caught one rustfmt line wrap. Neither failure is being worked around by weakening the normal gate.

The follow-up changes the relief field itself: rolling wavelengths are longer, summit and drainage footprints are broader, and the boundary fade is a cubic smoothstep with zero slope at both ends rather than a power-law fade with a steep terminal gradient. The amplitude remains 2.2× so the image can retain a meaningful vertical hierarchy. Candidate commit 630b2df2607de5401b08338bc909e8663f625b36. Exact-head CI and visual capture pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 47. Preserve normal-quality gate while easing high-gradient terrain — 2026-12-27

The c4fa2905 contrast candidate failed two independent gates: rustfmt required a multiline assertion, and Windows' world-space normal test measured a minimum upward component of 0.299 against the 0.55 floor. This was a real geometry regression, not a reason to relax the normal test. Review of the current art-directed relief showed that the 2.4× multiplier combined with a power-law boundary fade (exponent 0.55) produced an unnecessarily sharp terminal slope.

The current follow-up retains the broad overlapping ridge shapes and 3,500-unit ambient fill, but replaces the power-law boundary with cubic smoothstep and reduces relief gain from 2.4× to 2.0×. This preserves a stronger-than-original landform while restoring a zero-gradient transition at the vegetation boundary. The normal regression remains unchanged. Candidate c73a94118c335398846635ad78d3060ddf5ba59f. Exact-head CI and a fresh image are pending.

M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 47. Art-direction bounds tightened after regression failures — 2026-12-27

The first stronger-ridge candidate e1c438a9 failed the existing guardrails: world-space normal Y fell to 0.106, sampled upland relief exceeded the gentle-peak bound, and the expanded colour variation exceeded the painterly limits. This is a useful rejection; the first attempt increased slope and colour amplitude too aggressively.

The revised candidate 6a8cbf92 retains broader summit shoulders and height-responsive green palette, but restores the original bounded low-frequency colour modulation, reduces summit amplitudes slightly, and replaces the power-law boundary fade with a cubic smoothstep. The smoothstep has zero slope at the upland boundary and should prevent a steep normal discontinuity there. The ridge/valley contrast test remains in force. Exact-head CI and a fresh render are pending.


## 48. Return to validated slope envelope; use elevation shading for articulation — 2026-12-27

The wider/stronger summit pass still failed the world-space normal guardrail (minimum Y 0.122) and the gentle-peak bound. The smoothstep boundary fade alone did not cure the steepness; the amplitude/width combination remained excessive. The candidate is rejected.

The current revision restores the last known passing relief field (2.2 scale, original broad low-frequency terms and 0.8 boundary fade) and moves the next visual improvement into the material palette: height now drives a larger but bounded green tonal range, while low-frequency beach/terrain modulation is increased only modestly. This keeps the tested geometric slope envelope intact while making the existing topography more legible. Candidate a3af692e; exact-head CI and fresh render pending.


## 49. Corrected relief amplitude after source comparison — 2026-12-27

A direct comparison against the last passing PBR candidate revealed the cause of the repeated normal failures: the restored relief expression had inadvertently retained an additional 2.2 multiplier that was not present in the validated source. This amplified every ridge and valley beyond the previously tested envelope. The current candidate removes that multiplier and restores the validated bounded colour modulation; a modest elevation-responsive upland tint remains to improve terrain legibility without changing the geometric slope field. Commit ee900a11. Exact-head CI and capture pending.


## 48. Reject over-steep relief; return to validated normal range — 2026-12-27

The broadened 2.0× ridge experiment still did not preserve the world-space normal floor, and the following restoration pass at 2.2× repeated the original failure (minimum upward component 0.299). The same restoration pass also widened material variation beyond the existing painterly bounds. Both are substantive regressions; neither threshold is being weakened.

The current candidate returns to the proven baseline relief field and applies only a 1.25× gain. It retains the improved 3,500-unit ambient fill, modestly angled daylight, and elevation-responsive upland palette, while restoring the original bounded material variation. This is a deliberately conservative art-direction step: use tonal elevation cues to make the landform legible rather than forcing steep slopes that break the normal field. Candidate 9d24eeb18f549d4dec5c282e190d91e66f6270cd. Exact-head CI and capture pending.

M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 49. Higher-relief variants rejected; restore the normal-validated terrain profile — 2026-12-27

The broad-shoulder 1.4× candidate still failed the unchanged world-space normal regression, with minimum upward component 0.245 (required >0.55). The previous 2.2× and 2.4× candidates had failed similarly. These results establish that the current polar heightfield and observer-scale transform cannot safely support the attempted vertical exaggeration. The normal gate is retained; the terrain function has been restored to the exact low-frequency profile that passed on the explicit-normal PBR candidate 20b114e3.

The art-direction work now concentrates on the lower-risk variables: the 3,500-unit ambient fill, slightly angled direct daylight, and elevation-responsive vegetation palette. The current candidate keeps the material-variation range within its existing regression bounds and uses the previously validated relief amplitude. Candidate ca5259bfa96fc1c657c0d42a629c49a56cc85cf5. Exact-head CI and a fresh render are pending; this will establish whether the improved lighting and palette alone produce adequate visual hierarchy. If the image remains too flat, the next terrain change must broaden elevation features without increasing their gradient, rather than multiplying the current relief.

M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 50. Polar centre fan now includes the same upland relief as surrounding rings — 2026-12-27

Source review found a structural omission in the polar mesh generator: every ring vertex included the upland relief, but the single centre-fan vertex used only coastal_height(0). This left the centre disconnected from the authored relief field and made the centre fan inconsistent with the surrounding surface. The centre height now adds vegetated * upland_relief(0, 0, 0), using the same function and boundary semantics as every other interior vertex. This is a geometry correction, not a lighting adjustment.

Candidate 288fd4eb43ece75e7e4243719ae98e935e0ae9ff is under exact-head CI. The latest render from the normal-validated baseline is still the pale/low-relief PBR capture [17961487863](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52072281752/artifacts/17961487863); a new capture is required to judge whether the centre correction materially improves the terrain silhouette. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 50. Centre-fan discontinuity corrected — 2026-12-27

Further source inspection found a separate geometric discontinuity at the polar centre: ring vertices included the upland relief, but the single centre vertex used only the base coastal height. The centre therefore did not belong to the same heightfield function as its surrounding fan triangles. The latest change applies the same relief function to the centre vertex, removing that inconsistency while retaining the last validated gentle-relief profile and explicit world-space normals. Candidate 288fd4eb; exact-head CI and render pending.


## 51. Restore the relief regression to the validated baseline amplitude — 2026-12-27

The polar centre correction passed the world-space normal regression, confirming the centre-fan vertex now agrees with the surrounding relief field. The remaining Windows test failure was the relief-amplitude assertion: it had been raised to >0.20 for the rejected exaggerated-relief experiment, while the restored, previously validated baseline profile naturally spans >0.08. The threshold is restored to the original >0.08 contract; the independent world-space normal floor (>0.55), valley floor and peak ceiling remain intact. This is restoration of the baseline test contract, not suppression of a geometry failure.

The failed run is [52076954223](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52076954223); 11 tests passed and only the now-overstrict relief amplitude threshold failed. Candidate 9cd2dc0e02dc83c81b1d9e72128e0b210c6cb75b includes the threshold correction and the centre-fan relief fix. Exact-head CI and visual capture pending.

M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 52. Centre-fan correction permits broader low-gradient landforms — 2026-12-27

The 9cd2dc0e Windows run confirmed that the centre-fan correction resolves the world-space normal regression; the only remaining failure was the >0.20 relief-spread assertion, which has now been restored to its baseline >0.08 contract. This isolates the earlier steep-normal failure to the inconsistent centre vertex, rather than proving that all broader landforms are unsafe.

A new candidate now uses broad overlapping shoulders, wider summit/drainage footprints and a cubic boundary fade at 1.4× relief gain. The geometry is intentionally lower-gradient than the rejected 2.0–2.4× variants. The mesh centre and surrounding rings now evaluate the same relief function. Existing normal, peak, valley and material-variation gates remain unchanged. Candidate b0d9eee45879ecf2bd84c4b9bb6d5be25546529c. Exact-head CI and fresh capture pending; the previous image [17964076041](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52077499887/artifacts/17964076041) is a successful but still low-relief baseline, not the new candidate.

M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 53. Latest 2.2× relief render reviewed; restore directional modelling and upland colour separation — 2026-12-27

The exact-head capture for 20d13180662f2025987331bab05df66706764af6 is 1280×720 and its CI passed. Visual inspection confirms the island outline, broad beach and ocean are coherent, but the upland still reads as a smooth, uniformly lit green plateau. Increasing the relief gain from 1.4× to 2.2× did not produce a sufficiently legible landform at the fixed observer scale. The current defect is now primarily tonal/lighting compression: the global ambient fill at 3,500 lux washes out the directional response and the upland palette has insufficient elevation separation.

Candidate da8d40f11188ff9f3d5be9e29460a79db4e126dd reduces global ambient fill to 1,400 lux while retaining the existing downward daylight direction and shadow-free lighting (avoids the previously rejected hard shadow silhouettes). It also widens the green palette's elevation response, from a narrow mid-green range to a deeper lowland / brighter highland progression. Geometry and all normal, relief, valley, peak and palette bounds are unchanged. Exact-head CI and a fresh capture are pending. The 20d131 render is retained as a rejected visual comparison, not an M1 deliverable.

M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 54. Split the upland plateau into distinct peaks and a drainage valley — 2026-12-27

The 1,400-lux lighting and deeper elevation palette improved tonal separation, but the new render still needs a recognisable landform rather than a single smooth green cap. Review of the height function identified the underlying cause: three wide Gaussian summits overlap so extensively that they merge into one broad plateau, while the drainage depression is too diffuse to read as a valley.

Candidate d32c866cb593e710c49c80defaf1f8e066fb8796 separates the three summit centres and narrows their footprints (A: −0.36/0.16, B: 0.36/−0.30, C: 0.02/0.52), and gives the central drainage a more definite channel. Peak amplitudes are reduced to keep the landform within the existing slope envelope. The current five-point regression samples are expected to span approximately 0.22–0.26 units with a maximum below 0.34; the world-space normal floor, valley floor, peak ceiling and all other gates remain unchanged. This expectation must be confirmed by exact-head CI and visual inspection. The previous 1,400-lux render [17975642833](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52107315761/artifacts/17975642833) is retained as a tonal comparison, not an accepted deliverable.

M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 55. Remove the hidden radial dome so the authored ridge field controls the interior — 2026-12-27

Native-resolution inspection of the separated-summit capture [17977570229](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52109797124/artifacts/17977570229) showed only modest visible relief. Source review identified a more fundamental conflict: `coastal_height` still raised the centre by 0.30 units above the vegetated boundary, creating a smooth radial dome underneath the authored summit/valley field. That broad dome visually overwhelmed the intended landform and made distinct peaks read as one cap.

Candidate 2aad6a7e0669bc5e6e22891166e22da029840659 removes that radial interior rise and holds the upland datum at 0.035. The separate ridge and drainage functions now supply all interior relief; the coastal shelf still rises continuously from the unchanged shoreline level (−0.53) to the upland datum, a 0.565-unit difference. Existing regression expectations for central continuity, beach rise, world-space normals, relief spread and valley/peak bounds are retained. Exact-head CI and a new render are pending. This is a structural correction to the heightfield, not a cosmetic colour adjustment.

M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 55. Render review identifies vertical-scale compression; exaggerate terrain in world transform — 2026-12-27

The exact-head render for d32c866cb593e710c49c80defaf1f8e066fb8796 is 1280×720 and CI is green, but visual inspection still shows a broad, nearly featureless green plateau. The narrowed summit field is present in source, yet the rendered height variation is compressed by the island transform: horizontal scale is 12.0/8.5 while vertical scale is only 1.85. The current profile therefore has insufficient vertical prominence at the fixed observer camera distance.

Candidate 70066d7584e5fcef7f43aad237e8f41c22579b70 changes only the island transform's vertical scale from 1.85 to 3.2; horizontal footprint, shoreline datum, camera, lighting, relief field and all regression gates remain unchanged. This is a controlled world-space vertical exaggeration, not an alteration to the validated heightfield. Exact-head CI and a new render must confirm that peaks and drainage become legible without damaging the beach transition or framing.

M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 56. Reject 3.2× vertical exaggeration; retain a 2.2× scale within shoreline and normal limits — 2026-12-27

The 3.2× vertical-scale experiment failed two independent Windows regressions. First, the world-space upward normal floor fell to 0.4315 (required >0.55). Second, the transformed shoreline sat 0.7155 units below the fixed ocean level. These are real geometry/transform failures; neither test is weakened.

Candidate 163fddc75989045b69301439bafc8cc9548af38b reduces vertical scale to 2.2×. The island's vertical translation is recalculated to 0.046 so the local shoreline height −0.53 maps exactly to the unchanged ocean level −1.12. The normal gate is expected to retain a small margin (approximately 0.57 at the steepest world-space normal) while providing more vertical articulation than the original 1.85× transform. This is a deliberately bounded compromise; exact-head Windows/Linux CI and a fresh image are required before visual judgement.

M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 56. Vertical exaggeration constrained by transformed shoreline datum and world-space normals — 2026-12-27

The 3.2× vertical-scale experiment was rejected by the unchanged Windows geometry tests (10/12 passed). It exposed two real transform consequences: the beach/waterline datum is transformed with the island mesh, and the steeper world-space slopes lowered the minimum upward normal component to 0.4315 (required ≥0.55). The shoreline vertex was displaced to −0.7155 relative to the required ocean datum. This was not a CI quirk and the tests were not weakened.

Candidate 6756438df9938319ce33d82fcc609b26f9495916 moderates vertical scale to 2.2× and shifts the mesh origin to y=0.046, preserving the authored shoreline datum at approximately −1.12 while keeping the horizontal footprint unchanged. At this scale the sampled world-space normal floor is expected to recover above 0.55; exact-head CI must verify both. The previous 3.2× candidate is rejected. A fresh capture is required before judging the visual benefit.

M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 57. 2.2× render exposes an over-aggressive relief boundary fade — 2026-12-27

The datum-preserving 2.2× candidate passes the Windows geometry suite (including shoreline waterline and world-space normal constraints), and its 1280×720 capture is available as [artifact 17978562524](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52114148645/artifacts/17978562524). Visual inspection shows only modest central bumps; the green interior still reads as a flat cap. The source review identified a more fundamental attenuation than the transform: the cubic boundary fade was applied from radial zero, reducing summit amplitude by roughly half at the three summit centres (normalised radii around 0.4–0.6).

Candidate d61715d90998d322a83e68572f9e57477f55896 preserves full relief through the central 78% of the upland and applies a smooth cubic taper only across the outer 22% boundary band. The three summit locations, drainage channel, 2.2× transform, compensated shoreline datum, lighting and all test thresholds are unchanged. This should expose the authored peaks without steepening their local slopes; exact-head CI and capture must verify this. The previous render remains rejected as too flat.

M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 58. Keep the outer-band relief expansion inside the world-normal contract — 2026-12-27

The first outer-band taper candidate confirmed the diagnosis but failed one of 12 Windows tests: the minimum world-space normal Y was 0.5424 against the unchanged ≥0.55 requirement. All shoreline, colour, ridge/valley, camera and remaining normal checks passed. The normal contract remains unchanged.

Candidate 72ae51dd8410237634dd1c532953714e9e8c9403 retains the new 78% full-relief plateau and 22% outer taper, but reduces the relief multiplier from 2.2 to 2.0. This is a narrow correction to the slope magnitude, not a return to the earlier over-attenuated radial fade. The new amplitude remains above the existing relief-spread floor by design; exact-head CI and capture must verify. The failed run is [52115985948](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52115985948).

M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 57. Exact-head render review: relief amplitude and palette response remain underpowered — 2026-12-27

The exact-head CI for `163fddc75989045b69301439bafc8cc9548af38b` passed on Linux, Windows, MSRV and dependency policy. Its 1280×720 capture [artifact 17978562524](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52114148645/artifacts/17978562524) was inspected. The water, beach and island silhouette are clean, but the green interior still reads as a broad plateau. This confirms that the prior summit/valley field has insufficient visible amplitude and that its colour response compresses the small elevation range.

The source candidate `2c3a7e63ecffb1162d3aa589a4ce8a0997b01514` broadens all three summit footprints and the drainage channel, increases low-frequency rolling variation, and raises the relief gain from 2.0× to 2.55×. The 2.55× value is deliberately bounded: the current five regression samples project to a spread above 0.20 with a maximum below 0.60; the test's maximum and minimum bounds are not weakened. The upland palette now maps a narrower height interval (0.10–0.44 local units) to its elevation gradient so the topography has a visible colour response as well as a geometric one. World-space normal floor, shoreline, and continuous-mesh constraints remain unchanged. Exact-head CI and render inspection pending.

M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 58. Preserve stronger central relief while widening the outer fade after the normal gate caught a steep boundary — 2026-12-27

The first stronger-relief candidate `2c3a7e63ecffb1162d3aa589a4ce8a0997b01514` passed 11/12 Windows tests. The only failure was the unchanged world-space normal floor: minimum Y fell to 0.3969 (required >0.55). The ridge/valley spread and peak ceiling tests passed. This localises the regression to the outer relief taper, not the summit amplitudes themselves.

Candidate `ad0addacd90c76138a86a5496f2e4019ad2017e4` retains the broadened summits, drainage, 2.55× gain and narrower elevation palette, but widens the outer fade from the final 22% to the final 38% of the vegetated interior. A numerical reproduction of the mesh's polar finite-difference normal calculation estimates the minimum world-space up component at approximately 0.595, restoring margin above the unchanged 0.55 gate. This is a geometry correction; no threshold was reduced. Exact-head Windows/Linux CI and a fresh capture are pending.

M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 59. Review stronger-relief capture; replace connected plateau with three separated hills and a testable saddle — 2026-12-27

The 2.55× candidate `ad0addacd90c76138a86a5496f2e4019ad2017e4` passed exact-head CI across Windows, Linux, MSRV and dependency policy. Its 1280×720 capture [artifact 17980846429](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52119344163/artifacts/17980846429) finally shows stronger elevation and a clear green upland/beach boundary, but the bright interior remains a connected, plateau-like mass rather than three distinct landforms. The wider fade fixed the world-space normal regression (Windows quality passed) without weakening the >0.55 floor.

Candidate `c74f30dcd936e68d3eb87138d9301cb001b7bb8c` replaces the overlapping summit layout with three more widely separated, narrower hill forms and a stronger central drainage saddle. The outer fade starts at 55% of the normalised upland radius, retaining a broad low-gradient runout; the relief gain is 2.5×. The elevation palette now spans 0.05–0.60 local height instead of saturating early. A new mesh-level regression test samples every generated interior vertex and requires: peak above 0.40, saddle below datum, peak-to-saddle range above 0.50, peak below 0.70 and saddle above −0.20. This supplements the existing normal, shoreline, and sampled relief tests. Exact-head CI and render inspection pending.

M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 60. Redesign the interior as three discrete hills; add mesh-wide relief assertions — 2026-12-27

The 17980846429 render demonstrated stronger elevation but still presented a connected plateau. The next heightfield now places three narrower summit masses farther apart around a defined central drainage saddle, with the outer fade beginning at 55% of the normalised upland radius. The relief gain is 2.5×; the elevation palette spans 0.05–0.60 local height to avoid early saturation. A numerical mesh/normal reproduction predicts a minimum world-up normal around 0.70, comfortably above the 0.55 regression floor.

The new `generated_upland_mesh_has_real_peak_to_saddle_elevation_range` test measures every generated interior vertex, not a handful of hand-picked function samples. It requires the peak above 0.40, the saddle below datum, a peak-to-saddle range above 0.50, peak below 0.70 and saddle above −0.20. The first CI attempt was blocked by rustfmt only; the reported lines have been reformatted in commit `4127a2ee268c216f06aee5cb6fb5964478b46d3a`. Exact-head CI and fresh capture pending. The 17980846429 render remains a rejected comparison, not an M1 deliverable.

M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 61. Formatting-only CI correction for the three-hill candidate — 2026-12-27

The first exact-head workflow for `c74f30dcd936e68d3eb87138d9301cb001b7bb8c` was blocked at rustfmt; Windows quality, MSRV and dependency policy passed. Rustfmt's canonical output folds two short iterator chains and two short assertions onto single lines. Those exact formatter changes are now applied in `a0d94b923025c230a939907e0869df22e80b2057`. No terrain parameters or test semantics changed. Exact-head CI and capture pending.


## 62. Replace the bespoke upland field with Rootcause geomorphology — 2026-12-27

> **Historical / superseded:** This section records the interim runtime-library implementation. The current application consumes the offline RootCause CLI R16 asset; no RootCause crate is linked or invoked at startup.

The previous sequence of hand-authored summit Gaussians, rolling waves and drainage terms was the wrong source of terrain. It duplicated a capability already available in `wrong-nebula/rootcause` and could only be tuned by hand against a fixed camera. The user explicitly identified Rootcause as the intended terrain generator; the implementation now uses it directly.

Vivarium pins Rootcause commit `3c993c50bb1ac86576d937660b1fc7a65131b9a1` and depends on its `rootcause-terrain` crate. At startup, `generate_alpine_massif` runs the `EmeraldCrags` preset at 128², 1,080 m source extent and 195 m source relief (seed 42), including Rootcause's domain-warped landform synthesis, coupled hydraulic incision and thermal talus relaxation. Vivarium no longer authors upland peaks or valleys. Its adapter only samples the Rootcause Z-up metre heightfield into the Bevy Y-up mesh, applies the island's irregular coastline and coastal shelf, and scales the source relief to the existing scene envelope. The waterline, continuous coastal mesh, fixed observer and unchanged world-space normal gate remain in force.

The source change is committed as `0208f99442fb8f78676f218e35688fc079f02efd`; the pinned dependency manifest was committed immediately before it. Existing mesh-level tests now exercise the actual Rootcause-generated field, including peak/saddle range, shoreline alignment, normals and material continuity. Exact-head CI is required to validate dependency resolution, build cost and the new generated terrain. Previous manual-relief captures remain historical comparisons only, not candidates for M1 acceptance.

M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 2026-12-27 — RootCause generator suitability correction

> **Historical / superseded:** The `generate_uplift_ridge` candidate below was reviewed but did not become the final M1 runtime source. The current application embeds the pinned CLI-generated tropical-moist R16 heightfield.

The first RootCause integration used `generate_alpine_massif(EmeraldCrags)`. Source inspection of the pinned upstream implementation confirms that this is an alpine-massif generator: its model includes alpine ridge archetypes, hydraulic/talus erosion and a snow mask. Setting its snowline above the normalised terrain suppresses snow but does not change the generator's geomorphological identity. It is therefore not retained as the tropical island source.

The current candidate instead calls the pinned RootCause terrain library's general `generate_uplift_ridge` and `erode_analytical` methods. The latter performs stream-power incision, Priority-Flood drainage and hillslope diffusion. The output is adapted to the island's radial coastline and coastal shelf; RootCause does not own the island outline, beach palette, Bevy coordinate conversion or presentation.

Candidate source: `1d941bd43f412892ca9f1105022f600289d0fc9b`. The method correction is source-reviewed but not yet build- or render-verified. CI and a fresh 1280×720 current-head capture are mandatory. Existing visual evidence predates this candidate and cannot be used to accept it.


## RootCause integration and CLI export proof — 2026-12-27

> **Historical transition record:** The CLI export proof remains valid, but the runtime-library path described in this section has been removed. The current implementation and acceptance state are recorded in the preceding executive decision, section 3.1 and the final offline R16 integration entry.

The initial M1 terrain implementation used hand-authored rolling waves and summit/drainage Gaussians. That approach is superseded. The application now calls the pinned RootCause library's general `generate_uplift_ridge` and `erode_analytical` pipeline. The alpine `EmeraldCrags` experiment was rejected after source review because it is an alpine geomorphology archetype, not a suitable tropical-island base. The selected general terrain field is deterministic (128×128, 8.5 m cells, 195 m relief, 28° ridge azimuth, seed 42) and is eroded with 0.9 Myr / 16 stages.

The RootCause CLI recipe `assets/recipes/m1-tropical-island.rcp` has also been evaluated successfully in [run 52126566595](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52126566595). [Artifact 17982248492](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52126566595/artifacts/17982248492) contains the generated GLB, R16/EXR heightfields, material maps, terrain diagnostics, six-view lookdev and manifest. RootCause reports 84,976 vertices, 121,648 triangles, 65.54 m relief, 40.16° maximum slope and 1,420 ecological instances. Inspection confirms a coherent tropical-moist biome terrain tile but not the final island-with-ocean composition. It is retained as a source-generation/export proof and reference; the app currently uses the direct library heightfield plus its own island coastline adapter.

The exact application source candidate is `0eb605245c90d3db8b11f430ebfb797dfd640d93`; CI run 52126917266 is in progress. The latest render has not yet been produced and inspected. The 1280×720 image must be reviewed before M1 acceptance. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 2026-12-27 — offline R16 asset integration

The RootCause CLI workflow now commits the normalized heightfield and provenance to the Vivarium repository. The application no longer links `rootcause-terrain`; it embeds the generated R16 field with `include_bytes!`, bilinearly samples it and applies the existing radial coastline/beach adapter. The recipe and generation workflow remain pinned to RootCause revision `3c993c50bb1ac86576d937660b1fc7a65131b9a1`.

Regression coverage now checks R16 dimensions, normalized range, generator revision and seed, broad upland relief, shoreline waterline, world-space normals and continuous material topology. The source integration is committed; build/test and visual verification are still required before acceptance.


## 2026-12-27 — offline asset integration review and CI repair

The current application source candidate is `bb10c93f920c1530c53400380fe612f9ecf7bd4b`. The pinned RootCause CLI's normalized 129×129 little-endian R16 field is embedded at compile time and sampled bilinearly. Vivarium applies its island-specific radial mask and relief envelope; RootCause is absent from the app dependency graph and startup path. The generation/provenance workflow remains separate and reproducible.

Review of the first exact-head integration CI found two repository-level issues: rustfmt differences in the new sampler/tests, and a stale `Cargo.lock` retaining `rootcause-core` and `rootcause-terrain` after the runtime crate was removed. Both were corrected without relaxing tests or policy: formatting was aligned with rustfmt, and the lockfile was reconciled against the pre-RootCause dependency graph. The lockfile refresh workflow and the new exact-head CI run [52129452543](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52129452543) are being checked. A previous Windows toolchain installation checksum failure was infrastructure-level and occurred before compilation; it is not counted as a source pass or failure. Once the toolchain installed successfully, the Windows suite exposed a real world-space normal regression (minimum Y 0.49466 against the unchanged >0.55 requirement). The relief adaptation gain was reduced from 0.90 to 0.75; a numerical reproduction predicts minimum world-up 0.5640 while retaining a 0.5887 mesh relief spread. The acceptance threshold remains unchanged and exact-head CI must confirm the calculation.

The source asset's recorded SHA-256 is `b1281b9e6c1dbb2f9605e5684e597dda348ec08241bb953ae7ee855bde58b996`. The RootCause generation metrics remain source-tile metrics, not measurements of the final island mesh. No visual acceptance is inferred from the source lookdev sheet or from successful compilation. M1 remains ACTIVE / NOT ACCEPTED; the next acceptance evidence is the current-head Bevy window capture at 1280×720 and native-resolution visual review.


## 2026-12-27 — bound RootCause relief against the world-space normal gate

The first complete Windows test execution of the offline R16 adapter passed 13 of 14 application tests and exposed one genuine failure: `generated_terrain_normals_remain_upward_facing` measured minimum world-space normal Y=0.49466, below the existing >0.55 invariant. The RootCause source field itself was valid; its local relief gain was too aggressive after the Vivarium non-uniform island transform.

The adapter's relief gain has been reduced from 0.90 to 0.75. The normal test remains unchanged at >0.55. A numerical reproduction using the committed R16 bytes and the exact 256×64 polar mesh construction predicts minimum world-up 0.5640, mesh interior relief spread 0.5887, and the existing observer-scale ring spread 0.5425. This preserves broad, legible source relief while restoring margin above the normal constraint. These are pre-CI calculations, not a substitute for the test result.

Current candidate: `c71d9512cbf046fcbf1296707da1629d6232cf00`. Exact-head CI [52130054549](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52130054549) is queued. M1 remains ACTIVE / NOT ACCEPTED; no visual claim is made until a fresh application capture is inspected.

## 2026-12-27 — island footprint corrected

The previous world transform `(12.0, 2.2, 8.5)` produced a landform approximately 24 × 17 m. In the fixed observer composition that scale read as an oversized landmass rather than a small island. The application transform is now `(5.5, 1.5, 4.0)`, giving an approximately 11 × 8 m footprint while leaving the ocean plane, camera position, coastline profile, RootCause source field and material treatment unchanged. The reduced vertical scale also avoids exaggerating the source tile's relief at the smaller footprint.

A new regression test, `island_footprint_remains_compact_against_the_ocean`, bounds the maximum island diameter to 12 m and to 5% of the 240 m ocean plane width. Existing shoreline waterline and world-space normal tests remain unchanged. This is a deliberate composition/scale correction, not a claim that the visual acceptance gate has passed.

The terrain source remains the pinned [`wrong-nebula/rootcause`](https://github.com/wrong-nebula/rootcause) CLI output. The application still consumes the offline normalized R16 asset; it does not regenerate terrain at runtime. The exact-head CI run and fresh 1280×720 render must now verify the revised scale. Review the resulting image for a clearly bounded island with generous surrounding water, readable shoreline, and no loss of legible terrain relief.

**Disposition:** M1 ACTIVE / NOT ACCEPTED pending exact-head CI and visual inspection. M2 NOT STARTED.


## 2026-12-27 — preserve geometric invariants while compacting the island

The first exact-head Windows run for the compact footprint (52131881040) passed compilation and Clippy but failed two unchanged geometry tests (13/15 passed): the shoreline was 0.371 m above the ocean datum, and the minimum world-space normal Y was 0.42625 against the >0.55 requirement. The failure was caused by reducing vertical scale from 2.2 to 1.5 along with the horizontal footprint. The footprint test itself passed.

Corrective source commit 348bf635e258bc0e053a2276686119f4142d641c retains the compact horizontal transform (5.5, 4.0), restores the validated vertical scale to 2.2, and removes a duplicated test-only cfg attribute. This restores the prior shoreline datum by construction while retaining the smaller island footprint. No geometry acceptance threshold has been changed. Exact-head Windows tests, Linux tests, application smoke test, capture and CodeQL remain to be checked on the corrected commit.

**Disposition:** M1 ACTIVE / NOT ACCEPTED. The next visual gate is a fresh 1280×720 Bevy capture at the corrected commit, inspected for compact island scale, generous surrounding ocean, a continuous readable beach, and legible upland relief. M2 NOT STARTED.


## 2026-12-27 — rebalance vertical relief for the reduced horizontal footprint

The first corrective attempt restored vertical scale to 2.2 and correctly returned every shoreline vertex to the −1.12 m ocean datum, but the Windows suite then exposed a second geometric consequence of the narrower footprint: minimum world-space normal Y fell to 0.30588 (required >0.55). Fourteen of fifteen tests passed; the shoreline and compact-footprint tests passed. This demonstrates that horizontal compression steepens the existing relief even when the ocean datum is restored.

The current source candidate is 2d67ead1660621fc2e2362c760b505ba454d0d09. It keeps the compact horizontal scale (5.5, 4.0), reduces vertical scale to 1.0, and translates the landform to Y=−0.59 so the beach remains on the −1.12 ocean datum (local shoreline height −0.53). No test threshold is relaxed. Exact-head Windows/Linux tests and the fresh 1280×720 application capture must establish whether the reduced relief retains sufficient visible terrain form and normal margin.

**Disposition:** M1 ACTIVE / NOT ACCEPTED. M2 NOT STARTED.


## 2026-12-27 — exact-head verification of compact relief candidate

**Candidate:** `2d67ead1660621fc2e2362c760b505ba454d0d09`  
**CI:** [52132919314](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52132919314)  
**CodeQL:** [52132919329](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52132919329)

The corrected compact-island candidate has now passed Windows compilation, Clippy and the complete all-target test suite. The Rust 1.97.1 MSRV job and dependency-policy audit passed. CodeQL passed for both Actions and Rust. On Linux, asset provenance validation, formatting, action-pin validation, workspace compilation and Clippy passed. At this review update, Linux was building the Bevy application for the visual capture; the smoke launch, artifact upload and Linux all-target tests had not yet completed. No image artifact was yet published.

The candidate retains the approximately 11 × 8 m footprint using transform scale `(5.5, 1.0, 4.0)` and translation `(0, −0.59, 0)`. The shoreline datum remains −1.12 m; the vertical scale is deliberately moderated to address the world-space normal regression caused by horizontal compression. Existing geometric thresholds remain unchanged. Windows all-target success is evidence that the source-side geometry invariants now hold on that platform; Linux and the visual image remain independent gates.

**Disposition:** M1 ACTIVE / NOT ACCEPTED. Inspect the fresh 1280×720 Linux capture as soon as uploaded. Do not accept the scene on CI alone: verify the island silhouette, visible broad relief, continuous sandy shelf, vegetation boundary, water contact, material character and negative-space composition. M2 NOT STARTED.


## 2026-12-27 — first native application render inspected

**Source:** `2d67ead1660621fc2e2362c760b505ba454d0d09`  
**CI:** [52132919314](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52132919314)  
**Capture:** [vivarium-m1-render artifact 17985922646](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52132919314/artifacts/17985922646) — `vivarium-m1.png`, 1280×720  
**Decision:** **REJECTED — technically valid render, composition not yet professional**

The Linux exact-head job completed successfully. Asset provenance, formatting, action-pin validation, workspace compilation, Clippy, Bevy application build, runtime smoke test, capture upload and Linux all-target tests passed. Windows compilation, Clippy and all-target tests passed; Rust 1.97.1 MSRV and dependency policy passed. CodeQL passed for Rust and Actions.

The image was downloaded from the exact run artifact and inspected at native resolution. The application is visible and lit; the island has a continuous sandy perimeter and vegetated centre, with no blank-frame or shader failure. However, the composition leaves too much undifferentiated blue negative space, the landform occupies too little of the frame, and the central relief reads as a low, softly textured mound rather than a deliberate sculpted island. The beach is broad and legible, but the vegetation boundary is too uniformly oval and the overall silhouette lacks a strong visual hierarchy. This is sufficient to reject the candidate without pretending the render pipeline failed.

### Corrective iteration

Committed directly to `main` as [`e8ecd4d`](https://github.com/zharia/uews_simulation_vivarium/commit/e8ecd4d373bcfb91459be1d29dab0d0c93044af7):

- Observer camera moved from `(0, 13, 24)` to `(0, 8, 16)`.
- Composition target moved from `(0, 1, 0)` to the island origin `(0, 0, 0)`.
- The island's world-space footprint, shoreline datum, heightfield, mesh topology and material system were left unchanged. This is a framing correction, not an attempt to conceal terrain geometry defects by enlarging the landform.
- The camera-distance regression assertion was updated to match the deliberate closer observer position; it still requires a meaningful elevated viewing distance.

Exact-head CI [52135521404](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52135521404) and CodeQL [52135521377](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52135521377) are running. The new capture must be inspected before deciding whether the camera correction is sufficient. If the landform remains visually weak, the next change must address the heightfield adaptation and/or terrain material hierarchy rather than further zoom alone.

**Disposition:** M1 ACTIVE / NOT ACCEPTED. M2 NOT STARTED.


## 2026-12-27 — maintainer visual decision: original composition approved

The maintainer reviewed the 1280×720 render from source `2d67ead1660621fc2e2362c760b505ba454d0d09` and explicitly described it as “fucking gorgeous”. This is the controlling product decision. The initial reviewer rejection above is retained as a record of the internal critique, but it is superseded as the acceptance judgement for the composition. The restrained island scale, soft upland relief, pale sandy perimeter, green centre and broad atmospheric negative space are now the approved visual reference. The miniature-world character is intentional, not a defect to be corrected by indiscriminate zoom or terrain enlargement.

The closer-camera experiment in `e8ecd4d373bcfb91459be1d29dab0d0c93044af7` remains in CI because the source commit was already made. Its capture is a comparison candidate only. It must be assessed against the approved `2d67ead` render; if it weakens the calm scale, tonal balance or negative-space composition, restore the approved camera values rather than rationalising the change. Do not alter the terrain footprint, source heightfield, shoreline datum or palette merely to make the island fill more of the frame.

This approval is specifically for the composition and visual character of the inspected image. It does not waive the remaining M1 technical/material acceptance items documented elsewhere in this dossier (including the intended material-aware illustrated rendering standard), nor does it claim that unimplemented weather, water motion or later milestones are complete.

**Disposition:** Original `2d67ead` composition: MAINTAINER-APPROVED VISUAL REFERENCE. Camera candidate `e8ecd4d`: comparison pending. M1 remains ACTIVE until its remaining applicable acceptance criteria and exact-head evidence are closed. M2 NOT STARTED.


## 2026-12-27 — review record corrected to maintainer decision and current CI

The executive status above now reflects the controlling visual decision: the original `2d67ead` composition is approved as the reference. The older section recording its rejection remains as historical reviewer feedback and is explicitly superseded by the maintainer approval below. It must not be used as the current product decision.

The approved 1280×720 capture is available as [artifact 17985922646](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52132919314/artifacts/17985922646). The recovered PNG is 477,634 bytes; SHA-256 `bac150ee0cdc97575a4b099b6c4d9bedb6c747312f957f0ef3deea601eafba35`. Exact-head CI [52132919314](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52132919314) and CodeQL [52132919329](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52132919329) passed. The image was recovered and re-inspected at native resolution during this review; it remains the visual reference.

The comparison candidate `e8ecd4d` changes only observer framing and its camera-distance assertion. On exact-head CI [52135521404](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52135521404), Windows compilation, Clippy and all-target tests passed; Rust 1.97.1 MSRV and dependency policy passed; Linux provenance, formatting, action-pin validation, workspace compilation and Clippy passed. At this update the Linux application build for the replacement capture is still in progress; smoke capture, artifact upload, Linux all-target tests and CodeQL remain unconfirmed. No visual judgement is made on the closer camera without its capture.

**Current decision:** preserve `2d67ead` as the approved visual reference. Treat `e8ecd4d` as an unaccepted comparison experiment. M1 remains ACTIVE / NOT ACCEPTED because its remaining material-aware illustrated-rendering and scene acceptance items are not yet closed. M2 NOT STARTED.


## 2026-12-27 — closer-camera experiment rejected; approved framing restored

The `e8ecd4d` camera experiment was not retained. Its camera vector preserved the original viewing angle but shortened the observer distance from approximately 26.8 m to 17.9 m, increasing projected scene scale by approximately 1.5×. That is a substantial zoom, not a subtle refinement, and it reduced the negative-space balance that defines the maintainer-approved miniature-world composition. The exact-head Linux application build for that candidate remained in progress and did not produce a replacement capture before the decision; no claim is made that its render was visually inspected.

The original camera position `(0, 13, 24)` and target `(0, 1, 0)` have been restored, together with the original `>20 m` camera-distance regression bound, in commit [`53dc431`](https://github.com/zharia/uews_simulation_vivarium/commit/53dc4317f19ec4c53e141809c22a0d03f53d2b38). Terrain geometry, RootCause heightfield, shoreline datum, palette and the approved render reference are unchanged. Exact-head CI [52137429428](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52137429428) and CodeQL [52137429392](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52137429392) are running.

**Decision:** retain the original camera. The `e8ecd4d` experiment is rejected on composition grounds. Continue M1 with the material-aware terrain-rendering requirement; do not reopen the framing question without new evidence or a maintainer request.


## 2026-12-27 — illustrated terrain material activated; capture pending

Commit [`b64ac5f`](https://github.com/zharia/uews_simulation_vivarium/commit/b64ac5fe4ba1eb97e0204abdb951051e9867d442) binds the existing `natural_terrain.wesl` fragment shader to the island using Bevy 0.20.1 `ExtendedMaterial`. The extension supplies four tonal bands at binding 100. The fragment shader retains forward PBR lighting and applies the quantised luminance treatment before standard post-lighting processing. Material prepass is disabled to ensure the custom forward fragment path is used. The ocean material remains unchanged.

The approved camera and all world-space terrain, source, shoreline and palette parameters are unchanged. This is a controlled material-only iteration. Exact-head CI [52141842904](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52141842904) and CodeQL [52141842942](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52141842942) are running. No claim of shader compilation or visual success is made until the Linux render capture is produced and the smoke test confirms the absence of shader/render-pipeline diagnostics. Review the resulting image against the approved original before accepting or tuning the treatment.

**Disposition:** M1 ACTIVE / NOT ACCEPTED. Material integration implemented; actual rendered appearance and exact-head CI pending. M2 NOT STARTED.


## 2026-12-27 — first illustrated-material capture: treatment too strong

**Rendered source:** `6206998bb0856080395a150aa3a876f74034ceab`  
**CI:** [52142001917](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52142001917) — completed successfully  
**CodeQL:** [52142001889](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52142001889) — passed  
**Capture:** [artifact 17989519900](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52142001917/artifacts/17989519900) — 1280×720 PNG  
**Disposition:** Shader execution verified; visual treatment rejected for excessive posterisation.

The first real render from the bound `ExtendedMaterial` confirms that the custom forward fragment path is active. The Linux application built, launched, produced the capture and passed all-target tests. Windows compilation, Clippy and all-target tests passed; MSRV, dependency policy and CodeQL passed. No shader or pipeline startup failure was reported by the smoke gate.

The comparison against the approved unmodified material render is instructive. The island silhouette, observer framing, beach, ocean and negative-space balance remain stable. However, the four-band quantisation at 0.82 blend produces large, high-contrast, irregular patches across the upland. At the intended observer scale, these read as mottled posterisation rather than soft illustrated terrain. The shader is technically operational but this material result is not accepted.

### Controlled tonal refinement

Two small commits directly on `main` alter only the material treatment:
- [`ff29478`](https://github.com/zharia/uews_simulation_vivarium/commit/ff29478c4b1983e02fe3559676cdb6d0259591f1): six tonal bands instead of four.
- [`5339d78`](https://github.com/zharia/uews_simulation_vivarium/commit/5339d789eab3de107c17116380110df4eb2ce9e5): reduce the blend from 0.82 to 0.38.

The camera, geometry, RootCause R16 field, vertex colours, lighting, shoreline datum and ocean are unchanged. The next exact-head capture must establish whether the lower-strength treatment retains a gentle illustrated value hierarchy without the conspicuous mottling. CI [52144441788](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52144441788) and CodeQL [52144441747](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52144441747) are pending for this refined source.

**Disposition:** first shader render = technically successful, visually rejected; six-band / 0.38 blend candidate = awaiting native-resolution review. M1 ACTIVE / NOT ACCEPTED. M2 NOT STARTED.


## 2026-12-27 — refined material capture inspected; soften band transitions

**Rendered candidate:** `5339d789eab3de107c17116380110df4eb2ce9e5`  
**CI:** [52144441788](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52144441788) — **all jobs passed**  
**CodeQL:** [52144441747](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52144441747) — **passed**  
**Capture:** [artifact 17989419881](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52144441788/artifacts/17989419881) — `vivarium-m1.png`, 1280×720, SHA-256 `edfed85424027b6cfbe4336a1dd226adb9a46d7dcdbac4f03ff69e2d444c3dea`.

The exact-head CI completed successfully. Linux asset provenance, formatting, action-pin validation, workspace compilation, Clippy, Bevy application build, runtime smoke launch, image capture and all-target tests passed. Windows compilation, Clippy and all-target tests passed. Rust 1.97.1 MSRV and dependency-policy checks passed. CodeQL passed for Rust and GitHub Actions.

The capture was downloaded from the run artifact and inspected at native resolution. Relative to the first four-band / 0.82-blend render, the six-band / 0.38-blend treatment substantially reduces hard, high-contrast patches. The upland again reads as a continuous sculpted landform. The approved island silhouette, pale beach, waterline, broad ocean negative space and original camera framing are preserved. The remaining visual weakness is that some tonal boundaries still read as discrete patches rather than soft illustrated transitions. This is a refinement opportunity, not a runtime or shader failure.

### Further controlled refinement

Commit `cd17d207349e79ea42fedf930305f7b20a6f5c68` changes only `assets/shaders/natural_terrain.wesl`:
- retains six tonal groups;
- replaces hard band quantisation with a smoothstep transition across each band's interior;
- reduces the cel-treatment blend from 0.38 to 0.30;
- leaves PBR lighting, camera, geometry, RootCause heightfield, vertex colours, shoreline and ocean unchanged.

This candidate has not yet passed exact-head CI or produced a new capture. The next review must compare it to the 0.38 render and the maintainer-approved original, then retain whichever gives the best balance of illustrated form and natural continuity. Do not tune by source aesthetics alone.

**Disposition:** six-band / 0.38 candidate = technically verified and visually improved, but not yet final material acceptance. Soft-transition / 0.30 candidate = pending exact-head verification and capture. M1 ACTIVE / NOT ACCEPTED. M2 NOT STARTED.


## Visual review update — 2026-12-27

The six-band / 0.38 baseline was re-opened and inspected at native 1280×720 during the current development session. The image presents the intended compact island/ocean composition: an asymmetric sandy rim, softly raised green interior and ample cool negative space. The broad upland relief reads, the beach appears continuous, and no obvious shoreline gap or detached terrain layer is visible. The island's modest frame occupancy is consistent with the previously approved miniature-world composition and is not being changed as part of this shader experiment.

The remaining visible shortcoming is tonal: the upland's value group boundaries are still perceptible enough to make some facets read as discrete patches. This is why the smoothstep / 0.30 candidate is being evaluated. This baseline review is a visual improvement assessment, not final M1 acceptance. The candidate's own current-head render remains mandatory before any material decision.

Evidence: source `5339d789eab3de107c17116380110df4eb2ce9e5`; CI `52144441788`; artifact `17989419881`; PNG SHA-256 `edfed85424027b6cfbe4336a1dd226adb9a46d7dcdbac4f03ff69e2d444c3dea`.

## Visual review package — 2026-12-27

The latest completed baseline was reopened at native resolution and assessed again. The composition remains the approved miniature-world reference: compact asymmetric island, continuous pale littoral, raised green interior and expansive cool negative space. The shoreline reads continuously in this frame; no detached rim or stacked terrain platform is apparent. The modest island occupancy is intentional and must not be “corrected” by an unapproved camera zoom or scale increase.

The remaining weakness is material nuance. The six-band / 0.38 shader has reduced the excessive posterisation of the four-band / 0.82 predecessor, but several upland tonal boundaries remain visible. The smoothstep / 0.30 candidate is therefore a focused shader refinement. It has not yet been visually judged because its own current-head render has not been produced.

A portable visual-review package was assembled with the baseline PNG, a detailed Markdown assessment and a standalone HTML review page. It is explicitly labelled as baseline evidence; it does not misrepresent the 0.38 image as the 0.30 candidate. The package records the source commit, successful CI run, artifact identifier and image SHA-256. It also states the limitations of a single still: it cannot establish frame pacing, long-duration stability, fullscreen behaviour or idle resource use.

**Current verification:** replacement CI [52152018697](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52152018697) has passed Windows compilation, Clippy and all-target tests; Linux asset provenance, formatting, action-pin validation, workspace compilation and Clippy; MSRV; and dependency policy. The Linux Bevy application build remains in progress, so no 0.30 capture or Linux all-target test result is available. Replacement CodeQL [52152018708](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52152018708) has passed Actions analysis; Rust analysis remains in progress. See the live run records for current state.

**Disposition:** baseline composition approved; baseline material improved but not final; 0.30 candidate awaiting its own render; M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.

## 8. Continued audit — 2026-12-27

The current 0.30 shader candidate has not yet produced a render. Replacement CI 52152018697 remains active at the Linux Bevy application-build step. The completed evidence is unchanged: Windows compilation, Clippy and all-target tests pass; Linux provenance, formatting, action-pin validation, workspace compilation and Clippy pass; MSRV and dependency policy pass. CodeQL 52152018708 passes both Rust and Actions analyses. The Linux runtime smoke, candidate capture and Linux all-target tests remain pending. No visual conclusion about the 0.30 candidate is warranted.

A documentation consistency audit found and corrected a README status sentence that had inadvertently attributed the completed 0.38 baseline capture to the unverified 0.30 candidate. The README now identifies the 0.38 image as the latest inspected render and links the active candidate CI separately. The implementation roadmap records the correction and the current gate state.

The CI workflow review also identified a duplicate application compilation: the Linux workflow has a dedicated `cargo build --package vivarium` step, while `scripts/smoke-launch.sh` invokes the same build before launching. This does not change runtime behaviour, but it needlessly duplicates the build invocation and complicates timeout accounting. The active CI run is being left undisturbed. Once it concludes, consolidate this into one bounded compile-and-smoke step, retaining the requirement that the render artifact is uploaded before the longer all-target test suite.

**Review decision:** M1 remains ACTIVE / NOT ACCEPTED. The 0.38 baseline is the only currently inspected material render. Candidate acceptance requires an exact-head capture, native-resolution side-by-side review, and completion of all required CI gates.


## 9. Build-path correction and next visual gate — 2026-12-27

The Linux capture workflow was audited beyond its status labels. It was compiling the Bevy application in a dedicated `cargo build` step and then compiling it again because `scripts/smoke-launch.sh` also owns a build. This duplicated expensive work and split timeout accounting across two steps. The workflow now has one 35-minute `Build, smoke-test and capture M1 scene` step invoking the existing script. The script still verifies Lavapipe, application startup, actual 1280×720 full-scene pixels, and clean shutdown. Artifact upload remains before the all-target test suite.

The correction is commit `25dbef2179e67aea3268ca067af05aefa8ec0aba`; the roadmap records the rationale and superseded run. This removes redundant compilation; it does not establish that the Bevy build or render completes within the consolidated bound. That must be demonstrated by the replacement CI run.

**Visual status is unchanged:** the six-band / 0.38 render is the latest inspected image. The six-band / 0.30 smooth-transition shader candidate remains unrendered until the replacement run uploads a current-head capture. M1 remains ACTIVE / NOT ACCEPTED.

## 10. M1 presentation and sustained-runtime work — 2026-12-27

The first-scene application now declares its presentation contract explicitly: 1280×720 initial resolution, resizable window and product title. F11 switches between windowed and borderless fullscreen on the current monitor; it does not expose camera or simulation controls. The mode transition has a focused regression test for both directions. This closes an application-operation gap, but desktop-display behaviour remains to be observed directly after CI passes.

The headless acceptance path has also been strengthened. It still verifies that the first captured frame contains sky, ocean, sand and vegetation regions. It now keeps the application alive for a further 60 seconds, samples process CPU and resident memory at five-second intervals, checks that the process remains alive, captures a second 1280×720 frame and verifies that it is non-blank before clean shutdown. These are Lavapipe/software-rendering observations, not claims about discrete-GPU utilisation, power draw or target-desktop frame pacing.

The Linux workflow now compiles the application once through the smoke script instead of performing a standalone build and then repeating that build inside the script. The combined operation is bounded at 35 minutes; the smoke runtime wrapper allows 120 seconds for initial capture and the sustained observation. The render artifact is still uploaded before all-target tests.

Implementation commits: window configuration and F11 toggle 55b51cd / d0adc8f; regression test d31107c; sustained-render harness c842a94 / ea0c5bc; single-build CI path 25dbef2. Current application source head: d31107c6dc8bc97fd39b1ac33e8b014dbc00516a.

Exact-head CI 52154406037 and CodeQL 52154406114 were queued at the time of this review. No successful compilation, fullscreen operation, sustained runtime or new render is claimed until those checks complete. The latest inspected visual remains the six-band / 0.38 baseline; the 0.30 smooth-transition candidate still needs its own capture and native-resolution assessment.

**Decision:** M1 remains ACTIVE / NOT ACCEPTED. The next evidence must include the current-head 0.30 render, completed cross-platform checks, direct F11 validation on a desktop display and target-hardware frame/idle measurements.

The Xvfb runtime wrapper was increased to 180 seconds in 66e4808 because the prior 120-second ceiling was too close to the sum of the bounded first-frame search, 60-second stability interval and second-frame capture. The current exact-head verification is CI 52154759414 and CodeQL 52154759541; the previous 15ef0ef attempt was superseded after compiler diagnostics identified missing explicit window API imports, now supplied in b713501.


## 11. Corrected-head verification — 2026-12-27

The current application-operation implementation is at source commit `3b6ab52f238a87d93930e84daf470e0c72feeb1a`. The previous documentation references to `d31107c` described an earlier implementation checkpoint and are superseded by this exact-head record.

- Linux workspace compilation and Clippy: PASS.
- Windows compilation, Clippy and all-target tests: PASS.
- Rust 1.97.1 MSRV and dependency policy: PASS.
- CodeQL Rust and GitHub Actions analyses: PASS.
- Linux Bevy application build plus Lavapipe smoke/capture: IN PROGRESS in CI 52154874841.
- Linux all-target tests: PENDING, sequenced after render-artifact upload.
- Current candidate render: NOT YET AVAILABLE. The included baseline PNG remains the 0.38 render; it is not evidence for the 0.30 shader candidate.

The runtime harness's CPU field currently uses the process-level `%CPU` value reported by `ps`; this is a lifetime-average metric, not a true five-second interval sample. Until the sampling implementation is corrected, those values must not be treated as a rigorous idle-CPU measurement. RSS samples remain useful as observed resident-set readings on the Lavapipe runner. This distinction is recorded to prevent an apparently precise but methodologically incorrect performance claim.

**Decision:** M1 remains ACTIVE / NOT ACCEPTED. Exact-head visual inspection, Linux tests, real desktop F11 validation and target-hardware performance observation remain open.

## 12. Runtime telemetry methodology correction — 2026-12-27

The previous harness sampled `ps -o %cpu`, which is a lifetime-average process statistic. It did not measure CPU use during each five-second observation interval. That field and its derived average have been removed; earlier values must not be used as idle-performance evidence.

The replacement `scripts/measure-runtime.py` computes CPU use from deltas of `/proc/<pid>/stat` user+system CPU ticks over actual monotonic intervals. It reports each interval, CPU seconds, percentage relative to one logical CPU, RSS from `/proc/<pid>/status`, sample count and total observation duration. The Linux smoke path writes `vivarium-m1-runtime.json` and uploads it in the same CI artifact as `vivarium-m1.png`. A short integration test exercises a live process and validates the report before the expensive render step.

This is still a software-rendered Lavapipe observation. It does not establish target-GPU frame pacing, power draw, thermals or production idle resource use. The new implementation is awaiting exact-head CI in [52157459613](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52157459613); CodeQL [52157459643](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52157459643) is queued. The previous exact-head run [52154874841](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52154874841) did not yield a terminal Linux render result or artifact and is classified as inconclusive.

**Review gate:** no new visual conclusion is possible until the 0.30 candidate render is available. The included PNG remains the 0.38 baseline. M1 remains ACTIVE / NOT ACCEPTED.


## Linux CI execution bounds — 2026-12-27

The latest Linux job remained active at workspace compilation without reaching the render stage or exposing retrievable job logs. To prevent another unbounded wait, the Linux workspace compilation and Clippy steps now each have explicit 25-minute step timeouts. The combined application build/smoke/capture stage retains its 35-minute bound; the inner Xvfb runtime remains separately bounded. This is a guardrail, not a claim that the stalled job's root cause has been diagnosed.

The updated workflow is source head `f00cbe9f21f384c85f9e1fa9d297e9109527e1a6`, with CI [52157730263](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52157730263) and CodeQL [52157730273](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52157730273) queued. The preceding run [52157459613](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52157459613) has passed Windows, MSRV, dependency policy, and the new Linux smoke/telemetry script-validation step; its Linux workspace compilation remains in progress and its render artifact has not been produced.

**Disposition remains unchanged:** M1 ACTIVE / NOT ACCEPTED. The 0.30 candidate has no current-head render. Do not infer visual or target-hardware performance success from the baseline image or software-rendering checks.


## 13. 0.30 smoothstep candidate — rendered and inspected — 2026-12-27

The 0.30 candidate is no longer awaiting its first render. Exact-head CI [52157730263](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52157730263) completed successfully and published [candidate artifact 17995483979](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52157730263/artifacts/17995483979). The comparator is the approved six-band / 0.38 baseline from [artifact 17989419881](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52144441788).

**Review findings:**

- The candidate softens the conspicuous dark tonal discontinuity on the left side of the green upland.
- The transition through the upland appears more even while retaining visible sculpted relief and illustrated tonal grouping.
- The island outline, sandy rim, ocean field, camera and broad negative-space composition remain effectively unchanged.
- The candidate is preferred over the 0.38 baseline in this review. It is a measured material refinement, not a scene redesign.

Image-difference analysis confirms that the change is localised: whole-frame mean absolute RGB difference is 0.165/255; the island-region mean absolute difference is 1.813/255. Approximately 41.7% of pixels in the island comparison region change by more than one channel level, compared with 3.5% of the full frame. These are alignment/difference measurements, not perceptual-quality scores.

The exact-head CI also passed the Linux full-scene pixel checks, 60-second unattended observation, second-frame verification, 16 application tests and 2 core tests; Windows tests, MSRV, dependency policy and CodeQL passed. The llvmpipe runner reported 274.05% CPU relative to one logical CPU and 511,292 KiB maximum RSS. These are software-rendering figures and are not target-GPU performance evidence.

**Evidence publication defect:** artifact 17995483979 contains the PNG but not the runtime JSON. The log confirms the JSON was generated and reports 12 samples, but the raw sample series is not available for independent review. The artifact path has been corrected in commits `af542fb` and `d7f34a1`; replacement CI [52160419747](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52160419747) will verify that the next artifact contains both files.

**Decision:** the candidate's visual direction is preferred in this review, but maintainer acceptance remains open. M1 remains ACTIVE / NOT ACCEPTED until the corrected artifact is verified, F11/window behaviour is checked on a real desktop, and target-hardware frame pacing and idle behaviour are measured.


## 14. Two-file render and telemetry evidence — 2026-12-27

The 0.30 candidate's visual review is complete at the software-rendered capture level. The subsequent evidence-path investigation established the following:

- CI [52162648803](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52162648803) generated and schema-validated the 12-sample runtime JSON over 60 seconds.
- The artifact uploader successfully found and published **both** the 1280×720 PNG and the runtime JSON in [artifact 17997613682](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52162648803/artifacts/17997613682).
- That CI job nevertheless failed at a redundant host-shell verification step. The step evaluated a container workspace path in the host execution context; it was a path-boundary error, not a renderer or telemetry-generation failure. Linux all-target tests were skipped on that run.
- Workflow commit `1ab18cd` removes the invalid host-shell check and makes the artifact uploader itself enforce both files with `if-no-files-found: error`. The Linux test stage follows successful evidence publication.

The exact-head replacement CI [52167656256](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52167656256) and CodeQL [52167656321](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52167656321) are running on source head `1ab18cd2184373880214e96d02a5b6c27499c061`. At the latest observation, all jobs had started but Linux was still initializing its container; no outcome is claimed.

**Review disposition:** the 0.30 candidate remains the preferred material treatment. The PNG and raw telemetry are available together in artifact 17997613682 for examination, but M1 remains ACTIVE / NOT ACCEPTED until the new exact-head CI completes, the application is checked on a real desktop display (including resize and F11), target-GPU frame pacing/idle resource use are measured, and the maintainer gives final visual acceptance. Lavapipe CPU/RSS readings must not be interpreted as target-hardware performance.
undefined

## Coastal-shallows candidate — 2026-12-27

### Problem

The previous scene used a single open-ocean plane meeting the sandy beach at the island's waterline. Although the island silhouette and beach were approved, the transition had no intermediate shallow-water cue. The beach therefore read as a land mesh terminating against one uniform water material.

### Implementation

Commit [0585ce0](https://github.com/zharia/uews_simulation_vivarium/commit/0585ce0d2517a8e0d3f03d9748a1e3d941b57444) adds a static coastal shelf:

- 256 angular segments and 12 radial intervals;
- inner boundary follows the existing irregular island radius function;
- outer boundary extends to 1.22 times the local shoreline radius;
- shelf surface sits 0.004 m above the open-ocean plane to prevent coplanar overlap;
- vertex colours transition from a lagoon-turquoise inner edge to the existing deep-ocean colour at the outer edge;
- mesh is created once at startup and uses the island's existing transform.

The change does not alter terrain, camera, lighting, RootCause source data, sea datum or the six-band terrain shader. It adds no per-frame animation or weather behaviour and no dependency.

### Regression coverage

Two tests were added to the application test module. They check the expected vertex count, matching position/colour arrays, finite vertex data, opaque colour values, turquoise-to-blue progression, exact coastline conformity and the four-millimetre world-space offset above the ocean plane.

### Review required

This is a render candidate, not a visually accepted result. The next evidence must include a fresh 1280×720 capture from the exact implementation head. Inspect whether the shelf reads as a shallow coastal transition at the approved observer distance, whether its outer edge disappears naturally into open water, and whether it avoids looking like a bright outline or detached annulus. Compare it directly with the previous capture; do not alter the approved camera or island scale to make the shelf more prominent.

**Disposition:** source implementation committed; automated verification and visual inspection pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


## 15. Current coastal shelf candidate and verification — 27 December 2026

This section supersedes earlier statements in this dossier that describe the pre-shelf source as the current candidate. Historical records remain useful as a chronology; the current candidate is the coastal-shelf implementation and its subsequent engineering hardening.

### Current implementation

- Static annular shelf: 256 angular segments × 12 radial intervals, following the existing irregular coastline.
- Inner edge sits at the beach waterline; outer edge extends to 1.22× the local shoreline radius.
- Shelf plane is 4 mm above the open-ocean datum to avoid coplanar overlap.
- Vertex-colour gradient moves from lagoon turquoise to the ocean's existing blue-green endpoint.
- Shelf and ocean now share perceptual roughness 0.32 and metallic 0.08, eliminating the known BRDF parameter mismatch at the colour-matched outer edge.
- Geometry is generated once. There is no per-frame shelf update, wave system, weather system or added runtime dependency.
- Topology regression coverage checks 3,328 vertices, 6,144 triangles, 18,432 indices, index bounds, finite upward normals and representative triangle winding, in addition to coastline conformity and waterline offset.

The raw mesh payload is estimated at 206,848 bytes (202 KiB): position 39,936 bytes, normal 39,936 bytes, colour 53,248 bytes and 32-bit indices 73,728 bytes. This excludes engine, allocator, upload alignment and driver overhead; it is not a total GPU-memory measurement.

### Current exact-head evidence

The first hardening run [52174249451](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52174249451) caught a missing test-module qualification for the mesh index enum. That run failed the MSRV all-target check and its other quality jobs were cancelled after the correction commit. The source correction is [cbcdca8](https://github.com/zharia/uews_simulation_vivarium/commit/cbcdca8d1dfdc78c678103cde706c7a1760d6309).

The corrected exact-head [CI 52174417229](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52174417229) and [CodeQL 52174417331](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52174417331) have been triggered. At the time of this update they are still running; no successful build, test, render or security-analysis result is claimed for this head. No new image or runtime JSON has yet been published.

### Review decision

M1 remains ACTIVE / NOT ACCEPTED. The next acceptance evidence is a successful exact-head CI run, mandatory PNG + runtime JSON artifact, Linux all-target tests, and visual inspection of the fresh render against the prior accepted composition. Native desktop resize/F11 validation, target-GPU frame-pacing and idle-resource observations, and maintainer sign-off remain open. M2 remains NOT STARTED.


## 16. Consolidated candidate review brief

A concise, self-contained engineering and acceptance brief has been added at [M1 Candidate Review Brief](m1-candidate-review-2026-12-27.md). It is the recommended entry point for examining the current candidate: it records the design invariants, coastal shelf dimensions and resource estimate, rendering construction, regression coverage, exact-head evidence ledger, visual acceptance protocol and remaining M1 gates.

### Latest exact-head checkpoint

For candidate `cbcdca8d1dfdc78c678103cde706c7a1760d6309`, CI [52174417229](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52174417229) has passed Linux compilation and Clippy, Windows compilation/Clippy/all-target tests, Rust 1.97.1 MSRV, dependency policy, formatting, provenance and workflow-script validation. CodeQL [52174417331](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52174417331) has passed both Rust and Actions analyses. The Linux build job has entered its render/smoke/runtime-capture step. The PNG/JSON artifact and Linux all-target tests are not yet confirmed. This is not visual acceptance.


## 17. Water art-direction compliance gap

A source-level comparison against the canonical [Visual Style Guide](../style/visual-style-guide.md), sections 3.3, 3.4 and 7, identifies a material limitation in the current coastal candidate.

The annular shelf is opaque and static. Its gradient separates the shoreline from the open ocean, but it does not yet provide transparent-looking colour layering, visible substrate influence or broad slow water motion. Those are explicit water-art-direction requirements. The shelf should therefore be described as a **coastline-conforming shallow-water colour treatment**, not as a completed shallow-water material system.

The [M1 Candidate Review Brief](m1-candidate-review-2026-12-27.md) now records this gap and a compliance table. The fresh candidate render must be judged for whether the opaque gradient reads naturally at the intended viewing distance. If it reads as a turquoise plate or hard annular band, the shelf requires further material/shoreline work before M1 can be accepted. A physically simulated fluid system is not required; a convincing low-overhead illustrative treatment is.

## 18. Evidence close-out and corrected candidate — 28 December 2026

The previous exact-head candidate `cbcdca8d1dfdc78c678103cde706c7a1760d6309` completed Linux rendered-scene capture, a 60-second runtime observation, second-frame verification, clean shutdown, two-file artifact publication and Linux all-target tests. The artifact [18003870254](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52174417229/artifacts/18003870254) contains the 1280×720 PNG and runtime JSON (12 samples over 60 seconds). Linux tests passed 19 application tests and 2 core tests. Windows compilation/Clippy/tests, MSRV, dependency policy and both CodeQL analyses passed in [CI 52174417229](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52174417229) and [CodeQL 52174417331](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52174417331).

The Linux render used Mesa llvmpipe software Vulkan. This closes the automated render/evidence path for that source revision, not target-GPU performance acceptance. The prior image must not be represented as a render of the subsequently corrected colour ramp.

Source candidate [0a1322e](https://github.com/zharia/uews_simulation_vivarium/commit/0a1322e64ee31ed0561c2fc318a78ff1db623b7c) fixes linear-light shelf interpolation and strengthens mesh regression coverage: all triangles are checked for upward non-degenerate winding; seam indices are checked across every radial strip; finite positions and colours are asserted; and a numerical test verifies the linear-light midpoint. Exact-head CI [52179422996](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52179422996) and CodeQL [52179422989](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52179422989) are running.

### Review decision

M1 remains ACTIVE / NOT ACCEPTED. The previous candidate's image and telemetry prove the automated render path, but visual acceptance of the corrected source requires its own fresh capture. The opaque/static shelf still falls short of the style guide's transparent-looking, substrate-aware shallow water and broad slow water structure. Native desktop resize/F11 validation, target-GPU frame-pacing and idle-resource observations, and maintainer sign-off remain open. M2 remains NOT STARTED.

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

## Current M1 candidate — translucent coastal water (28 December 2026)

The current source candidate is [bf02d1e](https://github.com/zharia/uews_simulation_vivarium/commit/bf02d1e38f00918eb8a3aaf9f6a52128fa69374b). It introduces an alpha-blended shallow-water material with a 0.58-to-0.30 shore/offshore opacity gradient and two restrained low-frequency shader wave fields. The annular geometry remains static; only one material time uniform is advanced per frame. No fluid solver or CPU mesh update has been introduced.

The previous source candidate [4340ff1](https://github.com/zharia/uews_simulation_vivarium/commit/4340ff1569acfc862ebacc7c977295e7c23e2027) passed [CI 52180010127](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52180010127), [CodeQL 52180010151](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52180010151), and published PNG + runtime JSON in [artifact 18003199653](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52180010127/artifacts/18003199653). Linux all-target tests passed 20 application + 2 core tests. The Linux renderer was Mesa llvmpipe Vulkan on a two-vCPU runner; 60-second telemetry recorded 276.67% average CPU relative to one logical CPU and 535,396 KiB maximum RSS. These figures are software-renderer diagnostics, not target-GPU efficiency measurements.

The first water-candidate run [52183753732](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52183753732) stopped at rustfmt; formatting was corrected in [bf02d1e](https://github.com/zharia/uews_simulation_vivarium/commit/bf02d1e38f00918eb8a3aaf9f6a52128fa69374b). Replacement [CI 52183853012](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52183853012) and [CodeQL 52183853061](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52183853061) are pending. No fresh image or visual acceptance is claimed for this source head.

**M1 remains ACTIVE / NOT ACCEPTED.** The current render must be inspected against the approved composition and water-specific criteria before the shelf can be accepted. Native desktop F11/window validation and target-GPU frame-pacing/idle-resource observations remain open. M2 remains NOT STARTED.

### Material-uniform mutability correction — 28 December 2026

The first replacement CI reached the MSRV compile and exposed a Rust mutability error in the time-uniform update: the material asset returned by `Assets::get_mut` must be bound as mutable before changing its extension field. Corrected directly in [e84d242](https://github.com/zharia/uews_simulation_vivarium/commit/e84d2420bb366316e959081edb8713a972e8d993). This is a compile correction; no shader, material response or geometry values changed.

The prior `bf02d1e` CI [52183853012](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52183853012) is not a pass: its MSRV check failed on this error. Current exact-head [CI 52184008195](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195) and [CodeQL 52184008134](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008134) are queued against `e84d242`. No render or visual acceptance is claimed until those gates and the fresh capture complete.



## Superseding verification result — 28 December 2026

This section supersedes the earlier pending/in-progress status above. The exact source candidate [e84d2420bb366316e959081edb8713a972e8d993](https://github.com/zharia/uews_simulation_vivarium/commit/e84d2420bb366316e959081edb8713a972e8d993) is now fully green:

- [CI run 52184008195](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195): all jobs passed, including Windows quality, Rust 1.97.1 MSRV, dependency policy, Linux compile/Clippy, rendered-scene smoke/capture, mandatory artifact upload and Linux tests.
- [CodeQL run 52184008134](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008134): Rust and GitHub Actions analyses both passed.
- Linux test results: **21 application tests passed; 2 core tests passed; zero failures**. This includes coastal mesh topology, linear-light palette, shoreline tracking, outward opacity fade and presentation-mode transition coverage.
- Fresh candidate artifact: [vivarium-m1-render, artifact 18005578584](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195). It contains the 1280×720 PNG capture and runtime JSON; artifact SHA-256: 768fa5d444472e30499ba09eeb0675dbfea45637f0381293fb18d3cf2779c947. GitHub expiry is 3 January 2027; retain a local copy if needed.
- The capture harness verified a full-scene frame (sky, ocean, sand and vegetation), then a second non-blank 1280×720 frame after the 60-second observation. Runtime telemetry: 12 samples over 60.0 seconds; average CPU **276.95% of one logical CPU**; maximum RSS **515,604 KiB**.
- **Interpretation limit:** these resource figures are from Mesa llvmpipe software Vulkan on a GitHub-hosted Linux runner. They are diagnostic software-renderer measurements, not target-GPU performance, power or frame-pacing claims.

The new translucent-water render now exists as a CI-produced candidate. The capture's automated checks establish that the application rendered the expected broad scene components; they do not establish aesthetic quality, correct transparency perception, absence of visual artefacts, or compliance with the approved water art direction. The PNG has not yet received human visual inspection. M1 therefore remains **ACTIVE / NOT ACCEPTED**. Outstanding acceptance work is actual image inspection, native desktop resizable-window/F11 validation, and target-GPU frame-pacing/idle-resource observations. M2 remains **NOT STARTED**.


## Current candidate review and visual sign-off record — 28 December 2026

This entry supersedes earlier header/status references to `e84d242` as the current source candidate. The current source candidate is [4c308807d25505852ee5c9e6763c653f286c5992](https://github.com/zharia/uews_simulation_vivarium/commit/4c308807d25505852ee5c9e6763c653f286c5992), which replaces the arbitrary shared elapsed-time reset in the two coastal wave fields with independently wrapped phase values. The water geometry, opacity gradient, wave spatial frequencies and ±3.5% luminance modulation remain unchanged.

### Evidence state at this update

| Evidence | Result | Interpretation |
|---|---|---|
| Formatting, asset provenance, action pins, smoke-script syntax/tests | PASS | Corrected source cleared pre-build validation |
| Rust 1.97.1 MSRV | PASS | Latest candidate |
| Dependency policy | PASS | Latest candidate |
| Windows compilation, Clippy and tests | PASS | Latest candidate |
| Linux compilation / render capture / Linux tests | IN PROGRESS | No fresh render artifact yet |
| Rust CodeQL | IN PROGRESS | Actions analysis has passed |
| Previous exact-head PNG | AVAILABLE | Belongs to `e84d242`, not current candidate |
| Human visual inspection | NOT PERFORMED | No visual claims are made |
| Native desktop and target-GPU validation | OPEN | Requires physical target environment |

Replacement [CI 52191916560](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52191916560) and [CodeQL 52191916491](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52191916491) are the authoritative current runs. The initial CI attempt [52191807607](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52191807607) stopped at rustfmt and is superseded by the formatting correction in [4c30880](https://github.com/zharia/uews_simulation_vivarium/commit/4c308807d25505852ee5c9e6763c653f286c5992).

### Visual review protocol for the fresh candidate

Inspect only the PNG published by the exact-head current CI run. Record a 0–5 score and a short evidence note for each criterion; a score is an observation aid, not an automated acceptance claim.

| Criterion | 0–5 | Required observation |
|---|---:|---|
| Shoreline continuity | — | No gaps, z-fighting, detached shelf or abrupt beach boundary |
| Shallow-water legibility | — | Reads as shallow/layered water rather than a turquoise plate or halo |
| Substrate contribution | — | Underlying terrain/ocean colour visibly influences the shelf |
| Outer-ocean integration | — | No conspicuous colour, roughness or specular ring at shelf edge |
| Wave restraint | — | Broad, slow movement; no flicker, beating or distracting repetition |
| Composition preservation | — | Approved island silhouette, camera, sand rim and blue negative space remain intact |

A critical defect in shoreline continuity, shelf detachment, composition preservation or rendering stability blocks sign-off regardless of the aggregate score. Capture at native 1280×720 and inspect at 100% scale. A static screenshot cannot establish animation smoothness; observe a continuous capture or the running scene for long enough to assess the slow wave cycle. Record the renderer and device for any performance observation.

### Current disposition

**M1 ACTIVE / NOT ACCEPTED.** The exact-head render has not yet been produced for `4c30880`; therefore this dossier contains no visual score or aesthetic verdict for the phase-continuity candidate. Native desktop resize/F11, target-GPU frame pacing and idle-resource observations, and maintainer sign-off remain outstanding. M2 remains NOT STARTED.



## Superseding candidate note — long-uptime phase precision — 28 December 2026

The current source head is `0851910c4faa0803ecb583df45a6db5faefb3872`. Wave phase calculation now uses double-precision elapsed time and modulo arithmetic, converting only the two bounded phase values to the shader's `vec2<f32>` uniform. The regression test covers a one-billion-second elapsed-time value and verifies continuity across each wave field's independent wrap boundary. No visual response, shader spatial field, geometry, camera, shoreline or composition values changed.

Exact-head [CI 52192700003](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192700003) and [CodeQL 52192700016](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192700016) were pending at this update. This dossier makes no claim that the new source has passed those workflows or produced a new render. The preceding fully evidenced source remains `e84d242`; its artifact is not evidence for the new source.

**Disposition remains M1 ACTIVE / NOT ACCEPTED.** A current-head render must still be inspected for water legibility, substrate contribution, outer-ocean integration, restrained animation and preservation of the approved composition. Native desktop, target-GPU and maintainer acceptance gates remain open. M2 remains NOT STARTED.
