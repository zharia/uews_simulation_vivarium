# M1 visual review dossier

**Product:** Vivarium  
**Milestone:** M1 — fixed observer and first island scene  
**Review state:** Corrected material candidate awaiting current-head CI and fresh render  
**Last reviewed:** 2026-12-26

## Decision

M1 is **not visually accepted**. The current source replaces the rejected stacked-ellipsoid island with a continuous coastal heightfield, but the corrected geometry must be judged from a fresh rendered capture. Compilation and static inspection are not substitutes for visual review.

## Scope of this review

M1 is a deliberately sparse first scene. This review is limited to the fixed observer composition, island silhouette, sandy coastal shelf, vegetated interior, ocean relationship, atmospheric depth and daylight legibility. It does not authorise M2 work.

## Rejected baseline

The earlier 1280×720 capture from CI run [51995020387](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51995020387) showed a smooth sandy oval platform with a smaller green oval platform. Although the renderer started and produced an image, the island read as two stacked geometric discs. That composition failed the natural-landform requirement and is explicitly not an acceptance image for the current source.

## Corrected source under review

Source under current CI review: `b124327c02b3ad0954a96466f9ac95d121bd1e11`  
Current hosted verification: [CI run 52013597341](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52013597341)  
The earlier shoreline correction is recorded at `4484b4305d284c10c84fc325d48a860d152b6400`; the current candidate includes subsequent landform, material and capture-harness revisions.

The current terrain implementation uses a deterministic radial coastal heightfield (160 angular segments and 32 radial rings). The sandy shelf and inset vegetated surface share the same world transform. The interior is inset while its relief fades to zero at the boundary, avoiding a separate raised platform. Terrain is generated at startup; this geometry does not add per-frame terrain work.

**Rendering treatment under review:** the current source wraps `StandardMaterial` in Bevy `ExtendedMaterial` and applies a WESL fragment shader that groups direct-light response into three restrained tonal bands while retaining continuous PBR and atmospheric contributions. Sand and vegetation have separate material instances. This is an implemented candidate, not a visually accepted result. The render must establish whether the treatment reads as refined, material-aware stylised naturalism rather than a generic toon filter; shader compilation and a non-blank screenshot alone do not satisfy that criterion.

## Acceptance rubric

| Dimension | Required visual evidence | Status |
|---|---|---|
| Island silhouette | Asymmetric, naturally irregular coastline; no obvious ellipse/disc | Pending fresh capture |
| Coastal shelf | Continuous sandy margin meeting the ocean without a detached rim | Pending fresh capture |
| Interior transition | Vegetation reads as terrain cover, not a second stacked platform | Pending fresh capture |
| Landform | Broad, legible inland rise and subdued valleys; no lumpy procedural noise | Pending fresh capture |
| Ocean relationship | Waterline visually coherent around the full coast | Pending fresh capture |
| Composition | Fixed observer frames the island with deliberate balance and useful negative space | Pending fresh capture |
| Atmosphere and light | Daylight and atmospheric depth support form without obscuring it | Pending fresh capture |
| Rendering signature | Initial scene reads as refined stylised naturalism; simple default PBR is insufficient | Three-band WESL candidate implemented; pending visual review |
| Render integrity | Fresh 1280×720 image from the current source; no stale artifact reuse | Pending CI capture |

## Verification record

Historical CI run [52001444246](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52001444246) passed the earlier revision's formatting, Linux/Windows compilation and Clippy, plus the MSRV and dependency-policy checks. Its test steps did not complete with a recorded result, so it is not evidence of a passing test suite or a current-source render.

The workflow was instrumented with bounded test steps and `-- --nocapture` to expose test output. It later selected `cargo test --profile dev`; this aligns the test command with the development profile but does not reuse fully code-generated artefacts from `cargo check` or Clippy. The current run demonstrated that Cargo still needed to compile a substantial test-harness dependency graph. The test step timed out before executing tests. The original instrumentation and profile-selection commits are `a3ab6fd5f8d3c5b4492aa715e0cfa72b3352b5f0` and `f69b70235709125ebf4fa217de7ae9dcade251f0`.

The later corrected-source run [52003947809](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52003947809) failed for two real reasons: the centre vertex still called the simplified elevation helper with three arguments, and rustfmt reported import/layout differences. The failure analysis and exact correction are recorded below. That run did not create a screenshot: the artifact uploader reported that its expected PNG file did not exist.

