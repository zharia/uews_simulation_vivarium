# M1 execution status — 28 December 2026

**Status authority:** This note supersedes older chronological status paragraphs in the README and review documents where their candidate, workflow or acceptance statements conflict with the facts below.
**Source candidate:** [7f6c61628cc16fa68958fcc6df8f6652ee37172e](https://github.com/zharia/uews_simulation_vivarium/commit/7f6c61628cc16fa68958fcc6df8f6652ee37172e)
**Milestone:** M1 ACTIVE — NOT ACCEPTED. M2 NOT STARTED.

## Exact-head verification

- [CI 52192943212](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943212), run 502, is still in progress against the exact source candidate.
- Passed jobs: Windows 2025 compile/Clippy/tests; Rust 1.97.1 MSRV; dependency policy.
- Linux quality has passed provenance validation, lockfile bootstrap, formatting, action SHA-pin checks and smoke/runtime script validation. Linux compilation is still running. Clippy, render/runtime capture, artifact upload and Linux tests have not yet run.
- No artifact is published for this run at this checkpoint.
- [CodeQL 52192943230](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943230) is still in progress. GitHub Actions analysis passed; Rust analysis is running.

These partial results are exact-head evidence, but not a green pipeline. The last complete render evidence remains the historical e84d242 baseline artifact [18005578584](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195/artifacts/18005578584). It is not a render of 7f6c616.

## Source review

The current source refinement strengthens numerical regression coverage for the two independently wrapped water-wave phases. It proves that a one-millisecond increment at one billion seconds changes both phase outputs and asserts the expected side of each modulo seam before checking trigonometric continuity. It does not change shader fields, wave rates, material response, terrain, geometry, camera or composition.

The current code candidate has not yet produced a fresh render. The automated smoke harness's colour-region checks cannot substitute for direct visual inspection of transparency, substrate contribution, shoreline artefacts or animation quality.

## Acceptance gates

1. Exact-head CI completes successfully, including Linux Clippy, render/runtime capture, artifact publication and Linux tests.
2. Exact-head CodeQL completes successfully.
3. The new render and runtime report are inspected against the [M1 Evaluation Pack](m1-evaluation-pack.md).
4. Native desktop resize and F11 round-trip are verified.
5. Target-GPU frame-time distribution and idle-resource observations are recorded.
6. The maintainer explicitly accepts M1.

Do not begin M2 to bypass these gates. Do not represent llvmpipe telemetry as target-GPU performance.
