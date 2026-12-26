# Vivarium — M1 Visual Review Dossier

**Product:** Vivarium — *Life, unfolding.*  
**Milestone:** M1 — fixed observer and first island scene  
**Review date:** 2026-12-26  
**Review status:** **NOT ACCEPTED — current render evidence outstanding**  
**Source candidate:** `b124327c02b3ad0954a96466f9ac95d121bd1e11`  
**Current CI:** [Run 52013597341](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52013597341)  
**Companion record:** [Implementation roadmap](../implementation-roadmap.md)

---

## 1. Executive decision

M1 remains **ACTIVE**. The application source now contains a continuous coastal heightfield, a conforming vegetated upland, a material-extension shader candidate, an ocean plane, atmospheric scattering, directional daylight and a fixed observer camera. The source has passed the current Linux and Windows compilation and Clippy gates, but the full test suites have not yet completed. The runtime smoke test has not yet produced a current-head image.

There is therefore no valid current render to evaluate. The earlier stacked-platform image and the later black shader-failure image are both rejected. Neither may be used as evidence of visual acceptance.

**No M2 work is authorised by this review.**

## 2. Current evidence

The current source candidate is `b124327c02b3ad0954a96466f9ac95d121bd1e11`. The current full verification run is [52013597341](https://github.com/zharia/uews_simulation_vivarium); CodeQL for Rust and GitHub Actions completed successfully in [run 52013597266](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52013597266).

| Gate | Current result | Evidence |
|---|---|---|
| Linux formatting | PASS | Current run 52013597341 |
| Asset-provenance validation | PASS | Current run 52013597341 |
| GitHub Actions pin validation | PASS | Current run 52013597341 |
| Linux workspace compilation | PASS | Current run 52013597341 |
| Linux Clippy | PASS | Current run 52013597341 |
| Windows workspace compilation | PASS | Current run 52013597341 |
| Windows Clippy | PASS | Current run 52013597341 |
| Rust 1.97.1 MSRV | PASS | Current run 52013597341 |
| Dependency policy | PASS | Current run 52013597341 |
| CodeQL — Rust and Actions | PASS | Run 52013597266 |
| Linux all-target tests | IN PROGRESS | Current run 52013597341 |
| Windows all-target tests | IN PROGRESS | Current run 52013597341 |
| Linux runtime / shader smoke test | NOT RUN | Blocked on Linux tests |
| Fresh 1280×720 capture | NOT AVAILABLE | No artifact published |
| Native-resolution visual review | NOT STARTED | Requires fresh capture |
| M1 acceptance | **NOT ACCEPTED** | Required evidence incomplete |

The current workflow grants each platform's test step 30 minutes. This is a deliberate response to the preceding attempt, which reached Linux compilation and Clippy but exhausted a 10-minute test-step limit while Cargo was still compiling the test-harness dependency graph. That earlier run did not demonstrate a failing test assertion.

## 3. Implemented scene

### 3.1 Terrain and coastline

The landform is generated deterministically at startup as a radial heightfield with 160 angular segments and 32 radial rings. The coastline varies asymmetrically in the horizontal plane. Elevation is derived from the normalised radial coordinate so the entire shoreline meets a common ocean waterline.

The sandy surface extends continuously from the coastal shelf toward the centre. The vegetated surface is an inset overlay using the same world transform and radial profile; its relief fades to zero at its boundary. It is intended to read as vegetation covering one landform, not as a second raised island platform.

A regression test samples all 160 outer-ring vertices of the generated sandy mesh after world transformation and checks their elevation against the ocean level. Other tests cover coastline variation, camera orientation, central elevation, upland relief and the shared terrain transform.

### 3.2 Materials and rendering

Sand and vegetation use separate Bevy `ExtendedMaterial<StandardMaterial, NaturalTerrainExtension>` instances. The WESL fragment shader quantises the fully lit PBR colour into three tonal regions, blends 82% of that result with 18% of the original continuous lit colour, and then applies Bevy's post-lighting processing. The shader uses the forward/deferred interface pattern documented in Bevy's [official Extended Material example](https://bevy.org/examples/shaders/extended-material/).

This is an implemented rendering candidate, not an accepted art direction. The image must determine whether the result is refined illustrated naturalism or merely a generic toon treatment. A compiling shader is not visual proof.

### 3.3 Environment and composition

The scene includes a broad ocean plane, an Earth-like atmospheric scattering medium, a directional daylight source, ACES-fitted tonemapping and a fixed elevated observer. The first milestone is deliberately static: it does not yet implement animated waves, weather, vegetation, inhabitants or persistent ecology.

## 4. Visual acceptance rubric

The image must be inspected at its native 1280×720 resolution. Automated checks for dimensions, non-uniform pixel content and shader diagnostics establish capture integrity only; they do not establish visual quality.

| Review dimension | Acceptance requirement | Current status |
|---|---|---|
| Island silhouette | Asymmetric, naturally irregular coastline; no obvious oval/disc outline | Awaiting image |
| Landform relief | Broad, legible rise and restrained valleys; no noisy lumps or accidental spikes | Awaiting image |
| Sandy littoral | Continuous, readable beach shelf; no detached rim or abrupt geometric step | Awaiting image |
| Vegetated boundary | Reads as ground cover conforming to the landform, not a second platform | Awaiting image |
| Shore/water contact | Coherent waterline around the complete coastline; no visible gaps or floating edge | Awaiting image |
| Material character | Distinct sand and vegetation with restrained, nuanced tonal grouping | Awaiting image |
| Atmosphere and light | Depth and daylight support form without washing out colour or hiding relief | Awaiting image |
| Composition | Island is deliberately framed, with useful negative space and a convincing observer angle | Awaiting image |
| Capture integrity | Fresh current-head application-window capture, 1280×720, no shader errors or blank image | Awaiting CI |
| Overall identity | Reads as an ambient illustrated natural world, not a game prototype, editor or generic low-poly scene | Awaiting image |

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

The black image is retained only as a record of the harness defect. It is not a visual baseline.

### 5.3 Test-build timeout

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
| 2026-12-26 | Run 52013597341 | Current Linux/Windows compilation and Clippy passed; tests still running at last inspection | In progress; no render yet |


## M1 capture timing correction — 2026-12-26

Current candidate [52013597341](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52013597341) has passed Linux formatting, compilation, Clippy and all 9 workspace tests; MSRV, dependency policy and CodeQL also passed. Windows compilation and Clippy passed; its all-target tests were still running when the next correction was committed, so no Windows test pass is claimed for that run.

The isolated window-capture script correctly selected the `vivarium` X11 client window and rejected its contents. The 1280×720 PNG was not black, but was nearly uniform X11 window background (mean 0.718373, standard deviation 0.00189012). The capture occurred approximately four seconds after the startup marker, which is emitted before the first completed render. The software Vulkan path was still preparing the scene; the image is therefore a failed capture, not a scene render. No shader parse/validation error was reported in the application log.

Commit `30ca8e97c67d10951321279f2e39e45219d0ed67` first added a 15-second pixel-variance wait. Subsequent commits `5a1d399ecb5037dba0926353c103b9d093a2936c` and `981128ea27beda2d1d4ee6ce17c68b3fb8ea9aa6` extended the observation window to 30 seconds, the application lifetime to 45 seconds and the outer smoke timeout to 60 seconds. The script checks shader/render-pipeline diagnostics during the wait and requires a 1280×720 non-uniform image from the actual Vivarium window. A startup marker alone cannot produce a passing capture.

Latest source-head CI is [52015991069](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52015991069), pending at the time of this update. The preceding 30-second-capture candidate was superseded before it reached full verification; no result is claimed. The previous images remain rejected. M1 remains ACTIVE; M2 remains NOT STARTED.
