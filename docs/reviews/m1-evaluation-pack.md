# Vivarium M1 — Evaluation Pack

**Review date:** 28 December 2026  
**Project:** `zharia/uews_simulation_vivarium`  
**Current source candidate:** `7f6c61628cc16fa68958fcc6df8f6652ee37172e`  
**Current documentation head:** `0527ce0f746892c14a1ded580971b8ab528ed5c3`  
**Release disposition:** **M1 ACTIVE — NOT ACCEPTED**  
**M2:** Not started

This pack is the single entry point for evaluating the M1 island-and-coast scene. It distinguishes source-level implementation, automated verification, render evidence and acceptance still requiring human/target-machine judgement. A green unit test is not visual sign-off; a headless software-renderer capture is not target-GPU performance evidence.

## 1. What M1 is intended to deliver

A compact, irregular miniature island in broad blue negative space: softly sculpted green interior, a sandy coastal rim and a visually integrated shallow-water shelf. The composition is deliberately restrained. The scene is not yet a weather, ecology, fauna or full environmental simulation.

### Protected composition invariants

The following are not open for opportunistic redesign during M1 acceptance:

- Observer camera position `(0, 13, 24)`, target `(0, 1, 0)`, 60° field of view.
- Island silhouette, heightfield source and shoreline placement.
- Ocean datum and broad ocean plane.
- Established sandy rim and green upland relationship.
- Miniature-island scale and surrounding negative space.

Terrain provenance remains the pinned RootCause R16 offline asset. RootCause is not added as an application runtime dependency or startup executable.

## 2. Implemented scene and water treatment

### Terrain and coastal shelf

- Terrain source heightfield: 129 × 129 samples, 33,282 bytes.
- Terrain scale: `(5.5, 1.0, 4.0)`; translation: `(0, -0.59, 0)`.
- Ocean datum: −1.12 m; beach shoreline local height: −0.53.
- Ocean plane: 240 m.
- Coastal shelf: coastline-conforming annular mesh, 256 angular segments × 12 radial intervals.
- Shelf mesh: 3,328 vertices, 3,072 quads / 6,144 triangles, approximately 202 KiB of vertex and index payload before engine/GPU allocation overhead.
- Geometry tests cover triangle winding, non-degeneracy, finite attributes and seam closure.

### Water material

The shallow shelf uses a dedicated WESL material extension layered over the deep-ocean plane. Vertex alpha fades from the shore towards offshore water so the underlying ocean contributes to the visible colour. Two low-frequency directional wave fields create broad, restrained luminance movement (±3.5%); the shelf mesh itself remains static.

This is an illustrative shallow-water treatment, not a fluid solver. It intentionally avoids CPU mesh deformation, a per-vertex simulation grid, additional geometry and new dependencies.

### Long-uptime animation stability

Wave phases are independently reduced modulo (2\pi). Elapsed time and modulo arithmetic use `f64`; only the bounded phase values are converted to the shader's `f32` uniform.

The latest regression suite tests:
- Finite, bounded phase values at startup-scale and long-uptime values.
- A one-millisecond increment at (10^9) seconds changes both phases.
- Each signed phase wraps on the expected side of the seam.
- Sine/cosine state remains continuous across each independent wrap.

The latest test-hardening source is `7f6c61628cc16fa68958fcc6df8f6652ee37172e`. It is a numerical-stability and test-quality change; it does not alter the visual field, material response, geometry, camera or composition.

## 3. Automated verification

### Current candidate

Exact-head workflows for `7f6c616`:

- [CI run 52192943212](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943212)
- [CodeQL run 52192943230](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943230)

At the time of this pack's preparation, CI was queued/in progress and CodeQL was pending/in progress. Therefore this pack does **not** claim exact-head CI success, CodeQL success, or a fresh render from `7f6c616`.

The preceding `0851910` run had completed dependency-policy and MSRV jobs successfully, while Windows and Linux quality jobs remained in progress. Those results are not a substitute for exact-head checks after the subsequent test changes.

### Last fully verified render baseline

The last fully verified source/render baseline is `e84d2420bb366316e959081edb8713a972e8d993`, CI run [52184008195](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195), artifact `18005578584`.

That run passed Linux build, render/smoke capture, Linux tests, Windows compilation/Clippy/tests, MSRV, dependency policy and CodeQL. Linux tests at that baseline reported 21 application tests and 2 core tests passing.

**Important:** this is historical baseline evidence, not a render of the current phase-precision candidate. The workflow artifact expires according to GitHub's retention policy; its previously recorded expiry was 3 January 2027.

## 4. Runtime telemetry baseline and interpretation

The verified baseline used Mesa llvmpipe software Vulkan on a GitHub-hosted Linux runner:

| Measure | Baseline observation |
|---|---:|
| Observation duration | 60.0 seconds |
| Samples | 12 |
| Average CPU | 276.95% of one logical CPU |
| Maximum RSS | 515,604 KiB |
| Renderer | Mesa llvmpipe software Vulkan |