The current verification candidate is [52004547499](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52004547499), for source commit `4484b4305d284c10c84fc325d48a860d152b6400`. At the last inspection, Linux formatting and action-pin checks had passed and compilation was running; MSRV, Windows quality, tests and lavapipe capture were still in progress or queued. No passing result is inferred from an in-progress step. The next review update must record the final job conclusions and inspect the artifact if one is produced.

## Sign-off conditions

M1 can be considered for acceptance only when:
1. Linux and Windows test suites complete successfully.
2. Linux lavapipe startup and the capture step complete successfully.
3. The fresh capture is inspected at native resolution against the rubric above.
4. Any visual defects found are corrected in source, followed by another current-head CI run and fresh capture.

Until all four conditions are met, M1 remains **ACTIVE** and M2 remains untouched.


## CI test-profile refinement

Cargo profile review motivated `cargo test --profile dev` to align test compilation settings with the development checks. The assumption that this would reuse fully code-generated dependency artefacts was incorrect: `cargo check`/Clippy artefacts are not equivalent to the linked artefacts required by the test harness. Run `52004547499` confirms the initial test build exceeded ten minutes while still compiling dependencies; it did not reach test execution. The correction raises Linux and Windows test-step timeouts to 30 minutes while preserving all targets, the complete harness and visible output. Workflow correction commit: `d70731451e461f899067d460b5a3412d9ffba186`.


## Shoreline elevation correction

Source review identified that shoreline elevation had been evaluated from the irregular horizontal radius. This could make different coastline sectors meet the ocean at different elevations; the previous test sampled only one point and was insufficient. The mesh now derives elevation from the normalised radial ring while retaining angular coastline variation in horizontal position. A replacement test inspects all 160 generated outer-ring vertices in world space and checks each against the ocean level. This preserves the conforming inset terrain and adds no per-frame work. Source commit: `4c31eab2b496271d143956869b7a29130936823c`. Verification and a fresh image remain pending.


## CI failure analysis and source correction — 2026-12-26

The hosted run [52003947809](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52003947809) exposed a missed call site after the shoreline elevation helper was simplified: the mesh centre vertex still passed the former three-argument signature. This caused the stable Linux compile gate and Rust 1.97.1 MSRV gate to fail. The same run also reported rustfmt differences in the changed source. These were genuine source-quality failures; neither gate is treated as an environmental false positive.

Corrected the centre vertex to use the one-argument normalised-radius function and applied the exact rustfmt layout reported by CI, including grouped imports. Source fix committed directly to `main` as `448b4305d284c10c84fc325d48a860d152b6400`. The failed run did not produce a render: its upload step explicitly reported that `/home/runner/work/_temp/vivarium-m1.png` did not exist. The apparent upload-step success was therefore not an image artifact and must not be represented as one.

The next current-head CI run must establish formatting, Rust 1.97.1 compilation, stable Linux/Windows compilation and Clippy, full tests, and a real lavapipe application capture. The shoreline vertex test remains the intended regression guard. No visual acceptance is claimed; M1 remains ACTIVE and M2 remains untouched.


## Current candidate update — CI run 52004547499

A subsequent poll confirms the Rust 1.97.1 MSRV check and dependency-policy job have completed successfully. On Linux, formatting and action-pin validation have passed; compilation is still running. Windows compilation is also still running. No Clippy, test-suite, startup-smoke or render-artifact result is claimed yet. This is a live verification candidate, not M1 acceptance.


## Current compilation checkpoint — 2026-12-26

At the latest poll, run [52004547499](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52004547499) had been running for only a few minutes. Its Linux and Windows quality jobs were both executing `Check compilation`; the run had not yet advanced to Clippy, tests or the Linux smoke capture. GitHub does not expose downloadable logs for active jobs (`BlobNotFound`), and no artifact had been published at this point. This is an ordinary in-progress build checkpoint, not evidence of a stall, pass or source failure.

Completed checks for this candidate: formatting, action-pin validation, Rust 1.97.1 MSRV and dependency-policy validation. Linux/Windows compilation, Clippy, tests and Linux smoke capture remain unverified. M1 remains ACTIVE; M2 remains NOT STARTED.


## Linux quality-gate progress — 2026-12-26

