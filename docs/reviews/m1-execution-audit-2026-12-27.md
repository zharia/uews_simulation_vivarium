# M1 execution audit — 2026-12-27

**Disposition:** M1 remains ACTIVE / NOT ACCEPTED. M2 remains NOT STARTED.  
**Application source:** `cd17d207349e79ea42fedf930305f7b20a6f5c68`  
**Workflow-only head:** `f00cbe9f21f384c85f9e1fa9d297e9109527e1a6`  
**CI:** [run 52157730263](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52157730263)  
**CodeQL:** [run 52157730273](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52157730273)

## 1. Exact-head gate status

The CI run is on the exact workflow-only head `f00cbe9`; the application source candidate remains unchanged.

| Gate | Result |
|---|---|
| Asset provenance validation | PASS |
| Lockfile bootstrap check | PASS |
| Formatting | PASS |
| Action pin validation | PASS |
| Smoke/telemetry script syntax and integration test | PASS |
| Linux workspace compilation | PASS |
| Linux Clippy | PASS |
| Windows compilation | PASS |
| Windows Clippy | PASS |
| Windows all-target tests | PASS |
| Rust 1.97.1 MSRV | PASS |
| Dependency policy | PASS |
| Linux Bevy application build + capture | IN PROGRESS |
| Render artifact upload | PENDING |
| Linux all-target tests | PENDING |
| CodeQL Rust and Actions | PASS — run 52157730273 completed successfully |

At the latest API observation (19:22:56 UTC), CI run 52157730263 remained `in_progress`, and its Linux job was still in step 12, **Build, smoke-test and capture M1 scene**, which began at 19:14:48 UTC. The run's `updated_at` field had not advanced from 19:11:29 UTC. The job-log download endpoint returned `BlobNotFound`; there is therefore no accessible compiler or runtime output from which to diagnose a more specific cause. No artifact had been published. This is an observability limitation, not evidence of a particular compiler or renderer failure. CodeQL run 52157730273 has since completed successfully for both Rust and Actions analysis.

The build/smoke step has a 35-minute outer timeout. The nested Xvfb application wrapper has a 180-second timeout. The actual first-frame search has a 35-second internal deadline; after a valid frame is captured, the process is observed for 60 seconds, sampled at five-second intervals, checked alive, and captured again before clean shutdown.

## 2. Current material candidate — source review

The candidate shader uses six tonal bands and changes the previous hard midpoint quantisation into a smooth within-band transition:

- Lit luminance is clamped to [0, 1] and mapped into six bands.
- The fractional position within each band is eased using `smoothstep(0.2, 0.8, fraction)`.
- The resulting band luminance is used to scale the lit RGB value.
- Only 0.30 of the cel-treated colour is mixed back into the original PBR result.

The inspected baseline shader instead quantised each band to its midpoint and mixed 0.38 of that result. The candidate is therefore a conservative reduction in both edge harshness and treatment strength. It does not alter the mesh, terrain source, camera, ocean, lighting or material palette.

**Source-level assessment only:** the new interpolation should reduce visible hard band boundaries and lessen the risk of mottled transitions across shallow relief. That is a reason to render and inspect it, not proof that the image is better. The candidate has not been visually accepted because its exact-head PNG is not yet available.

## 3. Capture and telemetry integrity

The smoke path is deliberately stricter than a process-start test:

1. Build the actual Bevy application.
2. Require Mesa llvmpipe Vulkan rather than a mock renderer.
3. Wait for the real application startup marker.
4. Capture the application window and verify 1280×720 dimensions.
5. Check that the frame contains measurable sky, ocean, sand and vegetation pixel fractions; a blank or sky-only frame cannot pass.
6. Observe the same process for 60 seconds, sampling CPU tick deltas from `/proc/<pid>/stat` and resident memory from `/proc/<pid>/status` at five-second intervals.
7. Capture a second frame, verify its dimensions and non-blank image statistics, then shut down cleanly.

The CPU metric is an interval measurement relative to one logical CPU, not the lifetime-average `ps %CPU` value previously used. The telemetry is from Mesa llvmpipe software rendering and must not be represented as discrete-GPU utilisation, target-hardware frame pacing, power draw or thermal performance.

## 4. Outstanding M1 acceptance work

- [ ] Complete exact-head Linux application build and capture (step 12 remains in progress; no log or artifact is available yet).
- [ ] Obtain the fresh 0.30 candidate PNG and runtime JSON artifact.
- [ ] Inspect the candidate at native resolution; compare against the approved 0.38 baseline without changing the approved miniature-world camera/composition.
- [ ] Complete Linux all-target tests.
- [ ] Validate windowed/resizable operation and F11 borderless fullscreen on a real desktop display.
- [ ] Measure frame pacing and unattended/idle resource behaviour on target hardware.
- [ ] Record a final M1 acceptance decision only after the above evidence is available.

No later-milestone work is authorised by this audit. The RootCause source remains the pinned offline CLI R16 asset; no RootCause runtime dependency is introduced.

## 5. Decision

The source candidate is coherent and the non-render quality gates are green. The decisive visual and Linux runtime evidence is still absent. M1 therefore remains **ACTIVE / NOT ACCEPTED**. The prior 0.38 PNG remains a baseline only and must never be presented as the 0.30 candidate.