These figures are diagnostic measurements of a software renderer. They are **not** representative of discrete-GPU performance, power draw, thermal behaviour or frame pacing. They should not be used as a product performance target.

The capture harness verifies a 1280 × 720 non-blank application-window frame, representative sky/ocean/sand/vegetation colour regions, continued process lifetime, a second post-observation frame and a structured runtime report. These automated image checks establish capture completeness, not artistic quality, transparency correctness or absence of subtle visual artefacts.

## 5. Visual acceptance matrix

The following require direct inspection of a fresh current-head render at native resolution. The automated checks cannot sign these off.

| Area | Acceptance criterion | Current disposition |
|---|---|---|
| Island silhouette | Irregular, compact and legible; no unintended clipping | Awaiting visual review |
| Terrain | Softly sculpted green interior; tonal bands do not read as hard contour stripes | Awaiting visual review |
| Sandy rim | Continuous, natural transition; no detached fragments or harsh boundary | Awaiting visual review |
| Shallow water | Transparent-looking layered colour; substrate visibly influences nearshore water | Awaiting visual review |
| Shoreline | No visible gaps, z-fighting, flicker or detached shelf | Awaiting visual review |
| Ocean integration | Shelf fades naturally into broad blue negative space | Awaiting visual review |
| Animation | Slow, broad, restrained movement; no phase jumps or distracting shimmer | Awaiting visual review |
| Composition | Camera and miniature-world framing remain as approved | Protected; visual confirmation pending |

A screenshot that merely contains the four expected colour classes is insufficient to accept any row in this matrix.

## 6. Native desktop and target-hardware acceptance

These checks cannot be completed by the GitHub-hosted llvmpipe job:

1. Launch the application on the target desktop/GPU and confirm the expected renderer is active.
2. Exercise window resize at several aspect ratios; check that the island remains composed and the scene does not expose clipping or broken projection.
3. Toggle F11 into borderless fullscreen and back; verify the window returns to a usable resizable state.
4. Observe frame-time distribution during idle scene presentation, not just average FPS. Record p50, p95 and p99 frame times and any sustained spikes.
5. Observe idle CPU/GPU utilisation and memory after warm-up.
6. Inspect water at native resolution for transparency, substrate contribution, shoreline artefacts, aliasing and animation smoothness.
7. Record GPU model, driver, display resolution, renderer/backend and capture conditions alongside measurements.

Do not infer target-GPU performance from the software-renderer baseline.

## 7. Reproduction

From a checkout of the candidate revision:

```bash
git checkout 7f6c61628cc16fa68958fcc6df8f6652ee37172e
cargo fmt --all -- --check
cargo test --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

The CI workflow additionally performs platform-specific compilation, dependency policy and the Linux headless render/runtime capture. The Linux capture explicitly selects Mesa llvmpipe, runs the application under Xvfb, captures the application window at 1280 × 720, observes it for 60 seconds and writes JSON telemetry under `target/m1-evidence/`.

For a target desktop, launch the built `vivarium` application normally; use F11 to toggle borderless fullscreen. The exact build/run environment should be recorded with the review.

## 8. Decision and remaining work

**Decision: do not accept M1 yet.**

The scene has a defined composition, provenance-controlled terrain, a topology-tested coastal shelf, a dedicated layered shallow-water material, bounded long-running animation phases and a meaningful automated capture/telemetry harness. The remaining blockers are evidential rather than a licence to expand scope:

- Complete exact-head CI and CodeQL for `7f6c616`.
- Produce a fresh render and runtime evidence from that exact source revision.
- Inspect that render against the visual acceptance matrix and correct any defects before asking for sign-off.
- Complete native desktop resize/F11 and target-GPU observations.
- Record explicit M1 acceptance or the remaining defects.

No M2 features should be started to disguise or bypass these acceptance gates. M1 remains **ACTIVE / NOT ACCEPTED**.


## Exact-head checkpoint — 28 December 2026

The source candidate remains [7f6c616](https://github.com/zharia/uews_simulation_vivarium/commit/7f6c61628cc16fa68958fcc6df8f6652ee37172e). At the latest job-level inspection, CI [52192943212](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943212) had passed Windows compile/Clippy/tests, Rust 1.97.1 MSRV and dependency policy. Linux provenance, formatting, action-pin and smoke-script validation had passed; Linux compilation was still running. Linux Clippy, scene capture, artifact upload and Linux tests were pending. CodeQL [52192943230](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943230) had passed Actions analysis while Rust analysis remained in progress. No artifact existed for the exact-head run at this checkpoint.

This is a partial pass, not a green pipeline. The historical e84d242 render artifact remains the last fully verified render and is not evidence for 7f6c616. The current source change is test-only hardening of phase precision and wrap-boundary assertions; no visual response or scene invariant changed. See [the M1 execution status](m1-execution-status-2026-12-28.md) for the concise authoritative checkpoint. M1 remains ACTIVE / NOT ACCEPTED; M2 remains NOT STARTED.


## Superseding Linux checkpoint — 28 December 2026

The Linux job has since advanced beyond compilation: provenance validation, formatting, action-pin validation, smoke/runtime script validation, workspace compilation and Clippy have all passed. The bounded build/smoke/render capture is now running. Artifact publication and Linux tests remain pending. Windows quality, Rust 1.97.1 MSRV and dependency policy have passed. CodeQL Actions analysis has passed; Rust analysis remains in progress. This supersedes the earlier checkpoint in this pack that described Linux compilation as still running. Exact-head CI is not yet green and no fresh render artifact is available. See [M1 execution status](m1-execution-status-2026-12-28.md).


## Superseding verification checkpoint — 28 December 2026

CodeQL run [52192943230](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943230) has completed successfully, including Rust and GitHub Actions analysis. CI [52192943212](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943212) remains in progress. Windows quality, MSRV, dependency policy and Linux compilation/Clippy have passed. The Linux job is still in its bounded 35-minute smoke/render-capture step; artifact upload and Linux tests remain pending. No exact-head artifact exists yet. This supersedes the previous note that CodeQL Rust analysis was still running. M1 remains ACTIVE / NOT ACCEPTED.


## Exact-head CI and security checkpoint — 28 December 2026, 00:29 UTC

Source candidate: [7f6c61628cc16fa68958fcc6df8f6652ee37172e](https://github.com/zharia/uews_simulation_vivarium/commit/7f6c61628cc16fa68958fcc6df8f6652ee37172e).

- [CodeQL 52192943230](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943230): **success**, both Rust and GitHub Actions analyses complete.
- [CI 52192943212](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943212): still in progress. Windows compile/Clippy/tests, Rust 1.97.1 MSRV, dependency policy, Linux provenance, formatting, action-pin validation, smoke-script validation, Linux workspace compilation and Clippy have passed.
- Linux's bounded build/smoke/render-capture step remains active. Artifact upload and Linux all-target tests have not begun. No artifact is available for this exact source head.

The only active step has not yet exceeded its configured 35-minute bound at the time of this checkpoint. This is not a failed run, but neither is it a completed verification. The prior e84d242 artifact remains historical only. Do not score the visual matrix from that older image as if it represented this candidate.

The source delta is test-only: it strengthens long-uptime phase precision and verifies the orientation of both wrap seams. No scene, material, shader, camera or geometry response changed. If the capture completes, evaluate the exact-head PNG using the visual matrix above; if it times out/fails, use the actual job evidence to diagnose it. Avoid speculative visual changes. M1 remains ACTIVE / NOT ACCEPTED; M2 remains NOT STARTED. The [execution status ledger](m1-execution-status-2026-12-28.md) is the concise status authority.


## Exact-head evidence now available — 28 December 2026

The previously pending candidate run has completed successfully. [CI 52192943212](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943212) passed Linux, Windows, MSRV and dependency-policy jobs, including Linux build, 60-second runtime smoke, render capture, artifact upload and all-target tests. [CodeQL 52192943230](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943230) passed Rust and GitHub Actions analyses. Both runs apply to source [7f6c61628cc16fa68958fcc6df8f6652ee37172e](https://github.com/zharia/uews_simulation_vivarium/commit/7f6c61628cc16fa68958fcc6df8f6652ee37172e).

The published [vivarium-m1-render artifact, ID 18009198241](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943212), contains a fresh 1280×720 PNG and runtime JSON. Artifact SHA-256: `09bf1b56dc5dec93cc07c1cbd7bfe4eb1db6d48bd9f8a70c4e7838d6d35ee5e3`. Runtime: 60.001 seconds, 12 samples, average 274.361% of one logical CPU, maximum RSS 519,036 KiB. The run used Mesa llvmpipe software Vulkan; performance and power conclusions cannot be extrapolated to target GPUs.

The fresh render is available, but it has not yet been independently visually scored. Automated capture is not visual sign-off. Keep the visual acceptance matrix, native desktop resize/F11 checks and target-GPU measurements OPEN. M1 remains ACTIVE / NOT ACCEPTED; M2 remains NOT STARTED. See the [M1 Candidate Evidence Report](m1-candidate-evidence-2026-12-28.md) for the evidence digest, interpretation, review protocol and gate-by-gate disposition.


## Superseding visual inspection — exact-head capture — 28 December 2026

The exact-head PNG from source `7f6c61628cc16fa68958fcc6df8f6652ee37172e` (artifact `18009198241`) has now been directly inspected at 1280×720. The review is recorded in [M1 Visual Inspection](m1-visual-inspection-2026-12-28.md). The image establishes a rendered island, but the shallow-water shelf is **not visually established**: no distinct turquoise shelf, transparent layering or substrate contribution is discernible. The sandy rim is broad and nearly uniform; the island occupies a small central region against a largely uninterrupted blue field. The still cannot establish animation or target-GPU behaviour.

This finding supersedes the prior statement that the exact-head image had not been visually inspected. It does not constitute maintainer sign-off. Do not create another cosmetic image variant. The remaining native desktop checks (resize/F11 and target-GPU measurements) still require a physical desktop. M1 remains ACTIVE / NOT ACCEPTED; M2 remains NOT STARTED.