The current candidate run [52004547499](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52004547499) has advanced beyond the earlier compilation checkpoint. Linux workspace compilation and Clippy both completed successfully; Linux formatting and action-pin validation, MSRV and dependency-policy validation are also successful. The Linux all-target test command is now running. Windows remains in workspace compilation. The lavapipe startup/capture steps are downstream of Linux tests and have not started; no artifact is available yet. This validates Linux source compilation and linting, but does not yet validate tests, Windows or the rendered scene.


## Test-build timeout review — 2026-12-26

Run [52004547499](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52004547499) verified Linux formatting, action pins, compilation and Clippy, plus the Rust 1.97.1 MSRV and dependency-policy jobs. Linux tests did not fail an assertion: the ten-minute step limit terminated Cargo while it was still compiling the test-harness dependency graph. The log explicitly records the timeout and the absence of the expected PNG; the startup/capture step was skipped. Windows compilation and Clippy passed; its test step was cancelled as the run was already failing. It is not a Windows test failure.

The workflow now gives both test steps 30 minutes. The profile-selection rationale above has been corrected: `--profile dev` does not cause Cargo to reuse check/Clippy artefacts as linked test dependencies. The next run must prove both suites execute to completion and must produce a new capture before visual review can proceed. Workflow correction: `d70731451e461f899067d460b5a3412d9ffba186`.

**Current disposition:** M1 ACTIVE; M2 NOT STARTED. No passing test suite or fresh render is claimed.


## M1 current verification — extended test-build allowance (2026-12-26)

The follow-up hosted CI run [52006253074](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52006253074) is executing the 30-minute test-step configuration from workflow commit `d70731451e461f899067d460b5a3412d9ffba186`. At this checkpoint, Linux formatting, action-pin validation, workspace compilation, Clippy and the full all-target test suite have passed. The Linux lavapipe startup/capture smoke step is now running. Windows workspace compilation and Clippy have passed and its full test suite is still running. Rust 1.97.1 MSRV, dependency-policy and CodeQL (Rust and GitHub Actions) checks have passed. No render artifact has yet been published.

This is an intermediate checkpoint only. No test pass, Windows pass, smoke pass or visual acceptance is inferred. M1 remains ACTIVE; M2 remains NOT STARTED.


## M1 rendered-scene review — first corrected heightfield capture — 2026-12-26

**Capture:** CI run [52006253074](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52006253074), artifact `vivarium-m1-render` (artifact ID `17934854123`), source head `d70731451e461f899067d460b5a3412d9ffba186`. The artifact contains a fresh 1280×720 PNG generated by the Linux Mesa llvmpipe/Vulkan startup path. Linux formatting, compilation, Clippy and all-target tests passed; the smoke/capture step passed. Rust 1.97.1 MSRV, dependency policy and CodeQL passed. Windows compilation and Clippy passed, but its test step was still running when this source review initiated the next correction; no Windows test result is inferred.

### Visual decision: rejected

The screenshot is valid and current for its source revision, but it is not a visually acceptable M1 deliverable.

| Dimension | Observed evidence | Decision |
|---|---|---|
| Island silhouette | The radial coast has some asymmetry, but the overall read remains a shallow oval | Reject |
| Coastal shelf | A broad sandy margin is visible, but the coast reads as a flat cut-out rather than a shaped littoral zone | Reject |
| Interior transition | The green surface is conforming rather than a detached raised mesh, but its hard colour boundary makes it read as a flat inset patch | Reject |
| Landform | Inland rise and ridge/valley relief are not legible at this composition and scale | Reject |
| Ocean | The waterline is coherent, but the ocean is a featureless uniform plane | Partial; not accepted |
| Atmosphere | The sky has a simple broad gradient and conspicuous horizontal tonal boundary; depth and cloud structure are absent | Reject |
| Composition | The island is centred and legible, but its vertical presence is weak against the large empty sky/water fields | Partial; needs art direction |
| Rendering signature | Basic PBR colours do not deliver the specified illustrated naturalism or material-aware cel-shading | Reject |
| Render integrity | Fresh 1280×720 capture from the named source head; no stale artifact reuse | Pass |

This review distinguishes the geometric implementation from the image it actually produces. A mathematically continuous heightfield is not sufficient if the rendered result still looks like a flat oval. The image is retained as a rejected baseline, not presented as M1 acceptance.

### Corrective implementation committed

