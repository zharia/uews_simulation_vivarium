# M1 execution status — 28 December 2026

**Status authority:** This note supersedes older chronological status paragraphs in the README and review documents where their candidate, workflow or acceptance statements conflict with the facts below.
**Source candidate:** [7f6c61628cc16fa68958fcc6df8f6652ee37172e](https://github.com/zharia/uews_simulation_vivarium/commit/7f6c61628cc16fa68958fcc6df8f6652ee37172e)
**Milestone:** M1 ACTIVE — NOT ACCEPTED. M2 NOT STARTED.

## Exact-head verification

- [CI 52192943212](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943212), run 502, remains in progress against the exact source candidate.
- Passed: Windows 2025 compilation, Clippy and tests; Rust 1.97.1 MSRV; dependency policy.
- Passed on Linux: asset provenance validation, lockfile bootstrap, formatting, action SHA-pin checks, smoke/runtime script validation, workspace compilation and Clippy.
- Linux is now executing the bounded M1 build/smoke/render capture step. Artifact upload and Linux all-target tests have not yet started. No artifact is published for this run at this checkpoint.
- [CodeQL 52192943230](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943230) remains in progress. GitHub Actions analysis passed; Rust analysis is running.

This is a substantial partial pass, not a green pipeline. The last complete render evidence remains the historical e84d242 baseline artifact [18005578584](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195/artifacts/18005578584). It is not a render of 7f6c616.

## Source review

The current source refinement strengthens numerical regression coverage for the two independently wrapped water-wave phases. It proves that a one-millisecond increment at one billion seconds changes both phase outputs and asserts the expected side of each modulo seam before checking trigonometric continuity. It does not change shader fields, wave rates, material response, terrain, geometry, camera or composition.

The source review found no further in-scope code defect that can responsibly be changed without a fresh render or target-GPU evidence. The next source change should be driven by the current render review, not speculative material or geometry adjustment.

## Acceptance gates

1. Exact-head CI completes successfully, including Linux render/runtime capture, artifact publication and Linux tests.
2. Exact-head CodeQL completes successfully.
3. The new render and runtime report are inspected against the [M1 Evaluation Pack](m1-evaluation-pack.md).
4. Native desktop resize and F11 round-trip are verified.
5. Target-GPU frame-time distribution and idle-resource observations are recorded.
6. The maintainer explicitly accepts M1.

Do not begin M2 to bypass these gates. Do not represent llvmpipe telemetry as target-GPU performance.


## Superseding verification checkpoint — 28 December 2026, 00:29 UTC

This checkpoint supersedes the earlier in-progress details above.

- Exact source remains [7f6c61628cc16fa68958fcc6df8f6652ee37172e](https://github.com/zharia/uews_simulation_vivarium/commit/7f6c61628cc16fa68958fcc6df8f6652ee37172e).
- [CodeQL 52192943230](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943230) is **complete and successful**: both Rust and GitHub Actions analyses passed.
- [CI 52192943212](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943212) remains in progress. Windows compilation, Clippy and tests passed. Rust 1.97.1 MSRV and dependency policy passed. Linux provenance, formatting, action-pin validation, smoke/runtime script validation, workspace compilation and Clippy all passed.
- The sole active Linux step is the bounded build + 60-second runtime smoke + render capture. It has not yet completed. Artifact upload and Linux all-target tests remain pending; the run has published no artifact.
- The capture step is still inside the workflow's 35-minute bound at this checkpoint. No failure has been reported. Its eventual result is not assumed.

### Source and evidence interpretation

The current source delta is regression-test hardening only: long-uptime millisecond distinguishability and explicit modulo-seam orientation assertions. The renderer, shader response, geometry, camera and composition are unchanged. The prior e84d242 image remains historical evidence and must not be presented as a render of 7f6c616.

The next decision is evidence-driven: if capture completes, review its exact-head PNG and telemetry; if it fails or reaches the bound, inspect the job's failure/log evidence before changing source. Do not make speculative visual changes in the absence of a current render. M1 remains **ACTIVE / NOT ACCEPTED**; M2 remains **NOT STARTED**.


## Final exact-head verification result — 28 December 2026, 00:31 UTC

This section supersedes all earlier statements in this chronological ledger that CI, render capture, artifact upload, Linux tests or CodeQL were still pending.

- Source: [7f6c61628cc16fa68958fcc6df8f6652ee37172e](https://github.com/zharia/uews_simulation_vivarium/commit/7f6c61628cc16fa68958fcc6df8f6652ee37172e).
- [CI run 52192943212](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943212): **SUCCESS**. Linux, Windows, MSRV and dependency-policy jobs all passed. Linux render/runtime capture, artifact upload and all-target tests passed.
- [CodeQL run 52192943230](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943230): **SUCCESS**, Rust and GitHub Actions analyses.
- Published artifact: [vivarium-m1-render / 18009198241](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943212), SHA-256 `09bf1b56dc5dec93cc07c1cbd7bfe4eb1db6d48bd9f8a70c4e7838d6d35ee5e3`, expires 4 January 2027 00:30:53 UTC.
- Captured image: 1280×720 RGB PNG, SHA-256 `2724a32488758d14249034087180da18d4e755c08f92a2547d82c8de794fb847`.
- Runtime observation: 60.001 seconds, 12 samples, average 274.361% of one logical CPU, maximum RSS 519,036 KiB. Renderer was Mesa llvmpipe software Vulkan; these are not target-GPU performance/power measurements.

### Current disposition

Automated engineering verification and exact-head render capture are CLOSED. The image has not been independently visually scored in this review pass; automated smoke checks do not establish aesthetic quality or transparent-water appearance. Visual matrix review, native desktop resize/F11 validation, target-GPU frame-time/resource measurements and explicit maintainer sign-off remain OPEN. M1 is therefore **ACTIVE / NOT ACCEPTED**; M2 is **NOT STARTED**.

The complete review dossier, including evidence interpretation, runtime table, limits and remaining acceptance matrix, is [M1 Candidate Evidence Report](m1-candidate-evidence-2026-12-28.md). The broader rubric remains the [M1 Evaluation Pack](m1-evaluation-pack.md).


## Exact-head visual inspection — 28 December 2026

The exact-head artifact from source `7f6c61628cc16fa68958fcc6df8f6652ee37172e` was downloaded and its 1280×720 PNG inspected directly. The review is recorded in [M1 Visual Inspection](m1-visual-inspection-2026-12-28.md) and linked from the [M1 Evaluation Pack](m1-evaluation-pack.md).

**Finding:** the shallow-water shelf is not visually established in the still: no distinct turquoise shelf, transparent layering or substrate contribution is discernible. The island, broad sandy rim and blue field render; the sand is nearly uniform, and the frame remains visually sparse. This is not a maintainer acceptance decision. A still cannot verify animated water or target-GPU behaviour.

The roadmap pointer now makes the next action explicit: determine on a native running render whether the shelf is absent or merely illegible in the llvmpipe still; correct only a reproducible defect. Native display resize/F11 validation and target-GPU measurements remain unavailable to this hosted session. M1 remains ACTIVE / NOT ACCEPTED; M2 remains NOT STARTED.
