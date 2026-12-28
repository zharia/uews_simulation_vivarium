# M1 Candidate Evidence Report — 28 December 2026

**Disposition:** CI VERIFIED; VISUAL ACCEPTANCE PENDING  
**Source revision:** [7f6c61628cc16fa68958fcc6df8f6652ee37172e](https://github.com/zharia/uews_simulation_vivarium/commit/7f6c61628cc16fa68958fcc6df8f6652ee37172e)  
**CI run:** [52192943212 — success](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943212)  
**CodeQL run:** [52192943230 — success](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943230)  
**Artifact:** [vivarium-m1-render, ID 18009198241](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943212)  
**Artifact SHA-256:** `09bf1b56dc5dec93cc07c1cbd7bfe4eb1db6d48bd9f8a70c4e7838d6d35ee5e3`  
**Artifact retention:** GitHub reports expiry at 4 January 2027, 00:30:53 UTC.

## 1. Verification result

The exact source revision above completed the full CI workflow successfully. Every substantive job passed:

| Gate | Result |
|---|---|
| Windows 2025 compile | PASS |
| Windows Clippy | PASS |
| Windows tests | PASS |
| Minimum supported Rust version (1.97.1) | PASS |
| Dependency licences, advisories, bans and sources | PASS |
| Linux asset provenance | PASS |
| Linux formatting and action-pin checks | PASS |
| Linux smoke/runtime script validation | PASS |
| Linux workspace compile and Clippy | PASS |
| Linux application build and 60-second runtime smoke | PASS |
| Linux render and runtime evidence capture | PASS |
| Evidence artifact upload | PASS |
| Linux all-target tests | PASS |
| CodeQL Rust analysis | PASS |
| CodeQL GitHub Actions analysis | PASS |

The pull-request dependency-review job was skipped because this was a push workflow, not a pull request. This is expected and is not a failed gate.

## 2. Render evidence

The artifact contains a 1280 × 720 RGB PNG captured from the application window on the exact candidate revision. The image file SHA-256 is:

`2724a32488758d14249034087180da18d4e755c08f92a2547d82c8de794fb847`

The workflow's capture and smoke checks passed. They establish that the application rendered a non-blank frame, remained alive during the observation window, produced a second frame, and shut down cleanly.

**Important distinction:** automated capture success is not an aesthetic review. The image is now available for human examination, but the visual acceptance matrix has not yet been independently scored. In particular, automated checks do not prove the quality of the island silhouette, terrain relief, transparency, substrate contribution, shoreline continuity, water motion or overall composition.

## 3. Runtime observation

The accompanying JSON report uses schema `vivarium.runtime-observation.v1`.

| Metric | Observed |
|---|---:|
| Observation duration | 60.001 s |
| Samples | 12 |
| Sampling interval | 5 s |
| Average CPU | 274.361% of one logical CPU |
| Maximum RSS | 519,036 KiB (about 507 MiB) |
| Sampled RSS range | 518,916–519,036 KiB |

CPU is computed from interval deltas of `/proc/<pid>/stat` user + system CPU ticks, not the lifetime-average percentage reported by `ps`. RSS is read from `/proc/<pid>/status`.

### Interpretation

The process used approximately 2.74 logical-CPU equivalents on average in this run. Memory remained tightly bounded during the one-minute observation, with only 120 KiB between the minimum and maximum sampled RSS.

This is a diagnostic result from Mesa llvmpipe software Vulkan on a GitHub-hosted Linux runner. It is **not** representative of a physical GPU, target desktop performance, GPU frame pacing, or power consumption. The CPU figure principally characterises the software-rendering CI environment; it must not be used as a product performance target.

## 4. What this evidence closes

- Exact-head CI is green across Linux and Windows.
- The configured Rust MSRV and dependency-policy checks are green.
- Exact-head CodeQL is green for both analysed languages.
- The application completed its 60-second Linux smoke observation.
- The current candidate produced a fresh 1280 × 720 render and machine-readable runtime report.
- The artifact is published and its digest is recorded.

## 5. What remains before M1 acceptance

| Acceptance area | State | Required evidence |
|---|---|---|
| Source/asset provenance and automated quality | CLOSED | Successful exact-head CI |
| Runtime stability smoke | CLOSED (CI environment) | 60-second observation and clean exit |
| Render capture availability | CLOSED | Exact-head 1280 × 720 PNG |
| Visual composition and terrain quality | OPEN | Human review against the evaluation matrix |
| Shallow-water transparency and substrate contribution | OPEN | Human review of the captured image |
| Shoreline and outer-ocean integration | OPEN | Human review at native resolution |
| Animated-water character | OPEN | Runtime observation on a suitable display |
| Native desktop resize and F11 round trip | OPEN | Native desktop validation |
| Target-GPU frame-time distribution and resource use | OPEN | Physical target-GPU measurement |
| Maintainer visual sign-off | OPEN | Explicit acceptance decision |

## 6. Review protocol

Use the [M1 Evaluation Pack](m1-evaluation-pack.md) as the review rubric. Review the supplied image at native resolution. Score each visual criterion as pass, concern or fail, and record specific defects with their location and impact. Do not change protected camera, terrain, coastline, ocean datum or composition invariants to compensate for an unverified aesthetic preference.

Native desktop validation should record renderer/driver, resolution, resize and F11 behaviour, frame-time p50/p95/p99, idle CPU/GPU activity and memory. The software-rendered CI figures above are not a substitute.

## 7. Decision

**M1 remains ACTIVE / NOT ACCEPTED.** The automated engineering gates are now complete, and the exact-head visual/runtime artifact is available. Acceptance is held only on the remaining visual and native-target validation gates listed above. M2 remains NOT STARTED.

This report supersedes earlier checkpoint statements that CI capture, artifact upload, Linux tests or CodeQL were still pending. The chronological checkpoint history remains in the execution-status ledger.