- Commit `40198446eeb95b84c451f9ef17372c86ec01a048`: increased the island's vertical scale and central elevation, strengthened broad upland ridge/valley relief and coastline harmonics, and reframed the fixed observer to give the landform greater visual presence.
- Commit `085a11621cfb9377c013ed57be9d214edfe4d5e2`: introduced a Bevy `ExtendedMaterial<StandardMaterial, NaturalTerrainExtension>` and a WESL fragment shader that groups opaque terrain lighting into three restrained tonal regions while retaining a continuous PBR contribution. Sand and vegetation now use separate material instances and palette tokens.
- Commit `0794ec400190a091393a03172302e94fc67af3e6`: added a regression test asserting that the vegetated upland's sampled ridge/valley relief has a meaningful bounded range.
- Commit `7e2fe0dc5844f1fe39473b0e417e65c36adeb1c6`: explicitly configures Bevy's asset root as `../../assets` from the application crate, keeping the WESL shader in the repository's canonical `assets/shaders` tree rather than relying on an ambiguous working directory.

The new source has not yet been verified or rendered. Current candidate [52008637357](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52008637357) is queued for the latest source head `0794ec400190a091393a03172302e94fc67af3e6`. The earlier run was superseded by these source commits; its unfinished Windows test step is not counted as a pass or a failure.

**Next review gate:** obtain the fresh capture from the latest source, inspect whether the island now reads as a sculpted landform and whether the material treatment survives the real renderer, then correct any shader/runtime defects revealed by CI. M1 remains ACTIVE; M2 remains NOT STARTED.


## M1 formatting correction — 2026-12-26

The first hosted check of the new material/asset-root source, run [52008723785](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52008723785), stopped at `cargo fmt --all -- --check`. Rustfmt requested a compact layout for the `DefaultPlugins.set(AssetPlugin { ... })` and `MaterialPlugin` builder calls. Commit `57ad5a2966d41069d8fe6246d9b8c2f0c7489acb` corrected the first layout, but follow-up run [52008856113](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52008856113) identified a second wrapping requirement around the long generic `MaterialPlugin::default` expression. That second formatting-only issue was corrected in commit `0423f74a3bc3609f68a77431ee9c4e4410140388`. Neither formatting-only run reached compilation, tests or shader loading; neither produced a render.

The current verification run is [52009020395](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52009020395), for the twice-formatted source head. Formatting, asset-provenance validation, MSRV and dependency policy have passed. Linux workspace compilation and Clippy have passed; the Linux all-target test suite is running. Windows compilation and Clippy have also passed, and the Windows all-target test suite is running. The WESL shader has not yet been exercised by the runtime capture step. The next gate is shader loading and a fresh capture. M1 remains ACTIVE; M2 remains NOT STARTED.


## M1 render-pipeline audit — 2026-12-26 — acceptance blocked

The latest capture from run [52009020395](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52009020395), artifact [vivarium-m1-render](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52009020395/artifacts/17936986581), was downloaded and inspected at native 1280×720. It is a completely black, 1-bit grayscale image (295-byte PNG). It is **not** a rendered scene and is rejected.

The run's Linux compiler, Clippy, all-target tests, MSRV and dependency-policy checks passed. Its smoke step nevertheless returned success for an invalid capture. Inspection of the job log exposed the actual defect: the Bevy renderer emitted WESL parse errors at `shaders/natural_terrain.wesl:7` because conditional imports were nested inside braces. The shader pipeline therefore failed while the application process continued. The old smoke script only watched for the startup marker and captured the X server root window; it neither checked shader diagnostics nor verified that the image contained rendered content. Consequently, the green smoke status was a false positive. This is a CI acceptance defect, not evidence that the shader worked.

### Corrective changes now committed

- `84be64ebb47bb4f89b6d1e28f4064424d3cf44de`: rewrote conditional imports to match Bevy 0.20 WESL module syntax, following the official ExtendedMaterial example.
- `12882278ad678f28cd8d8bc06b27ba022a113a8d`: changed capture from the X server root to the actual `vivarium` application window; requires exact 1280×720 dimensions and rejects effectively uniform/blank images using measured mean and standard deviation.
- `ef3492448c529495bc7c301a8d2fe6141739279f`: added explicit smoke failure when Bevy logs shader parsing, shader validation, or render-pipeline creation errors.

