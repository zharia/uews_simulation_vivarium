# M1 execution audit — 2026-12-27

**Disposition:** M1 remains ACTIVE / NOT ACCEPTED. M2 remains NOT STARTED.  
**Application candidate:** `cd17d207349e79ea42fedf930305f7b20a6f5c68`  
**Verified CI source head:** `f00cbe9f21f384c85f9e1fa9d297e9109527e1a6`  
**Successful CI:** [run 52157730263](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52157730263)  
**Successful CodeQL:** [run 52157730273](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52157730273)  
**Fresh candidate image:** [artifact 17995483979](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52157730263/artifacts/17995483979)  
**Approved visual baseline:** [artifact 17989419881](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52144441788/artifacts/17989419881)

## 1. Exact-head verification result

CI run 52157730263 completed successfully on the exact workflow head `f00cbe9`. The candidate application source is `cd17d207`; the workflow-only head includes that source and the strengthened build/capture pipeline.

| Gate | Result |
|---|---|
| Asset provenance validation | PASS |
| Lockfile bootstrap check | PASS |
| Formatting | PASS |
| Action pin validation | PASS |
| Smoke/telemetry script syntax and integration test | PASS |
| Linux workspace compilation | PASS |
| Linux Clippy | PASS |
| Linux Bevy application build | PASS |
| Mesa llvmpipe Vulkan startup | PASS |
| Complete-scene capture | PASS — 1280×720 |
| 60-second unattended observation | PASS — 12 samples |
| Second frame and clean shutdown | PASS |
| Linux all-target tests | PASS — 16 app tests + 2 core tests |
| Windows compilation, Clippy and tests | PASS |
| Rust 1.97.1 MSRV | PASS |
| Dependency policy | PASS |
| CodeQL Rust and Actions | PASS |

The Linux application build took 14 minutes 25 seconds. The application produced its startup marker and a full-scene frame after three seconds. The captured frame passed the configured sky/ocean/sand/vegetation pixel checks:

- Sky: 22.03%
- Ocean: 68.66%
- Sand: 3.67%
- Vegetation: 2.04%

The process remained alive for 60.0 seconds. The log reports 12 interval samples, average CPU of 274.05% relative to one logical CPU, and maximum resident memory of 511,292 KiB. A second 1280×720 frame was verified. The CPU result is expected to be expensive under llvmpipe software rendering; it is not a target-GPU performance measurement. The runner exposed a two-core virtual CPU environment.

## 2. Candidate visual review

The fresh 0.30 candidate PNG was downloaded from artifact 17995483979 and inspected at native resolution against the approved six-band / 0.38 baseline from artifact 17989419881. Both frames are 1280×720 and preserve the same camera, geometry, shoreline, ocean and composition.

The candidate shader retains six tonal bands, eases the within-band fraction with `smoothstep(0.2, 0.8, fraction)`, and mixes 0.30 of the cel-treated result back into the PBR colour. The baseline quantised each band to its midpoint and used a 0.38 blend.

**Visual assessment:** the candidate softens the conspicuous dark tonal discontinuity on the left side of the upland and gives the green relief a more even transition. The compact irregular island, sandy rim, broad blue negative space and fixed observer composition remain intact. This is a restrained improvement rather than a redesign. The candidate is preferred in this review, subject to maintainer confirmation and desktop inspection.

Image comparison measurements (8-bit RGB, same-size aligned frames):

- Whole-frame mean absolute difference: 0.165 / 255.
- Whole-frame RMSE: 0.990 / 255.
- Island-region mean absolute difference: 1.813 / 255.
- Island-region pixels with any channel changing by more than one level: 41.7%.
- Whole-frame pixels with any channel changing by more than one level: 3.5%.

The differences are concentrated in the island material, as intended; the sky and ocean remain effectively stable. These measurements support localisation of the change, not a standalone perceptual-quality score.

## 3. Evidence publication defect and correction

