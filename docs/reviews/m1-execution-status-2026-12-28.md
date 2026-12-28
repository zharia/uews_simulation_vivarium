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