The Linux stable CI image was rebuilt successfully with `x11-utils` and published as `ghcr.io/zharia/vivarium-ci-linux-stable@sha256:e1b29bb4f0ff03eaca8fd27126351baf8ebcd9ca684d13d0b0563b69df262a03`. Both `.github/workflows/ci.yml` and `.github/workflows/lockfile.yml` now pin this immutable digest. The latest full CI candidate is [52012519133](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52012519133), on the digest-pinned main head; it was pending at the time of this update. No result is claimed. The previous Windows test job was cancelled by the newer source commits while compiling its test harness; Windows tests are therefore not counted as passed.

### Mandatory next acceptance evidence

1. Current-head Linux and Windows all-target tests pass; MSRV and dependency policy pass.
2. Runtime smoke produces no shader or pipeline diagnostics.
3. Capture is sourced from the application window, 1280×720, non-blank and visually inspectable.
4. Inspect the fresh capture for terrain relief, coastline, materials, atmosphere and composition; record pass/fail against the rubric.
5. Only then decide whether the Illustrated Naturalism target is met. M1 remains ACTIVE; M2 remains NOT STARTED.

The rejected 295-byte black capture is retained as a test-harness failure record, not as a visual baseline or deliverable.


## M1 shader validation correction — 2026-12-26

The first capture of the illustrated material candidate was **invalid**. Linux tests passed, but inspection of the 327-byte artifact from run [52009020395](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52009020395) showed an all-black application window. The job log revealed a WESL parser error: conditional imports had been wrapped in braces, whereas Bevy's WESL preprocessor requires the `@if(PREPASS_PIPELINE)` / `@else` import directives without braces. The smoke harness also failed to reject this shader error, despite having a nominal check; its nested shell quoting meant the guard was not reliably executed.

Corrective commits:
- `abbe7759e996c0df504a4230edc014e35176b95e`: corrected WESL conditional-import syntax to match Bevy's ExtendedMaterial example.
- `c2a75c41a64d61533e28f344776e29f9c23c296d`: moved smoke capture logic into a separately parsed script and made shader/render-pipeline errors a hard failure before capture.
- `b124327c02b3ad0954a96466f9ac95d121bd1e11`: added the isolated `scripts/capture-window.sh` helper with explicit startup, shader-error, window-selection, resolution and non-blank-image checks.

The black capture is rejected and is not a visual baseline. The smoke harness now refuses to upload an image if Bevy reports shader compilation/pipeline errors or if the application-window capture is blank/uniform. A fresh render from the corrected source is required. Latest candidate [52013597341](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52013597341), head `b124327c02b3ad0954a96466f9ac95d121bd1e11`, is running on GitHub-hosted Linux and Windows runners. No result or new artifact is claimed yet. M1 remains ACTIVE; M2 remains NOT STARTED.


## M1 current-head verification — 2026-12-26 — tests in progress

The latest source candidate is `b124327c02b3ad0954a96466f9ac95d121bd1e11`. Hosted run [52013597341](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52013597341) is still in progress. At the latest inspection:

- Linux formatting, asset-provenance validation, action-pin validation, workspace compilation and Clippy passed.
- Windows workspace compilation and Clippy passed.
- Rust 1.97.1 MSRV, dependency policy, and CodeQL analyses for Rust and GitHub Actions passed.
- Linux and Windows all-target test suites remain in progress; neither is recorded as passed yet.
- Linux smoke capture has not started. No render artifact exists for this run.

The prior run [52004547499](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52004547499) reached Linux compilation and Clippy successfully but timed out after ten minutes while compiling the test-profile dependency graph. Its Windows tests were cancelled and it produced no capture. The current workflow has a 30-minute timeout for each platform's test step. The active run is the first evidence for whether that allowance is sufficient; no conclusion is drawn until it completes.

**Disposition:** M1 remains ACTIVE. The corrected WESL shader and stricter application-window capture checks have not yet been exercised by a successful current-head smoke run. Do not accept the milestone or begin M2 until both platform test suites, runtime capture, and visual review are complete.


### Visual-review rule for the pending capture

A non-blank pixel-variance check is only a capture-integrity gate; it is not visual acceptance. The reviewer must inspect the actual PNG at native resolution and judge island silhouette, visible elevation and ridge/valley relief, sandy littoral width, continuity of the vegetated boundary, water/shore relationship, sky/atmosphere, lighting, framing and whether the three-band material treatment reads as refined stylised naturalism rather than a generic toon filter. A technically valid capture may still be rejected. Record the run ID, source SHA, artifact ID, dimensions and observed defects with the decision.