The CI run's uploaded artifact contains the PNG but not the runtime JSON. The job log confirms that the telemetry script wrote the JSON and reported its aggregate values, but the upload action found only one file. Therefore the raw twelve-sample series is not available for independent inspection from artifact 17995483979. The README and roadmap previously stated that both files were present; that statement was premature and is corrected here.

The artifact publication path has now been changed:

- `scripts/smoke-launch.sh` writes the JSON under the workspace's ignored `target/m1-evidence/` directory rather than the runner temporary directory.
- The smoke script now fails if the JSON is absent, malformed, too short, or does not contain the expected sample series.
- The workflow now explicitly verifies the PNG and JSON paths before upload.
- The upload step now includes the workspace evidence path.

These corrections are committed on `main` as `af542fb` and `d7f34a1`. They require a fresh exact-head CI run. The successful render from 52157730263 remains valid; the publication correction does not invalidate its PNG, but its missing JSON must not be silently ignored.

## 4. Capture and telemetry methodology

The smoke path builds the actual Bevy application, requires Mesa llvmpipe Vulkan rather than a mock renderer, waits for the application startup marker, and captures the application window. It checks 1280×720 dimensions and measurable sky, ocean, sand and vegetation pixel fractions; a blank or sky-only frame cannot pass.

The same process is then observed for 60 seconds. CPU is measured using `/proc/<pid>/stat` user+system CPU tick deltas divided by monotonic elapsed time. Resident memory is sampled from `/proc/<pid>/status`. The process must remain alive, produce a second valid frame, and shut down cleanly.

The CI CPU percentage is relative to one logical CPU, so multithreaded workloads may exceed 100%. Software-rendering CPU/RSS observations are not representative of discrete-GPU utilisation, target-hardware frame pacing, power draw or thermal performance.

## 5. Outstanding M1 acceptance work

- [x] Exact-head Linux build and complete-scene render.
- [x] Fresh 0.30 candidate PNG and native-resolution visual inspection.
- [x] Linux and Windows automated tests; MSRV; dependency policy; CodeQL.
- [ ] Re-run exact-head CI after the telemetry-artifact path correction.
- [ ] Verify the next artifact contains both the candidate PNG and raw runtime JSON.
- [ ] Validate windowed/resizable operation and F11 borderless fullscreen on a real desktop display.
- [ ] Measure frame pacing and unattended/idle resource behaviour on target hardware.
- [ ] Obtain maintainer's final visual acceptance decision.

No later-milestone work is authorised by this audit. The RootCause source remains the pinned offline CLI R16 asset; no RootCause runtime dependency is introduced.

## 6. Decision

The 0.30 candidate is rendered, the scene passes automated content checks, the process survives the sustained observation, all current CI and CodeQL gates pass, and the visual refinement is preferable in this review. M1 nevertheless remains **ACTIVE / NOT ACCEPTED** until the corrected evidence artifact is verified and real-desktop/target-hardware acceptance is complete.


## 7. Telemetry artifact path follow-up — 2026-12-27

The first artifact-path correction exposed a second, narrower mismatch. CI run [52160419747](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52160419747) successfully rebuilt the application, rendered the candidate, completed the 60-second observation, generated and validated all 12 JSON samples inside the job container, and captured the second frame. Its explicit evidence-file step then failed because `${{ github.workspace }}` expanded to the host path `/home/runner/work/...`, whereas the file exists in the container mount at `$GITHUB_WORKSPACE` (`/__w/uews_simulation_vivarium/uews_simulation_vivarium`). The artifact action consequently uploaded only the PNG, and the all-target Linux tests were skipped on this attempt. Windows, MSRV and dependency-policy jobs passed; CodeQL passed.

This is now corrected in workflow commit `3f1b6d0`:

- The evidence verification step uses the container's `$GITHUB_WORKSPACE` environment path.
- The upload action addresses the JSON relative to the checked-out workspace (`target/m1-evidence/vivarium-m1-runtime.json`) rather than using the host-side expression.
- The PNG remains at the proven runner temporary path.

The failed run's rendered PNG is valid and visually matches the candidate reviewed above; the failure is in artifact-path verification, not in rendering or telemetry generation. A fresh workflow run on `3f1b6d0` must prove that the verification step passes, that the artifact contains two files, and that Linux all-target tests execute. Until then, raw JSON publication remains unverified.


## 8. Second artifact-publication diagnosis and workflow correction — 2026-12-27

CI [52162648803](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52162648803) isolated the remaining failure to the separate host-shell evidence-verification step. The Bevy render, 60-second observation, twelve-sample telemetry generation and JSON schema validation all succeeded. The artifact uploader itself found **two files** and published artifact [17997613682](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52162648803/artifacts/17997613682). The immediately preceding verification step nevertheless failed because it tested the container workspace path from the host shell; this is the same host/container path boundary that the prior correction had not fully removed. Consequently the Linux job stopped before all-target tests, even though the artifact upload contained both evidence files. Windows, MSRV, dependency policy and CodeQL passed on this source head.

Workflow commit `1ab18cd` removes that invalid host-shell check and makes the artifact upload action the enforcing gate:
- Upload is conditional on the render/smoke stage having succeeded.
- Both the runner-temporary PNG and workspace-relative runtime JSON are mandatory.
- `if-no-files-found: error` makes a missing file fail the upload itself, using the path resolver already demonstrated to locate both files.
- Linux all-target tests run after successful evidence publication.

This removes the duplicate cross-container path interpretation rather than adding another path workaround. A fresh exact-head CI run must now prove that the two-file artifact uploads and Linux tests complete. The previous two-file artifact demonstrates that the data is already being produced and can be packaged; it does not count as a successful job because the redundant verification step failed.

**Disposition:** M1 remains ACTIVE / NOT ACCEPTED. The candidate image has been rendered and visually reviewed; raw telemetry is now present in artifact 17997613682. The outstanding automated gate is a green run after commit 1ab18cd. Native desktop behaviour, target-GPU performance and maintainer acceptance remain open.


## 15. Exact-head candidate verification — 27 December 2026

The post-correction workflow is now green. CI [52167656256](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52167656256) completed successfully on `1ab18cd2184373880214e96d02a5b6c27499c061`; CodeQL [52167656321](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52167656321) passed Rust and GitHub Actions analysis. The Linux job passed build, Clippy, render/smoke, 60-second runtime observation, evidence upload and all-target tests (16 app + 2 core). Windows, MSRV and dependency-policy jobs passed.

The smoke log confirms that the render appeared after 3 seconds and passed full-scene checks: sky 22.03%, ocean 68.65%, sand 3.69%, vegetation 2.04%. The app remained alive for 60.0 seconds; interval telemetry contains 12 samples, average CPU 277.99% of one logical CPU and maximum RSS 509,280 KiB. The second 1280×720 frame and clean shutdown passed. The upload log explicitly states **2 files uploaded**; [artifact 18000535581](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52167656256/artifacts/18000535581) contains the render and raw runtime JSON. SHA-256 of the uploaded ZIP: `a5666730fe4dd6e96ef03ae0beca6cd058e47135bb53391048fdba9bf27e1234`.

This closes the exact-head automated evidence and Linux-test gate. The llvmpipe CPU/RSS values are software-rendering observations on a two-vCPU CI runner, not target-GPU efficiency or power evidence. M1 remains ACTIVE / NOT ACCEPTED until native desktop resize/F11 behaviour, target-GPU frame pacing/idle-resource measurements and maintainer visual sign-off are complete. The earlier section 14 statement that a fresh run was pending is superseded by this section.


## Coastal-shallows implementation audit — 2026-12-27

A focused M1 shoreline improvement is committed in main: a static graded shallows mesh following the island's coastline. The implementation is documented in [the coastal-shallows dossier](m1-coastal-shallows.md). Initial CI exposed rustfmt differences and two Windows Clippy findings; the formatting was corrected in c75e2ef and the lint findings in 24833a6. The corrected exact-head CI 52171637354 and CodeQL 52171637375 are queued. No rendered result or visual acceptance is claimed yet. The existing automated M1 baseline remains verified, but this new change has not passed its own verification gate.
