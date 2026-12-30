

### Evidence-validator CI correction — 30 December 2026

Exact-head CI [52628534734](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52628534734) exposed a missing `validate_physical_ranges` definition in the Python evidence recorder: the call sites and regression cases existed, but the function itself was absent. The failure occurred in the script/regression-validation step, before compilation, rendering or the integrated weather sequence. The validator definition has now been restored in [32b83dc](https://github.com/zharia/uews_simulation_vivarium/commit/32b83dca7b8e7fd9d52ea02b315f906969d60247). It checks known regimes, finite atmospheric values, bounded humidity/cloud fractions and non-negative rainfall. The latest exact-head CI [52628869907](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52628869907) and CodeQL [52628869867](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52628869867) are pending; no pass is claimed until the regression step and downstream gates complete.



### Integrated lightning-to-thunder evidence — 30 December 2026

Source commits [8e0f413](https://github.com/zharia/uews_simulation_vivarium/commit/8e0f413883967a9b213e932ca650b49af553f532) and [b394762](https://github.com/zharia/uews_simulation_vivarium/commit/b394762e39080763a03b1fa09f6360a9ffefa86e) extend the accelerated production-seed Bevy evidence beyond classifying a thunderstorm from cloud/rain thresholds. The application now records each generated lightning strike and the actual transition into audible thunder, keyed by strike count and logical second. The evidence validator pairs arrivals with strikes and checks that the elapsed logical time is consistent with the distance-derived sound delay (within the one-second simulation-step quantisation). Invalid, missing, unmatched or prematurely arriving thunder fails the integrated trace. The integrated atmospheric event clock is also capped at exactly 86,400 logical seconds in evidence mode, preventing post-day events from contaminating the trace; ordinary application time remains unbounded.

The Python regression suite now covers a valid strike/arrival pair, premature thunder and unmatched arrivals. These changes are committed to `main`; no branches or pull requests were created. Exact-head CI [52628534734](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52628534734) and CodeQL [52628534712](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52628534712) are queued. On the immediately preceding source candidate [a42a89a](https://github.com/zharia/uews_simulation_vivarium/commit/a42a89a5727f4dc3c1e91e237239d51e9b93df6a), MSRV, Windows quality, dependency policy, Linux formatting, script validation, compilation and Clippy passed; CodeQL passed both analyses. Its Linux M1 application smoke/render step was still active when superseded, so no new exact-head render or integrated weather pass is claimed.

**M2 remains ACTIVE / NOT ACCEPTED.** The integrated application trace, virtual-ALSA playback check, physical-device thunder audibility and target-hardware GPU frame-pacing/cost/memory/power gates remain open pending evidence. Hosted CI cannot establish physical audibility or target-GPU performance. M3 remains PENDING.
## M2 integrated weather sequence boundary correction — 29 December 2026

The integrated production-seed Bevy run completed its 1,440 logical minutes but the first evidence recorder attempt rejected 1,443 consecutive samples (minutes 0–1442). The completion marker was emitted at minute 1440; the accelerated application advanced two further minutes before the host process observed the marker and stopped it. The validator's exact 1,441-sample requirement was correct and remains unchanged. The source now caps only integrated evidence-mode weather progression at minute 1440; ordinary operation remains uncapped. A regression test covers the exact boundary and ordinary progression beyond it. See [the M2 execution record](reviews/m2-integrated-weather-sequence-2026-12-29.md), source commits [0918563](https://github.com/zharia/uews_simulation_vivarium/commit/0918563642457c56fa268ceb21345e70504b8600) and [f00cb5f](https://github.com/zharia/uews_simulation_vivarium/commit/f00cb5f46bb0485def2c830438039961c12b7452).

The corrected source's exact-head CI [52617558518](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52617558518) and CodeQL [52617558549](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52617558549) were still executing at the time of this update. Windows and Rust 1.97.1 MSRV had passed; no corrected integrated-sequence pass is claimed until its evidence artifact is validated.

M2 remains **ACTIVE / NOT ACCEPTED**. Remaining gates: passing exact-head integrated 24-hour evidence; physical-device RB-09 thunder audibility; target-hardware GPU frame pacing, GPU cost, memory and idle/active power. M3 remains pending.

## M2 evidence update — 29 December 2026

**Current source head:** [3e72453](https://github.com/zharia/uews_simulation_vivarium/commit/3e72453ae582affe051809a563221cc300628235). Exact-head [CI 52572253219](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52572253219) and [CodeQL 52572253319](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52572253319) both passed. Windows and Linux each passed 37 application tests and 43 core tests; Rust 1.97.1 MSRV and dependency policy passed.

**Cloud morphology: ACCEPTED for M2 observer-scale presentation.** Fresh 1280×720 fair, overcast, rain and storm captures in [artifact 18167339209](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52572253219/artifacts/18167339209) were inspected at native resolution. The current connected three-column cumulus formation has a clearly elevated central turret and two lower condensate-bearing shoulders; it no longer reads as the rejected two-lobed shelf. The fair state retains faint, sparse cloud wisps; overcast, rain and storm show the connected volume with coherent precipitation and optical effects. All four images passed the non-blank check and all six pairwise visual-difference checks (normalised mean absolute pixel delta 0.023193–0.126177). The solver morphology and condensate-bridge thresholds were not relaxed.

**Normal-speed observation: PASS.** [M1/runtime artifact 18168337572](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52572253219/artifacts/18168337572) records a 165-second ordinary launch, 33 runtime samples, 602,772 KiB maximum RSS and 334.78% CPU relative to one logical core on llvmpipe. The natural-weather trace contains nine samples from world minute 0 through 80, with Fair → Unsettled → Wet progression, cloud cover rising from 0.380 to 0.662 and rainfall reaching 16.55 mm/hour. This is a normal-speed hosted software-renderer observation, not target-GPU evidence or a full-day application run. The separate production-seed 24-hour core regression covers deterministic daily replay.

**Four-state runtime and CPU benchmark evidence:** each preset was observed for 90 seconds with 18 telemetry samples. Peak RSS ranged from 587,036 to 593,212 KiB and average CPU was approximately 377% of one logical core on Mesa llvmpipe. [Performance artifact 18169795598](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52572253219/artifacts/18169795598) records 2,041.208 cloud-solver steps/s (24×12×24 grid; 14.11 million cell updates/s) and 4.509 million 16-cell hydrology minutes/s (10,000-minute workload, 2.218 ms). These are hosted CPU measurements only.

The spatial wind consumers are implemented and verified: the deterministic core sampler drives cloud advection and per-particle rain trajectories; the shallow-water shader applies matching local coast/interior shelter, upwind/lee exposure and bounded local gust variation. Cloud shadows are projected from vertically integrated solver condensate into a softened 2-D field, displaced by solar direction and sampled by the terrain material. Exact-head tests cover the wind sampler, rain exposure, ocean uniforms/phase and localised cloud-shadow field.

**M2 remains ACTIVE / NOT ACCEPTED.** Remaining gates are real-device verification of audible distance-delayed one-shot thunder; an integrated application-level normal-speed and accelerated deterministic sequence covering the representative weather regimes; and target-hardware GPU frame pacing, GPU cost, memory and idle/active power. Hosted llvmpipe and CPU benchmarks are not substitutes. The reduced warm-cloud model limitations remain explicit. M3 remains PENDING.

## North star

Deliver one beautiful, convincing, low-overhead tropical-island ambient world that continues to unfold without observer input.

Build the experience as a sequence of small, integrated, demonstrable vertical increments. Do not build a generic engine, framework, editor, physics simulator, asset platform or research project.

**Simulation methodology:** [Simulation Methods and Practices Register](design/simulation-methods-and-practices.md) is the canonical reference for the model's composition, adopted methods, validation and verification practices, process scheduling, ecological feedback and conditional techniques. It distinguishes accepted policy from implemented capability and does not change milestone order or authorise early implementation.

**Weather and environmental systems:** [Weather and Environmental Systems Specification](design/weather-and-environmental-systems.md) defines the dynamic tropical weather repertoire, atmospheric variables, spatial variation, causal ecological consequences, hydrology, persistence, validation and M2 exit criteria. It is design authority, not permission to start M2 early.

**Visual identity:** [Visual Style Guide](style/visual-style-guide.md) is the canonical art direction and rendering standard, including stylised naturalism, material-aware cel-shading, palette, composition, animation and visual acceptance. It defines design intent but does not authorise work ahead of the active milestone.

**Selective technique transfer:** [Hyperdimensional Boids transfer guidance](design/selective-transfer-hyperdimensional-boids.md) records the methods that may be applied at the milestone where they are directly useful. It does not change milestone order or authorise early implementation.

**Production toolchain:** [Toolchain Register](toolchain/README.md), [Toolchain Lock](toolchain/toolchain-lock.toml) and [Runbooks](runbooks/README.md) define complementary offline producers and processors: RootCause for natural-world assets; Sculta for hard-surface/parametric geometry; Hullyeah for conditional static-mesh conditioning; BoneDry for rigging/animation; and Jolteon for optional diagnostics, followed by Bevy validation. They standardise offline production only and do not authorise tool execution before its milestone.

## Toolchain documentation consistency review — 2026-12-26

- Re-audited the Sculta correction across the README, toolchain register and lock, ADR-0004, procedural asset pipeline, M3 roadmap gate, setup instructions, runbook catalogue and changelog.
- Found and corrected the remaining stale exclusion in the canonical [procedural asset pipeline](design/procedural-asset-pipeline.md). Sculta now has its own geometry-producer branch alongside RootCause; the document explicitly states that Sculta is optional per asset, not excluded or superseded, and remains an offline tool rather than a runtime dependency.
- Reviewed the pinned Sculta source at `6b63c235f32a2a57ebeb0b914f04cd6b4e669208`. Confirmed the `sculta-cli` package and native `sculta` binary, and verified the CLI's `--scene` semantics: multi-part exports otherwise contain only the last-modified part. RB-08 now uses `--strict --critique --scene` and explains the multi-part export rule.
- These are documentation and procedure corrections only. They do not represent a Sculta build, generated asset, Bevy import, or permission to begin M3 work early. M0 was already closed before this review; M1 is the active milestone. The later M1 progress and verification record below is authoritative.

## Rules of execution

1. Work on **only the first incomplete milestone** below. Do not start later milestones early.
2. Within that milestone, perform only its **next unchecked task**, in the listed order.
3. Complete the task end-to-end: implementation, tests or visual verification, documentation, and a coherent commit to `main`.
4. Update this roadmap immediately after each meaningful task. Record evidence, not optimism.
5. Do not create branches or pull requests. This is an absolute rule unless the maintainer explicitly authorises a specific branch for a specific task.
6. Do not add dependencies, crates, services, tools, abstractions or workflows unless the active task cannot reasonably be completed without them.
7. Do not perform speculative research. Research only the specific question blocking the active task; time-box it and record the decision.
8. Do not implement optional enhancements, adjacent ideas, future-proofing or "while we're here" changes. Put genuinely useful out-of-scope ideas in the deferred list and return to the active task.
9. A failed check is a task to resolve, not permission to change direction. Fix the cause with the smallest in-scope change.
10. If blocked by a missing maintainer decision, unavailable external permission, licensing uncertainty or an actual scope conflict, stop at that precise blocker. Do not invent a substitute project.
11. Never mark a milestone complete because its documentation exists. Completion requires the stated working deliverable and evidence.
12. Keep the application runnable throughout. Do not leave `main` with knowingly broken code or an unbuildable intermediate state.

## Milestone status

Only one milestone may be **ACTIVE** at a time. Statuses are `DONE`, `ACTIVE`, `PENDING`, or `BLOCKED`.

| ID | Milestone | Status | Completion evidence |
|---|---|---|---|
| M0 | Establish a verified, reproducible baseline | DONE | Lockfile and workspace checks are reproducible; current app launches; Linux and Windows CI, MSRV, dependency audit and CodeQL pass |
| M1 | First rendered tropical-island vertical slice | DONE | The first rendered island vertical slice, fixed observer presentation, embedded RootCause heightfield, automated frame continuity and exact-head CI/CodeQL are complete. Native-display F11 behaviour and target-hardware idle/performance measurements are carried into M7 product hardening; they no longer block environmental simulation |
| M2 | Dynamic weather and environmental systems | ACTIVE | Seeded, spatially varying weather evolves unattended across representative tropical conditions; wind, clouds, rain and ocean are coherent; rainfall has tested persistent hydrological consequences; transitions, causal tests and performance evidence are recorded. Vivarium/Bevy owns runtime weather; RootCause weather/sky outputs are offline references only |
| M3 | Reproducible asset production and first accepted asset family | PENDING | Pinned RootCause produces a deterministic shoreline geology/coastal family; Sculta remains available as the designated hard-surface/parametric geometry producer for designed assets when a milestone calls for them (not as a mandatory M3 step); Hullyeah is used only for demonstrated static-mesh issues; Jolteon is optional diagnostic evidence; provenance/rights validate; accepted GLB assets import and render in Bevy |
| M4 | Vegetation and environmental motion | PENDING | RootCause-derived vegetation family is habitat/composition reviewed; shader and bounded kinematic wind responses are profiled; BoneDry is used only if a specific articulated vegetation asset justifies it |
| M5 | First autonomous inhabitants | PENDING | First inhabitant has an accepted BoneDry-rigged/skinned and baked-animation asset that imports and plays in Bevy; Vivarium retains authority over behaviour and clip selection |
| M6 | Continuity and unattended operation | PENDING | World continuity survives restart; screensaver lifecycle, pause/resume and display handling work |
| M7 | Visual, audio and performance completion | PENDING | Coherent polished ambient experience; sustained/idle performance and power behaviour measured |

## M0 — Establish a verified, reproducible baseline

**Completion record — 2026-12-26:**

- CI [run 51988563480](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51988563480) completed successfully on `401ebc5`: Ubuntu 24.04 quality (including the Mesa llvmpipe/Vulkan startup smoke test), Windows 2025 quality, Rust 1.97.1 MSRV and dependency policy all passed.
- CodeQL [run 51988563531](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51988563531) completed successfully on the same commit for both Rust and GitHub Actions.
- Compared that fully verified commit with current `main` at `7ce52c4`. The eight intervening commits changed only `CHANGELOG.md` and three documentation files: no Rust source, Cargo manifests/lockfile, CI workflow, CodeQL workflow or build configuration changed. The verified application/build/security surface is therefore unchanged on current `main`.
- The subsequent CI run [51989377060](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51989377060) independently passed Ubuntu quality, Windows quality and dependency policy; its MSRV job was still running at the last poll. CodeQL [51989377019](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51989377019) had Actions analysis passed and Rust analysis still running. These are additional current-head confirmations, not substitutes for the completed full baseline above.
- The real application launch was observed in CI [run 51973397149](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51973397149): Bevy started under Xvfb/Mesa lavapipe Vulkan, emitted its startup marker and remained alive for the 20-second observation window. This is headless launch evidence; target-desktop visual inspection remains a separate quality review.
- The lockfile refresh workflow passed in [run 51977831374](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51977831374), including locked workspace checks, Clippy, tests and cargo-deny.

M0 is complete. The full supported CI and CodeQL gates passed on the verified application/workflow baseline; all subsequent commits through `7ce52c4` are documentation-only. macOS is explicitly out of scope. Target-desktop visual inspection remains a later visual-quality activity and is not misrepresented as complete.


**Objective:** Prove the existing workspace can be built, tested and launched before adding world features.


### M0 progress record — 2026-12-26

- Reviewed the current workspace, application entry point, lockfile refresh script and CI workflows. The workspace structure was retained unchanged.
- Corrected dependency policy in `deny.toml` to accept Bevy's MIT-0 licence and marked the desktop app package `publish = false`, avoiding a wildcard path-dependency publication-policy violation.
- Added a main-branch manifest-change trigger to the lockfile workflow. The workflow uses the repository's existing `scripts/refresh-lockfile.sh`, validates the generated lockfile, checks the workspace, runs Clippy and tests, runs cargo-deny, and commits only `Cargo.lock` directly to `main`.
- Lockfile workflow [run 51958865988](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51958865988) completed successfully. Its checks passed: `cargo metadata --locked` (inside the refresh script), `cargo check --locked --workspace --all-targets`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace --all-targets`, and `cargo deny check`. Cargo-deny reported advisories, bans, licences and sources all OK. It emitted duplicate Windows-target lock-entry warnings; these are not failures and arise from distinct dependency versions.
- The resulting lockfile is committed at [`2bbcc67`](https://github.com/zharia/uews_simulation_vivarium/commit/2bbcc67ed8db957019b639e61b28abea35eb5d7b).
- The earlier CI run [51958865997](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51958865997) ran against `ce91f83`, not the lockfile commit. Ubuntu quality, Windows quality, MSRV and dependency policy passed; macOS was cancelled. CodeQL [run 51958865954](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51958865954) passed. A fresh CI run against the lockfile head is still required; the bot-authored lockfile push did not trigger a second workflow run.
- Local execution remains unavailable in this environment (no installed Cargo/Rust toolchain and no network access). The app has not yet been launched or visually observed. Do not infer a successful launch from compilation or source inspection.
- Added `scripts/smoke-launch.sh`, which explicitly builds the app before starting its timed observation window, then runs the actual Bevy app under Xvfb with Mesa software rendering, requires the app's startup log marker, and verifies it remains alive for a 20-second observation window. Integrated this into the Linux CI quality job and added `xvfb` to its native dependencies. This is a headless startup smoke test, not a visual review or a test on the maintainer's physical GPU. Its first execution is pending in the fresh CI run.
- CI run [51972331157](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51972331157) exposed a missing `libxkbcommon-x11.so` runtime library: the app panicked before its startup marker. Added `libxkbcommon-x11-dev` to both Linux CI dependency lists (`a20f0c2`) and to the README's Linux setup command (`5000a1f`). The failure and corrective action are recorded here; successful startup remains unverified pending the current CI run.
- The smoke-test timing was tightened so compilation occurs before the 20-second observation window. The latest `main` head now includes that correction; assess CI on that exact head. Earlier in-progress run [51971989933](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51971989933) is superseded by subsequent commits and must not be used as final evidence.
- CI run [51973048099](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51973048099) confirmed that the X11 keyboard dependency correction worked: the app reached Bevy renderer initialisation, but the headless runner exposed no usable GPU and Bevy panicked with `Unable to find a GPU`. Formatting, compilation, Clippy, the two core tests and dependency policy passed; the Linux startup smoke test did not. This is an environment provisioning failure, not a successful launch.
- Corrected the smoke-test design to use Mesa's explicit Vulkan software device (lavapipe/llvmpipe), rather than relying on an OpenGL software context that did not provide a WGPU adapter in this runner. The script now discovers the lavapipe ICD, runs `vulkaninfo --summary`, requires an llvmpipe device to be present, then launches Bevy with `WGPU_BACKEND=vulkan` under Xvfb and observes it for 20 seconds. CI installs `libvulkan1`, `mesa-vulkan-drivers` and `vulkan-tools`; the README documents the Mesa Vulkan fallback. This correction is committed in `dd3a1f5`, `a18a4a0` and `ec353c8`. The corrected test has not yet passed; await a fresh run on the resulting documentation head.
- The corrected lavapipe test passed on CI head `5488cdf`: Ubuntu completed formatting, action-pin validation, compilation, Clippy, tests and the 20-second application-startup smoke test; Windows quality and dependency policy also passed. The MSRV job using Rust `1.97.1` completed successfully. CI [run 51973397149](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51973397149) records these results. At the time of this update, macOS quality remains queued, so the complete platform matrix is not yet green.
- MSRV compiler output exposed one actionable warning: the desktop application declared `vivarium-core` as a dependency without using it. Removed that unused declaration from `apps/vivarium/Cargo.toml` in commit [`ebfdd58`](https://github.com/zharia/uews_simulation_vivarium/commit/ebfdd58c6841dd3ae58fc2045706fee7b00ef728). This keeps the baseline free of misleading dependency edges; the core crate remains a workspace member and is still independently checked and tested. A fresh CI run on this new head is required before claiming the warning is resolved in verified output.
- The first CI attempt after removing the app dependency correctly rejected the stale lockfile: Ubuntu, Windows and Rust 1.97.1 all reported that `Cargo.lock` would need updating under `--locked`. This was not a source compilation defect. The run was superseded by the subsequent manifest cleanup; its logs are evidence for why the lockfile must be regenerated before the next valid locked build.
- Cargo also identified two workspace-level metadata warnings. Removed the unused `vivarium-core` workspace dependency alias (the crate remains a workspace member) and explicitly inherited the shared homepage metadata in both package manifests. These changes are committed on `main` as [`f4805ea`](https://github.com/zharia/uews_simulation_vivarium/commit/f4805ea031d238e97fde91ccef1bc6956be4652d), [`3ff4c11`](https://github.com/zharia/uews_simulation_vivarium/commit/3ff4c110e06d7f95c72519bf8f6dd59fc528052b) and [`6163fbb`](https://github.com/zharia/uews_simulation_vivarium/commit/6163fbb57e3691f8765e3687d12659296d9b5902).
- A lockfile refresh is pending for the current manifest head. The earlier refresh attempt [run 51974216976](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51974216976) was started on the preceding head and is still running; do not treat its eventual result as verification of the current head. The current-head refresh [run 51975032883](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51975032883) is queued behind it. CI [run 51975032884](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51975032884) is also running against `6163fbb`, but its locked checks cannot pass until the refreshed lockfile lands.
- CodeQL [run 51973397223](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51973397223) completed its Actions analysis successfully; Rust analysis was still running at last inspection.


- Removed the stale `vivarium-core` dependency from the `vivarium` application package and synchronised the corresponding application package entry in `Cargo.lock`. The lockfile change is committed as [`778c9ce`](https://github.com/zharia/uews_simulation_vivarium/commit/778c9cef33cabe0ff14f669bcd0b389144d7e2ee); the core crate remains a workspace member.
- A follow-up manifest validation caught that package-level `homepage.workspace = true` inheritance requires the root `workspace.package.homepage` field to remain present. Restored the root field in [`5b3c0e5`](https://github.com/zharia/uews_simulation_vivarium/commit/5b3c0e500041006841ceb419b3f3d97a70ebd6a3). The transient failure on head `778c9ce` is recorded in CI [run 51975118947](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51975118947); do not use that failed MSRV job as evidence against the corrected manifest.
- On corrected head `5b3c0e5`, CI [run 51975222046](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51975222046) completed Ubuntu quality, Windows quality, Rust 1.97.1 MSRV and dependency policy successfully. Ubuntu logs show no compiler warnings and explicitly report the llvmpipe Vulkan adapter, the application startup marker, and survival through the full 20-second smoke-test window. Windows quality also passed. macOS quality remained queued at the time of this record.
- CodeQL [run 51975221994](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51975221994) completed Actions analysis successfully; Rust analysis remained in progress at last inspection.
- The lockfile refresh workflow [run 51974216976](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51974216976) was started against the earlier `ebfdd58` head and remained in progress; it is not evidence for the current head. A refresh run for the newer lockfile head is queued as [run 51975222048](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51975222048). The locked build and dependency checks on `5b3c0e5` independently validate the committed lockfile contents.

- On `c11f834`, the CI matrix completed Ubuntu quality (including the llvmpipe Vulkan startup smoke test), Windows quality, Rust 1.97.1 MSRV and dependency policy successfully. The macOS job reached its test stage after successful compilation and Clippy, but remained in progress for an unusually long interval; no macOS pass is claimed. CodeQL [run 51976643459](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51976643459) subsequently completed both Rust and Actions analyses successfully.
- Review of the lockfile workflow identified two avoidable sources of delay: it compiled `cargo-deny` from source on every run, and its non-cancelling concurrency group could leave a newer lockfile refresh waiting behind an obsolete run. Updated `.github/workflows/lockfile.yml` in [`13b5328`](https://github.com/zharia/uews_simulation_vivarium/commit/13b53283e7130196687cf203d8faf73c4b40fdb9) to use the same pinned `EmbarkStudios/cargo-deny-action` already used by CI, removing the source installation, and to let a newer main-branch refresh supersede an older run. The refresh still fetches the latest `origin/main`, regenerates and verifies the lockfile, and retries a rejected push without force-pushing.
- The change above cancelled the queued intermediate lockfile run [51976607413](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51976607413). The much older [run 51975222048](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51975222048) was still reported in progress despite its logs showing the non-fast-forward publication failure; it is stale and must not be treated as a successful current-head refresh. New CI, CodeQL and lockfile runs were created for `13b5328`: CI [51977767712](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51977767712), CodeQL [51977767648](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51977767648), and lockfile refresh [51977767711](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51977767711). They were pending/queued at the time of this record; their results are not yet known.
- A final workflow-order review found that the pinned cargo-deny action should audit the newly regenerated lockfile, not the pre-refresh lockfile. Moved that action to run after the refresh/locked-build/Clippy/test script in [`83bc71e`](https://github.com/zharia/uews_simulation_vivarium/commit/83bc71eb27bbf3d2a5bc4ef9a9bf20cf3b81f38b). This is a correctness refinement to the workflow, not a code or dependency change; the new workflow run must verify it.
- No application feature work has begun. M0 remains the active milestone until the current-head cross-platform matrix and reproducible lockfile workflow are verified. The existing Linux smoke test is evidence of headless renderer startup only; physical-GPU and maintainer-desktop visual inspection remain distinct checks.



- Further inspection of the stale-head lockfile workflow [run 51975222048](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51975222048) found that generation, locked workspace check, Clippy, tests and cargo-deny all passed, but publication failed because `main` advanced while the job was running. GitHub rejected the bot's non-fast-forward push; the job did not overwrite or discard the intervening documentation commit. This was a workflow race, not a dependency or compilation failure.
- Reworked `.github/workflows/lockfile.yml` in [`5282bbd`](https://github.com/zharia/uews_simulation_vivarium/commit/5282bbd7aaee22b2e73a79f1fb2f085fa07a779c): each publication attempt now fetches and hard-resets to the latest `origin/main`, regenerates the lockfile from that exact head, reruns locked workspace checks, Clippy, tests and cargo-deny, and only then commits/pushes. A rejected push triggers a fresh-head retry (maximum three attempts); it never force-pushes or publishes a lockfile generated from an obsolete checkout. The new workflow has not yet completed a run, so its race handling remains pending verification.
- CI [run 51975881073](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51975881073), against `4d3ca90`, recorded successful Ubuntu quality, Windows quality, Rust 1.97.1 MSRV and dependency policy. Ubuntu logs explicitly identify the llvmpipe Vulkan adapter, contain the application startup marker, and confirm the process remained alive for the full 20-second smoke-test window. The macOS quality job remained queued. This run is superseded by the lockfile-workflow correction commit and must not be represented as full-matrix verification of the new head.
- CodeQL [run 51975880974](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51975880974) completed Actions analysis successfully; Rust analysis was still in progress at last inspection. Its result must be checked against the final current head.
- The smoke-test logs include expected ALSA diagnostics because the Xvfb runner has no physical audio device. They did not prevent Bevy initialisation or the 20-second runtime observation. The test proves headless renderer/application startup on Mesa llvmpipe; it is not a maintainer-machine visual review or physical-GPU validation.

- Review of the latest baseline commit `791d6b9` found that the README's Linux dependency paragraph contained literal backslash-n sequences instead of Markdown paragraph breaks; corrected the rendered text. The same review confirmed the minimal Bevy startup scaffold and engine-independent tick primitive remain intentionally unchanged, the asset provenance validator and schema are wired into CI, and no runtime asset is registered yet. No feature work was started.
- CI scheduling review found that `.github/workflows/ci.yml` used `cancel-in-progress: true`, allowing a newer main push to cancel an active CI matrix. Changed it to `false` so a newer push does not cancel an already-running matrix. GitHub concurrency still permits only one pending run per group, so a newer pending run can supersede an older pending run; do not mistake a pending run for an active matrix. The current-head workflow must verify this scheduling correction.

- Re-audit on 2026-12-26 against exact current `main` head `c643f317006c2e438a8c849f7bdb84a98ef58d4e`. CI [run 51980681784](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51980681784): Ubuntu quality (including the Mesa llvmpipe Vulkan startup smoke test), Windows quality, Rust 1.97.1 MSRV and dependency policy all passed. The macOS-15 job is still queued and has not started; therefore the cross-platform matrix is not complete and no macOS result is claimed.
- CodeQL [run 51980681844](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51980681844): Actions analysis passed; Rust analysis remains in progress at the Perform CodeQL analysis step. No complete CodeQL result is claimed.
- The corrected lockfile workflow [run 51977831374](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51977831374) has now completed successfully. Its refresh/verification job passed, including regeneration/current-head validation, locked workspace check, Clippy, tests and the pinned cargo-deny audit. Advisories, bans, licences and sources passed. No lockfile update was needed.
- Reviewed the current application and scope again: the app remains the minimal Bevy startup scaffold; the headless renderer smoke test proves startup and a 20-second live observation on Mesa llvmpipe, not visual quality on the maintainer's physical desktop/GPU. No island scene, ecosystem behaviour or M1 implementation has been introduced. M0 remains active pending macOS and CodeQL Rust completion.

- Latest-head verification on `0b54220`: CI [run 51977846481](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51977846481) has passed Ubuntu quality (including the llvmpipe Vulkan startup smoke test), Windows quality, Rust 1.97.1 MSRV and dependency policy. The macOS job has passed compilation and Clippy; its test step remains in progress, so the complete cross-platform matrix is not yet green. No macOS pass is claimed.
- CodeQL [run 51977846437](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51977846437) completed both Rust and Actions analyses successfully on `0b54220`.
- The corrected lockfile workflow [run 51977831374](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51977831374) is still running. Its trigger event references `83bc71e`, but the workflow explicitly fetches and hard-resets to the latest `origin/main` before regenerating and verifying `Cargo.lock`; the refresh step has not yet completed, and neither publication nor cargo-deny success is claimed.
- Reviewed the application and test surface again: the app remains a deliberately minimal Bevy startup scaffold, while the only current domain tests exercise `SimulationTick`. No island scene, ecosystem feature or M1 implementation has been introduced. M0 remains the only active milestone.


- Follow-up verification review on 2026-12-26 against current `main` head `22bc8181ac58664fc8a03a7e871b8b4ba3295dac`. The prior `0f9e5e5` CI run was superseded by the documentation reconciliation commit; it is not current-head evidence.
- CI [run 51982786274](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51982786274), triggered on `22bc818`, remains in GitHub's `pending` state. Its jobs endpoint returns an empty job list, so no matrix job has been allocated and no current-head build, test, platform or smoke-test result can be claimed.
- CodeQL [run 51982786252](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51982786252), also on `22bc818`: Actions analysis completed successfully; Rust analysis has completed checkout and initialisation and remains in progress at `Perform CodeQL analysis`. Full CodeQL completion is not yet established.
- Re-reviewed the workflow definitions directly. CI still defines Ubuntu 24.04, Windows 2025 and macOS 15 quality jobs, a separate Rust 1.97.1 MSRV job and dependency-policy audit; its concurrency setting is `cancel-in-progress: false`. CodeQL still covers Rust and Actions. The pending CI state has no allocated jobs and does not establish a workflow configuration defect; do not make speculative workflow edits or create commits merely to provoke another queue attempt.
- Rechecked the README after the prior correction: Linux dependency instructions render as ordinary Markdown paragraphs, without literal escaped newline sequences. The app remains the minimal Bevy startup scaffold and the core crate remains minimal. No island, ecosystem or M1 implementation has been started.
- Maintainer scope decision: macOS support is not required for this project. Removed `macos-15` from the CI quality matrix; the supported verification matrix is Ubuntu 24.04 and Windows 2025, alongside the independent Rust 1.97.1 MSRV and dependency-policy jobs. This is an intentional reduction of the acceptance gate, not a claim that macOS was tested or passed.
- Changed the CI concurrency group suffix to `-linux-windows`. This separates the new, deliberately narrower workflow from the obsolete queued macOS matrix, so a stale workflow holding the former concurrency group cannot indefinitely block the replacement run. No runtime or application code was changed.



- Latest narrowed CI evidence, workflow commit [17cc95d9](https://github.com/zharia/uews_simulation_vivarium/commit/17cc95d9e83c1f6621c4f09552df9b1b3c756f83): run [51983468777](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51983468777) has completed Ubuntu 24.04 quality successfully, including formatting, action-pin validation, compilation, Clippy, tests and the 20-second llvmpipe/Vulkan application-startup smoke test. Windows 2025 quality has also completed successfully: compilation, Clippy and tests passed. Its formatting/action-pin checks and startup smoke test are intentionally skipped on Windows; the Linux job owns those checks. Dependency policy passed in the same run.
- In run [51983468777](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51983468777), the independent Rust 1.97.1 MSRV job has installed the pinned toolchain and is still executing its compatibility check. Do not mark MSRV passed until the job concludes successfully.
- CodeQL run [51983493004](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51983493004) is against documentation head [a9c29c55](https://github.com/zharia/uews_simulation_vivarium/commit/a9c29c55e82072c16ef7766a0128cc8b73285e8b): Actions analysis passed; Rust analysis remains in progress. The earlier CodeQL run [51983468738](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51983468738) on workflow head `17cc95d` shows the same state, with Actions passed and Rust analysis running.
- Documentation-head CI [run 51983492941](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51983492941) was cancelled after a subsequent roadmap update superseded that head. The latest documentation commit is [ab9759cb](https://github.com/zharia/uews_simulation_vivarium/commit/ab9759cb7025fc1aaeaa7092f843d162689b96e3); its CI [run 51983708872](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51983708872) is pending with no jobs allocated at last inspection. Its CodeQL run [51983708893](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51983708893) has started, with both language analyses at initialisation. The workflow-head results above remain valid for application/workflow changes; the latest-head confirmation is still outstanding.
- M0 remains ACTIVE. CI [run 51989038960](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51989038960) has now completed successfully on `7238a2b`: Ubuntu 24.04 quality, Windows 2025 quality, Rust 1.97.1 MSRV and dependency policy all passed. This verifies the full supported CI matrix on that commit. CodeQL [run 51989039003](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51989039003) on the same commit has Actions analysis passed; Rust analysis remains in progress. The roadmap update itself produced current `main` head [ea0198f](https://github.com/zharia/uews_simulation_vivarium/commit/ea0198fd06ad1f49feb4e145906e46895b4c49cb). Its CI [run 51989377060](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51989377060) has Ubuntu quality, dependency policy and MSRV jobs in progress, with Windows quality queued. CodeQL [run 51989377019](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51989377019) has both Actions and Rust analyses in progress. The latest commit is therefore not yet fully verified. No M1 implementation has started.

Tasks, in order:

- [x] Add a world clock with logical time separated from render frame time, plus explicit seeded deterministic progression.
- [x] Complete spatial wind consumers and verification. The deterministic `wind_at(x,z)` sampler drives per-particle rain streak trajectories and spatial cloud advection; the shallow-water shader applies matching local shelter/exposure, upwind/lee response and bounded local gust variation. Core wind, rain exposure, ocean uniform/phase and exact-head regression tests pass.
- [x] Implement compact atmospheric state and continuous weather-regime transitions; avoid a finite sequence of cosmetic presets. Fair, unsettled and wet regimes evolve from seeded temperature, humidity, cloud and wind state.
- [ ] Develop cloud cover and formations with spatial variation, cloud shadows and coherent illumination changes. The former hand-authored three-column plume seed has been removed in favour of a perturbed moist boundary layer; solver-driven evolution, animated billow detail, cloud-attached rainfall and fresh four-state visual acceptance remain to be verified.
- [x] Implement localised showers and heavy tropical rain with coherent presentation and precipitation accumulation. Local rainfall, wind-sheared rain streaks, wet-ground response and surface fallout are connected.
- [x] Drive ocean surface response, squalls and storm conditions from shared wind/weather inputs. The water material consumes shared wind, cloud and rain state with local spatial exposure; event-driven squall gust fronts remain a reduced-model limitation.
- [x] Implement simplified hydrological consequences: rainfall accumulation, infiltration, soil moisture, bounded runoff/storage and gradual drying, with deterministic causal tests. The current 4×4 model has storage, infiltration, evaporation, drainage, runoff and per-cell budget tests; interception and freshwater pools are not modelled.
- [x] Implement seeded lightning/thunder lifecycle, distance-delayed thunder state, humidity-driven mist and conditional rainbows, with deterministic lifecycle tests and rendered effects. Physical thunder audibility remains a separate open gate.
- [x] Verify representative fair, overcast, rain and storm presentation. Exact-head four-state captures are non-blank, visually distinct and manually reviewed; the production-seed 24-hour core regression verifies deterministic natural weather progression.
- [x] Run a normal-speed unattended observation. The exact-head ordinary-launch trace ran for 165 seconds and recorded nine ordered 10-minute samples through world minute 80, with Fair → Unsettled → Wet progression and rising cloud/rain values.
- [ ] Complete an integrated application-level normal-speed and accelerated deterministic sequence covering calm, trade-wind, overcast, shower, heavy rain, thunderstorm and clearing, with recorded state traces and visual evidence. The separate core 24-hour replay regression is not a substitute.
- [ ] Verify audible distance-delayed one-shot thunder on a real audio-capable device; confirm the delay, audibility and no retrigger during one audible interval.
- [x] Record release-mode CPU benchmarks for the cloud solver and surface hydrology. Current exact-head evidence is 2,041.208 solver steps/s on the 24×12×24 grid and 4.509 million 16-cell hydrology minutes/s.
- [ ] Record target-hardware GPU frame pacing, GPU cost, memory and idle/active power. Mesa llvmpipe and hosted CPU benchmarks are not substitutes.

**M2 exit gate:** Weather evolves without observer input; representative phenomena and local spatial variation are demonstrated; wind, cloud, lighting, precipitation and ocean response are causally coherent; rainfall produces tested persistent soil-moisture and bounded runoff/storage consequences; seeded tests cover transitions and event lifecycles; normal-speed observation demonstrates calm and unsettled periods; application-level sequence, real-device audio and target-hardware performance evidence are recorded.

**External-tool boundary:** RootCause weather, sky and cloud outputs may be generated offline as visual/reference material, but they do not become runtime weather, replace the M2 causal model, or introduce RootCause into the Bevy application. Vivarium's own seeded environmental state remains authoritative.

**Do not add:** full CFD or numerical weather prediction, detailed cloud microphysics, a general climate engine, operational cyclone forecasting, external weather services, a high-resolution global volumetric grid or arbitrary weather editors. M2 does not implement vegetation damage/recovery or inhabitant-specific weather behaviour ahead of M4/M5; it exposes the environmental conditions those milestones may consume.


### M2 progress — volumetric clouds, fallout and hydrology (28 December 2026)

- Added `CloudDomain` in `vivarium-core`: a 24 × 12 × 24 warm-cloud grid with temperature, vapour, liquid condensate, velocity, layer-generated precipitation and downward-falling precipitation.
- Implemented semi-Lagrangian advection, saturation adjustment, latent heating, bulk warm-rain autoconversion, buoyancy response and bounded terminal-velocity fallout. Surface-column rainfall is accumulated and mass-accounted against airborne and generated precipitation.
- Connected the cloud domain to Bevy's fixed schedule. Six ten-second solver steps run for each completed logical environment minute and receive the shared horizontal wind. Surface-column fallout is area-averaged into the 4×4 hydrology grid.
- Corrected hydrology units: soil moisture is a fraction of a 150 mm reference storage depth; rainfall, infiltration, surface storage, runoff, evaporation and deep drainage are in millimetres. Each cell records cumulative water fluxes, and regression tests check water-budget closure and saturation-dependent drainage.
- Added a spatial soil-wetting regression and a reproducible release-mode cloud-solver/hydrology benchmark, wired into CI as a retained performance artifact.
- Coupled cloud fallout into surface rainfall sampling, soil storage, surface water and runoff. The same local fallout rate drives rain-particle visibility and rain shading.
- Replaced the illustrative cloud-puff bank with a raymarched 3-D volume. Its R8 density texture is sourced from solver liquid condensate; cloud cover modulates optical density and wind/rain affect volume shading. The former ellipsoid cloud geometry has been removed.
- Deterministic fair, overcast, rain and storm capture presets are held stable throughout the evidence window, so screenshots do not drift away from the selected state.
- Added regression coverage for initial saturation adjustment, condensation, evaporation, precipitation conversion and fallout, cloud-column mass balance, surface hydrology water balance, texture population and cloud-cover response.
- Implementation commits include the warm-cloud solver and integration (`89fb347`, `3574b3d`, `3807753`), solver corrections (`5943c8e`, `6b53645`, `310f451`), the raymarched renderer and texture path (`3cfa81a`, `06b90d7`, `42f22dc`), and precipitation fallout/hydrology coupling (`1dbed86`, `4cb7de4`, `17137a3`, `1dceda7`, `6c12aca`).
- Latest exact-source CI is [run 52327295306](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52327295306), with CodeQL [run 52327295161](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52327295161). These runs are pending/in progress; no pass is claimed.

**Outstanding M2 work remains:** exact-head shader/runtime validation and visual inspection; four-weather-state screenshots and unattended acceptance; remaining day/night, wind, ocean and weather-transition causal tests; drainage-coefficient calibration against target soil classes; end-to-end cloud-to-surface water-budget verification on the exact Linux head; and inspection of independent solver/hydrology benchmark results plus renderer frame-cost measurements. M2 remains ACTIVE.


### M2 progress — spatially sampled wind exposure (28 December 2026)

- Added `TropicalEnvironment::wind_at(x, z)` in `crates/vivarium-core/src/lib.rs`. It exposes the shared prevailing wind as a deterministic, spatially sampled vector over normalised island coordinates.
- The field models sheltered interior flow and stronger coastal exposure, with a small upwind/lee bias. Existing seeded minute-level gust progression remains authoritative; a smooth local modulation is bounded to ±4%.
- Added regression tests for interior shelter versus coastal exposure, coordinate clamping, repeatable sampling, finite values and the local gust bound.
- Source commit: [`3eef0c4`](https://github.com/zharia/uews_simulation_vivarium/commit/3eef0c4e851aa7814b3c791d62605d00e19f57c7).
- Exact-head CI [52338486659](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52338486659) targets the formatted source head `e9decff`; formatting, Linux compilation/Clippy, Windows quality/tests, MSRV and dependency policy have passed. The Linux runtime capture and remaining test/benchmark stages are still running. CodeQL [52338486705](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52338486705) has passed. The task remains unchecked until formatting, Linux/Windows compilation, Clippy and tests pass.



### M2 cloud-rendering overhaul — 29 December 2026

The first captured fair/overcast/rain/storm images were rejected in visual review: the clouds read as soft cylindrical blobs, and storm presentation was merely dark rain. They are not acceptable art-direction evidence.

- Replaced the renderer's discontinuous per-cell hash erosion with continuous, interpolated 3-D value noise, domain warping and multi-scale billow detail in `assets/shaders/cloud_volume.wesl`. The new density treatment is intended to break the solver silhouette into rounded, evolving cloud lobes rather than stacked discs.
- Increased raymarch sampling from 48 to 64 steps; added a fast arithmetic 3-D hash, cool/warm shadow colour, silver-lining response, forward-scattering approximation and stronger storm optical depth/tint.
- Shader changes are committed directly to `main`: [`febcdc6`](https://github.com/zharia/uews_simulation_vivarium/commit/febcdc62848def9859175caf87ce6bd5dd2c6fc5) and [`53333b3`](https://github.com/zharia/uews_simulation_vivarium/commit/53333b372ffa613df0dc186033745b13240e6cc0).
- The first CI run [52413132385](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52413132385) was cancelled by the subsequent direct-to-main push before its jobs reached checkout. It is not verification. The exact current source head is `53333b372ffa613df0dc186033745b13240e6cc0`; fresh compile/runtime capture and human inspection are still required.
- **No visual acceptance is claimed.** The next evidence must be new fair, overcast, rain and storm captures from the exact current head. Reject the candidate if the clouds remain blob-like, if the density detail shimmers, or if performance regresses materially.
- M2 remains ACTIVE. Lightning/thunder, mist/rainbows, full weather-sequence observation and physical target-hardware profiling remain outstanding. M3 remains PENDING.

## M3 — Reproducible asset production and first accepted asset family

**Objective:** Prove one complete offline asset pipeline and integrate a small coherent asset family.

Tasks, in order:

- [ ] Extend the already-pinned and CI-built RootCause CLI workflow to the broader M3 asset families; M1 already establishes the CLI revision, deterministic R16 export, provenance and Bevy-side heightfield adapter.
- [ ] Read the RootCause spec and inspect tropical-moist, tropical-dry, mangrove and coastal-headland support plus available tropical flora. Record species or landform gaps; do not infer coverage from biome names.
- [ ] Create one small, reviewable `.rcp` recipe for the first shoreline geology/coastal-landform family, with fixed seed, units and explicit parameters.
- [ ] Generate candidate GLB/world outputs and a manifest/look-development preview from the same recipe.
- [ ] Inspect outputs for coherent island context, scale, axis/origin, normals, topology, materials, hierarchy and Bevy interchange. Confirm deterministic reproduction.
- [ ] Use Sculta for a designed/hard-surface asset only if the active asset task actually requires parametric, CSG or engineered geometry; follow Runbook 08 and record its GPL-3.0-or-later rights review. It is not needed for the natural shoreline family merely because it is in the toolchain.
- [ ] Use Hullyeah only if inspection identifies a concrete static-mesh defect or optimisation need; record exact operations and before/after evidence.
- [ ] Use Jolteon only as an optional offline diagnostic: produce reproducible stills/contact sheets or material/geometry inspection where they answer a concrete review question. Its renderer is not a Bevy compatibility test, a substitute for Vivarium's cel-shading, or final visual approval.
- [ ] Validate the candidate in the actual Bevy application. RootCause's non-Bevy engine kits and shaders do not count as compatibility evidence.
- [ ] Add per-asset provenance sidecars; validate hashes, licences, inputs and redistribution paths.
- [ ] Record exact tool revisions, recipe, seed, parameters, output hashes, licence review, diagnostics and Bevy screenshots.
- [ ] Only after the first family passes, decide whether a second family is necessary for the current scene.

Follow [Runbook 02](runbooks/02-generate-natural-world-assets.md), [Runbook 08](runbooks/08-produce-hard-surface-geometry.md) when a designed-geometry task is authorised, [Runbook 03](runbooks/03-condition-static-meshes.md), [Runbook 05](runbooks/05-review-assets.md) and [Runbook 06](runbooks/06-accept-and-integrate-assets.md).

**Do not add:** a generic asset manager, asset editor, large catalogue, online asset service or an automated agent asset marketplace. Specialist tools are offline production utilities only.

## M4 — Vegetation and environmental motion

**Objective:** Make the island feel alive through coherent vegetation and wind response.

Tasks, in order:

- [ ] Produce and accept a small vegetation family using the M3 RootCause pipeline: one recognisable tropical palm form and a restrained set of suitable ground/coastal plants; record botanical/catalogue gaps rather than filling them with unrelated species.
- [ ] Place assets coherently in the island scene; avoid random scatter that ignores habitat and composition.
- [ ] Implement shader-only wind response for representative fronds/leaves, driven by the shared M2 wind signal.
- [ ] Profile and visually inspect close, medium and distant views.
- [ ] Add a bounded kinematic alternative only if a named visual deficiency remains.
- [ ] Compare shader and kinematic approaches under the same scene and wind input.
- [ ] Evaluate BoneDry for one articulated vegetation asset only if shader/kinematic motion is insufficient; follow Runbook 04 and verify its exported GLB in Bevy before accepting it. Do not add per-plant runtime solver work by default.
- [ ] Record CPU/GPU/frame-time and idle-cost measurements.

**NeDO gate:** NeDO-Web-Sim remains research-only. A narrowly scoped WGSL compute experiment may be opened only if both shader and kinematic approaches fail a documented visual requirement. If either is convincing, stop and do not implement NeDO-derived compute. Any port requires exact source revision, file-level licence review, provenance, a fallback and measured benefit. No browser runtime, Three.js, general deformable-body engine or physics framework.

## M5 — First autonomous inhabitants

**Objective:** Introduce a small number of creatures whose activity arises from their environment rather than scripted player-facing events.

Tasks, in order:

- [ ] Select one visually legible, ecologically appropriate inhabitant for the island.
- [ ] Define its minimal state, needs/constraints and habitat relation in engine-independent domain code.
- [ ] Implement a small set of bounded behaviours (e.g. move, forage, rest, avoid disturbance) with deterministic test inputs. Keep physical state, perception, drives/constraints, behaviour selection and locomotion distinct where this clarifies the executable behaviour; do not create a generic agent framework.
- [ ] Connect behaviour to habitat and environmental conditions already present. Use shared environmental signals and localised ecological events only where a real producer and consumer exist.
- [ ] Use the pinned BoneDry offline rigging/skin-binding/animation workflow for the first inhabitant; author/bake the required clips offline, follow Runbook 04 and prove a strict-linted, independently validated GLB imports and plays correctly in the current Bevy application. BoneDry supplies the articulated asset and clips; Vivarium's simulation chooses behaviour and animation state at runtime.
- [ ] Present motion and animation in Bevy without exposing debug state in the ordinary experience; Vivarium behaviour selects clips and remains authoritative.
- [ ] Account for only the resource/energy costs needed to make the selected behaviours causally credible; observe a long unattended run and remove obvious repetitive or implausible behaviour.
- [ ] Add a second inhabitant only when the first is stable and the interaction materially improves the scene.

**Do not add:** general-purpose agent frameworks, complex AI middleware, game-like needs meters, player commands, combat, population-management UI or arbitrary species authoring. Start with direct neighbour iteration; add a spatial grid/hash only if measured population/query cost justifies it. For each declared ecological interaction, identify its executable producer-to-consumer path and a test of its observable effect.

## M6 — Continuity and unattended operation

**Objective:** Make the world reliable as a desktop ambient application.

Tasks, in order:

- [ ] Persist only the world state needed to preserve temporal/ecological continuity.
- [ ] Version the persisted schema and test recovery from missing, old or corrupt state.
- [ ] Resume logical time safely after restart; bound catch-up work.
- [ ] Implement pause/resume and essential screensaver/display lifecycle behaviour.
- [ ] Test prolonged unattended operation, shutdown and restart.
- [ ] Verify no network dependency, modal prompt or continuous input is required.

**Do not add:** cloud accounts, multiplayer, online synchronisation, telemetry or player progression.

## M7 — Visual, audio and performance completion

**Objective:** Polish the one environment into a convincing, quiet, low-overhead ambient experience.

Tasks, in order:

- [ ] Review composition, lighting, materials, atmosphere, motion and visual coherence as a whole.
- [ ] Add only environmental audio that materially improves the sense of place; provide mute/volume.
- [ ] Profile startup, sustained frame pacing, idle/active CPU/GPU, memory and power on representative hardware.
- [ ] Fix visible defects and disproportionate costs before adding content.
- [ ] Verify long unattended operation and return-after-absence continuity.
- [ ] Document supported hardware, quality fallbacks and known limitations.
- [ ] Declare the first environment complete only after a maintainer visual review.

## Definition of done for every task

A task is complete only when all applicable conditions hold:

- The requested behaviour exists in the running application or working pipeline.
- The change is limited to the active milestone and its stated acceptance criteria.
- Relevant automated tests/checks pass, or a precise external blocker is recorded.
- Visual work has an observed screenshot/video or a clear manual verification record.
- Documentation and this roadmap reflect the actual implementation.
- The change is committed directly to `main`.
- No speculative dependency, unrelated refactor or deferred feature has slipped in.

## Current task pointer

**Active milestone:** M2 — Dynamic weather and environmental systems.  
**Current source head:** [d96e69f](https://github.com/zharia/uews_simulation_vivarium/commit/d96e69faa8c643098c61822bb29b6ed105179814).  
**Exact-head CI:** [52581228483](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52581228483) — all jobs passed.  
**Exact-head CodeQL:** [52581228636](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52581228636) — Rust and Actions analyses passed.

**Current task:** complete real-device verification of audible distance-delayed one-shot thunder. The opt-in diagnostic mode, 2.5 km seeded strike, 1× diagnostic world clock, one-shot state tests and [RB-09 runbook](runbooks/09-verify-thunder-audio.md) are implemented. Run `bash scripts/test-thunder-audio.sh` on a real audio-capable desktop, confirm the lightning flash, one thunder roll after approximately 7.29 seconds, and no retrigger during a 30-second observation. Hosted CI has no physical audio output and cannot complete this gate.

**Remaining M2 work, in order:**
1. Verify thunder audibility, distance delay and one-shot behaviour on a real audio output device.
2. Complete an integrated application-level normal-speed and accelerated deterministic sequence covering calm, trade-wind, overcast, shower, heavy rain, thunderstorm and clearing, with recorded state traces and visual evidence. The 165-second normal-speed observation and the production-seed 24-hour core replay test are supporting evidence, not a substitute for this integrated application run.
3. Record target-hardware GPU frame pacing, GPU cost, memory and idle/active power. Hosted llvmpipe and CPU benchmarks are not substitutes.

Cloud morphology is accepted from the exact-head four-state captures. Spatial wind consumers, local ocean response and projected cloud shadows are implemented and exact-head tested. Keep the reduced warm-cloud model limitations explicit. M3 remains PENDING.

Update this pointer whenever a task completes. Never leave agents to infer what "continue" means.

## Deferred — not current work

These ideas are explicitly not implementation targets until a milestone requires them:

- NeDO-derived GPU deformation beyond the conditional M4 gate.
- Additional asset families beyond the first proven family.
- Additional islands, biomes or environments.
- General terrain, vegetation, weather, physics, animation or agent frameworks.
- User-facing editors, diagnostics dashboards or authoring tools.
- Cloud, network, multiplayer, telemetry or account systems.
- Any feature whose value is primarily technical novelty rather than the ambient experience.

A deferred item is not a task. Do not start it without an explicit roadmap revision authorised by the maintainer.


## CI runner image migration — 2026-12-26 (reviewed)

- Added complete Ubuntu 24.04 stable and Rust 1.97.1 MSRV job-container images, including Bevy native libraries, Vulkan/lavapipe and the Linux render-capture stack.
- Published both images successfully from GitHub-hosted Ubuntu in [image build run 51992596796](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51992596796). Verified published immutable digests from the build logs:
  - Stable: `sha256:bff161545856e4f424c6411441a47951957387623b3960e14885d161c4a122d6`
  - MSRV 1.97.1: `sha256:577e05f05ec3bccfdb5936f94cc98c317f625675e0b69a5099d50eafe5d634ad`
- Linux quality, MSRV and dependency-policy jobs use GitHub-hosted `ubuntu-24.04` with those immutable GHCR image digests. Windows quality uses GitHub-hosted `windows-2025`. No self-hosted runner or Kobus dependency remains.
- Lockfile maintenance now also uses the stable prebuilt image and the stable Cargo cache, eliminating repeated apt package and Rust toolchain installation in that workflow.
- Release packaging remains on GitHub-hosted native Ubuntu, Windows and macOS runners; Rust dependency/build caching is enabled without substituting a Linux container for native platform builds.
- Added `Swatinem/rust-cache` to Linux stable, Linux MSRV, Windows, lockfile maintenance and release builds. Stable and MSRV Linux cache scopes are isolated; correctness does not depend on cache retention.
- Added pinned cargo-deny 0.22.2 to the stable image and replaced the per-job Docker action with the preinstalled binary. The image build completed successfully in [run 51994257950](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51994257950). Updated the Docker image publication actions to Node 24-compatible releases and rebuilt/published both images successfully in [run 51994828814](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51994828814).
- Corrected the lockfile job's Git safe-directory handling after its first container execution exposed ownership protection on the mounted workspace. The job now explicitly trusts `$GITHUB_WORKSPACE` before invoking Git and pins the stable image digest. Corrected the cargo-deny global option order after the first direct invocation showed `--all-features` must precede the `check` subcommand.
- Added documentation-only path filters to CI and CodeQL, and supersession concurrency to avoid spending runner slots on obsolete commits. Removed the stale Kobus reference from the README.
- CI image publication uses BuildKit's GitHub Actions layer cache and emits exact immutable image references in the run summary. Standard GitHub-hosted VMs are fresh per job, so GHCR job images are pulled per job; persistent prewarmed custom VM images are restricted to GitHub larger runners for Team/Enterprise Cloud organisations. This personal-account repository remains on standard GitHub-hosted runners, with remote Cargo caching.
- Updated [GitHub-hosted CI image and cache documentation](ci-runner-images.md).
- The image publication succeeded. The latest quality run [51995020387](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51995020387) is executing on GitHub-hosted runners; the lockfile maintenance run [51995020299](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51995020299) is also executing. M1 verification and visual acceptance remain open until the current-head hosted CI run passes and its render artifact is inspected.


## M1 verification follow-up — 2026-12-26 (current-head review)

- Re-read the current Linux smoke harness and CI workflow on `main`. The harness compiles the application, explicitly selects Mesa's lavapipe Vulkan ICD, verifies that Vulkan reports llvmpipe, launches the real Bevy application under Xvfb, waits for the startup marker, captures the 1280×720 X root window as `vivarium-m1.png`, and requires the application to survive its 22-second observation window. The workflow uploads that capture as the seven-day `vivarium-m1-render` artifact even when a later step fails.
- Current-head CI [run 51995020387](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51995020387), commit `5b469051be2696f98248d6cdd473de8f48321629`: asset provenance, formatting, action pins, Linux compilation, Linux Clippy, dependency policy and Rust 1.97.1 MSRV have completed successfully. At the latest review, Linux and Windows test suites were still running; Linux smoke launch and render upload had not yet started. Do not treat the run as passed until those stages and both platform test suites finish.
- Current-head CodeQL [run 51995020305](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51995020305) completed successfully for both GitHub Actions and Rust.
- Current-head lockfile refresh [run 51995020299](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51995020299) remained in progress at the latest review; its locked refresh and cargo-deny stages are not yet verified.
- No source or workflow defect was established by this review, so no speculative code change was made. The remaining M1 task is evidence-driven: finish the hosted test/smoke run, retrieve the render artifact, inspect the actual image, and correct any defect that the evidence reveals. M1 remains ACTIVE; M2 remains untouched.


## README and M1 implementation consistency review — 2026-12-26

- Re-read the actual application entry point and core crate. The implemented M1 scene consists of a fixed elevated observer camera, nested low-poly sandy shoreline/green interior landforms, a still ocean plane, Bevy Earth-like atmospheric scattering and one directional daylight source. Six unit tests cover camera orientation/placement, landform layering and ocean placement, and monotonic simulation ticks. This is the implemented baseline, not a claim that the island is visually accepted.
- Corrected the README's stale statement that M0 remained active. It now identifies M1 as active and describes the implemented scene accurately, while explicitly distinguishing absent vegetation, inhabitants, dynamic weather, persistent ecology and finished visual treatment.
- Corrected the CI summary in the README: quality checks are Linux and Windows; macOS remains a separate native release-packaging target, not a required quality-matrix job.
- These changes are documentation-only and do not alter the running CI head. M1 remains ACTIVE pending current-head test completion, the Linux lavapipe startup/render capture, and visual inspection of that artifact. No M2 work was started.


## Hosted test-duration anomaly — 2026-12-26

- Compared the current run with completed baseline runs rather than assuming the long-running tests were normal. In CI run [51988563480](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51988563480), the Linux test step completed in approximately 3 seconds and Windows in approximately 10 seconds. In current-head CI [51995020387](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51995020387), Linux `cargo test --locked --workspace --all-targets` had remained in progress for more than 10 minutes and Windows for more than 10 minutes at the latest poll. The lockfile workflow independently runs the same check/test sequence and its combined refresh/verify/publish step also remained in progress.
- The test inventory currently consists of six small synchronous unit tests (four scene-layout/camera assertions and two simulation-tick assertions). No test contains an intentional wait or long-running simulation. The duration difference is therefore anomalous; its cause is not established because GitHub does not expose live step logs through the available interface while the jobs remain active.
- Do not weaken or remove the test gate on this evidence. Await job completion/log availability; if the jobs fail or remain stalled, inspect the completed logs and resolve the actual cause. The Linux smoke-launch and render artifact remain blocked behind the test step. M1 stays ACTIVE.


## M1 rendered-scene inspection and shoreline correction — 2026-12-26

- Retrieved and inspected the actual 1280×720 PNG from the GitHub-hosted lavapipe capture in [CI run 51995020387](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51995020387). The capture confirms that the application rendered successfully: sky/atmosphere, ocean plane, sandy landform, green interior and daylight are all visible.
- Visual review did **not** accept the composition. The capture reads as two smooth, stacked oval platforms; the coast is too mathematically regular and does not yet read as a natural island. This is a concrete failure against the visual guide's shape-first, organic-silhouette standard. The uploaded PNG proves renderer execution, not visual quality.
- Corrected the first identified defect in apps/vivarium/src/main.rs (commit 235085d): the shared island mesh now uses a deterministic, bounded radial deformation concentrated around the coastal band, a slightly finer icosphere, and recomputed smooth normals. This preserves the low-cost two-layer blockout and introduces no terrain framework, external dependency, runtime animation or later-milestone feature.
- Added a unit test for the shoreline profile's bounded variation and its return to the unmodified radius at the poles. The change is awaiting a fresh GitHub-hosted Linux/Windows compile, lint, test and render-capture run. No local Rust build is claimed.
- The preceding Linux test suite, Linux application smoke launch and render upload all passed in run 51995020387. The Windows test step remained in progress at the latest poll; its logs were not yet available through the GitHub interface. The lockfile run 51995020299 completed successfully, and CodeQL run 51995020305 completed successfully for Rust and Actions.
- The next visual decision must be based on the new capture. M1 remains ACTIVE; the irregular shoreline correction is not accepted until the new image is inspected. Do not begin M2.


## M1 shoreline correction — hosted verification started

- Source change `235085d7db6868e1266e713aaa9f6b274c651a44` is on `main`. The exact source commit triggered fresh GitHub-hosted [CI run 51997701789](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51997701789) and [CodeQL run 51997701739](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51997701739). Both were in progress at the latest poll; Linux stable, MSRV, dependency policy and Windows jobs were still initialising/installing their toolchains. No result is claimed yet.
- The preceding run `51995020387` completed Linux tests, startup smoke test and render upload, but was superseded and its still-running Windows test job was cancelled when the new source commit arrived. It must not be described as a Windows test failure or pass.
- Documentation follow-up: corrected the stale M0 pointer in the visual style guide so it now directs readers to the active M1 roadmap task. No later milestone was started.


## M1 shoreline correction — formatting finding and correction

- The first hosted CI run for the irregular shoreline change, [51997701789](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51997701789), immediately identified a rustfmt-only failure in the new helper expression and test import ordering. Compilation, Clippy and tests were skipped by the quality job after that gate failed; this was not a Rust compile failure.
- Applied the exact rustfmt changes in source commit `9350ec965dbf8688c0de1d7d1c77cb376a24eebf`. The next CI run must verify formatting and proceed through compilation, tests, smoke launch and a fresh render artifact. The first failed run's artifact upload step correctly found no image because the smoke test was skipped.
- This is a resolved formatting issue, not a reason to weaken CI. The source change remains pending all substantive verification and visual review.


## M1 formatted-source verification — 2026-12-26

- The rustfmt correction is committed on `main` as `9350ec965dbf8688c0de1d7d1c77cb376a24eebf`. Fresh GitHub-hosted [CI run 51997783472](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51997783472) and [CodeQL run 51997783605](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51997783605) target that exact source commit. Documentation commits after the source change are intentionally excluded by docs-only workflow filters.
- The current source now contains seven unit tests in total: five application-scene tests (including the new bounded shoreline-profile test) and the two existing core simulation-tick tests. The earlier six-test inventory in the historical duration-anomaly entry describes the pre-correction source and is intentionally retained as historical evidence.
- CI has now started on GitHub-hosted Linux and Windows runners. The formatting gate, action-pin validation, asset-provenance validation and dependency-policy job have completed successfully. The dependency-policy job's licence, advisory, ban and source checks all passed.
- Linux stable compilation, Windows compilation and the Rust 1.97.1 MSRV check were still in progress at the latest poll. Clippy, test suites, Linux application smoke launch and the new render capture are downstream and have not yet run. CodeQL is also in progress.
- CodeQL's GitHub Actions analysis has completed successfully; Rust analysis remains in progress. An attempt to retrieve live logs for active CI jobs returned GitHub's not-yet-available log blob response; no failure is inferred from that. Continue polling the job state and inspect completed logs if any gate fails.
- The next acceptance decision remains dependent on the actual new 1280×720 render. The earlier image was visually rejected as an overly regular pair of oval platforms; the shoreline deformation is only a candidate correction until the new image is inspected. M1 remains ACTIVE; M2 remains untouched.


## M1 formatted-source verification — hosted gate results update

- Follow-up inspection of [CI run 51997783472](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51997783472) confirms that the Rust 1.97.1 MSRV check has passed. On the stable Linux runner, formatting, action-pin validation, asset-provenance validation, compilation and Clippy have all passed.
- The Linux workspace test command remains in progress. The Linux startup smoke test and render-capture upload are correctly gated behind it and have not run; the run currently has no render artifact. Windows compilation remains in progress, with Clippy and tests pending. CodeQL's Actions analysis passed; Rust analysis remains in progress.
- A fresh attempt to retrieve the active Linux job log returned GitHub's BlobNotFound response, so there is no evidence of a test failure and no basis to alter the test gate. Continue to monitor the hosted job and inspect its completed log as soon as GitHub publishes it.
- Source review confirms that the current island still consists of two scaled instances of one deformed ellipsoid. The angular profile is bounded and tested, but the silhouette remains the principal visual acceptance risk: the previous capture read as stacked oval platforms. Do not treat compilation or the shoreline unit test as visual acceptance.
- Artifact availability was checked directly: run 51997783472 currently exposes no artifact. The earlier downloadable render is from the visually rejected predecessor and must not be presented as the new result. M1 remains ACTIVE; no M2 work has begun.


## M1 landform sculpting — 2026-12-26

- Replaced the shared duplicated island mesh with separately constructed shoreline and interior meshes. Each now receives its own deterministic coastal profile; the interior has an independent profile and broad, low-amplitude relief rather than inheriting an identical oval shell.
- Reworked the coastline from small regular ripples into a multi-scale asymmetric profile: broad headlands and bays dominate, with lower-amplitude secondary detail. The deformation remains deterministic and concentrated around the coastal band, preserving the pole geometry and smooth normals.
- Increased mesh subdivision for the landforms and added broad intersecting relief signals to the interior. This is still a deliberately bounded M1 landform treatment; it does not introduce terrain streaming, a procedural biome system or M2 environmental simulation.
- Updated the shoreline-profile test bounds to reflect the intentionally larger silhouette variation. A numerical sampling check over 128 angular positions gives a radial range of approximately 0.825–1.165 for the shore profile; this is a calculation of the authored function, not a substitute for rendered visual inspection.
- Source commits `37ff15de6c7591fc66d63b0a828b83c103f69792` and `926af7aab671ad93cb9aa201a361cac240873fa9` are on `main`. GitHub-hosted [CI run 51998791561](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51998791561) and [CodeQL run 51998791597](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51998791597) have started against the latest source. Their final results and the resulting render must be inspected before accepting this revision.
- The previous run's Linux tests remained in progress for an unusually long period and GitHub did not publish a readable live log. The new source has its own fresh hosted run; no test result is claimed until that run completes. M1 remains ACTIVE and M2 remains untouched.


## M1 landform sculpting — formatting correction

- The first hosted run for the independently sculpted shoreline/interior meshes identified one rustfmt-only difference in the new `layer_variation` expression. No compilation or test result was reached in that run because formatting is the first quality gate.
- Applied the exact formatter layout in source commit `c0a503be079b98de49f757887d4463491d89e3b2`. A fresh CI and CodeQL run is now required against this formatted source before any render or visual claim is made. The previous run correctly produced no screenshot because its quality job stopped at formatting and never reached the smoke-render step.

## M1 landform revision — current hosted verification checkpoint

- Source head: `c0a503be079b98de49f757887d4463491d89e3b2`. The separate shoreline/interior mesh sculpting and expanded bounded-profile test are present on `main`.
- CI [run 51998874079](https://github.com/zharia/uews_simulation_vivarium/actions/runs/51998874079) is the current source verification run. Linux formatting, action-pin validation, asset provenance, compilation and Clippy passed; the Rust 1.97.1 MSRV and dependency-policy jobs passed.
- The Linux `cargo test --locked --workspace --all-targets` step remains active. Linux smoke launch and image upload are downstream of that step and have not run. Windows compilation remains active, with Clippy and tests pending. CodeQL Actions analysis passed; Rust analysis remains active.
- Repeated job-state inspection confirms that GitHub has not yet published a render artifact. Attempts to retrieve live logs for the active Linux and Windows jobs returned GitHub's `BlobNotFound` response. This is an observability limitation, not evidence of a test or compilation failure.
- The current source has been re-read. The remaining visual risk is structural: both layers are still deformed icospheres, so asymmetric radial variation may not be sufficient to escape the rejected “stacked oval platforms” appearance. The numerical shoreline test proves bounded variation only; it does not prove a convincing island.
- No visual acceptance is claimed. The next acceptance action is to retrieve and inspect the fresh capture once the Linux test and smoke steps complete. If the image still reads as stacked ellipsoids, replace this blockout geometry with a more genuinely coastal landform rather than increasing harmonic noise. M1 remains ACTIVE; M2 remains untouched.

## M1 continuous coastal terrain — implementation and verification checkpoint

- Replaced the two deformed icosphere shells with a deterministic polar heightfield mesh. The sandy landform is now one continuous surface: its perimeter follows the asymmetric headland/embayment profile, and its elevation rises from a low coastal shelf toward the inland centre.
- Rebuilt the vegetated interior as an inset surface using the same world transform and coastal height function. Broad low-frequency upland relief fades to zero at the green/sand boundary, avoiding the former elevated ellipsoid/platform construction. Both surfaces are generated once at startup; this adds no per-frame terrain work, simulation system or dependency.
- Added a 160-segment angular / 32-ring radial mesh with indexed triangles, UVs and computed smooth normals. This is a deliberately bounded M1 scene mesh, not a general terrain framework.
- Replaced obsolete tests that asserted two separate stacked layers with checks for the shoreline waterline, central rise, inset interior and shared transform. Retained the bounded asymmetric coastline and observer-camera tests.
- Source commits on `main`: `bcd219edfbd5fb1af26516a546a19ce8a0c7bd60` (continuous coastal mesh), `f3da3b9716d7c25add5c298ddf16abc82d5d0d0d` (terrain acceptance tests), and `d71277c92bd0cdd14ce13503a6b090fd209f0eeb` (fade upland relief to a conforming beach boundary).
- Verified the Bevy 0.20.1 mesh-construction API against its versioned documentation: `Mesh::new`, `PrimitiveTopology::TriangleList`, `Indices::U32`, vertex insertion and render-asset usage are supported. This is API verification, not a substitute for the hosted compile.
- The previous source run was superseded by the subsequent source commits before its quality jobs could complete. The new source head requires a fresh Linux/Windows CI run and a fresh lavapipe render capture. No compile, test, startup or visual acceptance result is claimed yet.
- The render is the decisive gate. Inspect the new image for a single organic island mass, a readable sandy coastal shelf, a naturally sloping green interior and no disconnected/floating geometry. If the render fails those criteria, correct the geometry before considering M1 complete. M1 remains ACTIVE; M2 remains untouched.

- Follow-up geometry review removed the last discrepancy between the sandy and vegetated coastlines: both meshes now use the identical angular boundary profile, with the green mesh only reducing radial extent. Its heightfield therefore meets the sand at the same coordinates; the upland relief is separately faded to zero at that inset boundary. Source commit `c101bf3d9c234798c19835a79deea2dbcd787de4` triggers the current verification run [52000113654](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52000113654).

- Applied the final rustfmt line-wrap correction to the waterline assertion in source commit `6060be24141cfbebf9d899500aad5c9d1d4f454a`. No behavioural change. The next CI result must be checked against this exact source head; earlier runs were superseded by the follow-up geometry corrections and are not acceptance evidence.


## M1 coastal terrain — CI findings and correction

- Reviewed completed CI run [52000151474](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52000151474) against its actual job logs. The Linux quality job stopped at `cargo fmt --all -- --check`: the Bevy import order and one transform expression did not match rustfmt. The Windows job compiled successfully, then Clippy rejected a test assertion over the compile-time constant `INTERIOR_FRACTION` (`clippy::assertions_on_constants`). Neither platform reached its test suite; the absence of a render artifact is therefore expected.
- Corrected both formatting differences and made the inset-fraction assertion evaluate a `std::hint::black_box` value, preserving the test while preventing Clippy from reducing it to a constant-expression lint. Source commit: `2e44c40fe03aebde378e185df6b028592ad4416d`.
- The Windows compiler had already accepted the continuous coastal mesh. This is useful compile evidence, but not a green quality gate: Windows Clippy failed and Linux formatting failed. MSRV and dependency-policy jobs passed.
- A fresh CI run is required against the corrected source. Its acceptance sequence remains: format, compile, Clippy, complete Linux and Windows tests, Linux lavapipe startup, capture upload, then direct visual inspection. No M1 visual acceptance or milestone completion is claimed.
- Review note: the current landform is a deterministic 160-segment / 32-ring radial heightfield, not the earlier ellipsoid pair. It has no per-frame terrain cost. The actual screenshot remains the decisive test of whether the silhouette, beach shelf and inland relief read convincingly.


## M1 coastal terrain — corrected-source verification checkpoint

- Source under test remains `2e44c40fe03aebde378e185df6b028592ad4416d`; the CI run is [52001444246](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52001444246).
- Linux and Windows have both passed workspace compilation and Clippy. Both are now executing `cargo test --locked --workspace --all-targets`; no test result is yet available.
- Rust 1.97.1 MSRV compilation and dependency-policy checks have passed. Linux formatting, action-pin validation and asset-provenance validation have passed.
- Linux smoke startup and the rendered-scene upload are downstream of the Linux tests. No screenshot has been produced by this run yet, and no visual acceptance is claimed.
- The geometry review confirms the scene uses a single continuous sandy radial heightfield and a conforming inset green surface, both generated once at startup. The remaining art-direction decision is visual: confirm the beach shelf, island silhouette and inland relief in the actual 1280×720 render.
- M1 remains ACTIVE; M2 remains untouched. The next gate is completion of both test suites, followed by the lavapipe capture and direct image inspection. Any failing test or startup log must be resolved before visual sign-off.


## M1 coastal terrain — test observability and visual-review dossier

- The corrected-source run [52001444246](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52001444246) passed Linux and Windows compilation and Clippy, plus MSRV and dependency-policy checks. CodeQL run [52001444221](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52001444221) completed successfully. The two platform test steps in the CI run remained active without a reported result; this is not recorded as a pass.
- Reviewed the test inventory: six focused application tests cover shoreline variation, observer-camera direction and elevation, coastal waterline, inland rise and inset-surface conformity; two core tests cover monotonic and saturating simulation ticks. No test is intended to launch the renderer.
- Corrected the CI test observability: both Linux and Windows test steps now have a ten-minute timeout and run with `-- --nocapture`, so a stalled test cannot occupy a runner indefinitely and completed test names/output are visible. Workflow commit: `a3ab6fd5f8d3c5b4492aa715e0cfa72b3352b5f0`. Current CI run: [52002869987](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52002869987).
- Added the [M1 visual review dossier](reviews/m1-visual-review.md). It records why the earlier stacked-oval render was rejected, the corrected geometry under review, the acceptance rubric and the precise sign-off conditions. The dossier deliberately labels all visual criteria pending until the new capture is inspected.
- M1 remains ACTIVE; M2 remains untouched. The next gate is a clean result from both instrumented test steps, then Linux lavapipe startup, artifact upload and direct inspection of the fresh 1280×720 capture. No visual acceptance is claimed.

- Visual-standard review against [the canonical visual style guide](style/visual-style-guide.md) identified a further explicit gap: the current land and ocean use basic Bevy `StandardMaterial` base colours; no material-aware cel-shading treatment is implemented yet. The review dossier now separates landform/composition assessment from rendering-signature acceptance. A generic PBR/low-poly appearance is not sufficient for M1 sign-off.
- README project status now describes the continuous sculpted coastal heightfield accurately and links the visual-review dossier. Latest documentation commit: `f7c9ea3f529d0f8386f85ecd717a796542da0bc3`.


## M1 verification — instrumented CI run in progress (2026-12-26)

This checkpoint supersedes earlier statements that the workflow was still running compilation. In run [52002869987](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52002869987), Linux and Windows have now both passed formatting where applicable, workspace compilation and Clippy. The Linux dependency-policy job and Rust 1.97.1 MSRV job have also completed successfully.

Both platform jobs are currently executing the instrumented workspace test command:
`cargo test --locked --workspace --all-targets -- --nocapture`
with a ten-minute step timeout. No test result has yet been reported. The Linux lavapipe smoke test and image capture are downstream of the Linux test step; the artifact list is still empty. The concurrent CodeQL analysis is also still running. These are active checks, not passes.

The previous long-running test step is therefore now being bounded and made observable. If this run reaches its timeout, the next correction must be based on the actual test output and exit status; do not mask the issue by weakening or removing tests.

The art-direction review also identified a distinct implementation gap: basic PBR base-colour materials do not yet meet the canonical material-aware cel-shading standard. The fresh render will establish the actual visual baseline, but M1 cannot receive visual sign-off while this gap remains evident.

**Current disposition:** M1 ACTIVE; M2 NOT STARTED. No fresh render is available for examination yet.


## M1 CI build-cost refinement (2026-12-26)

The instrumented run [52002869987](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52002869987) reached the test step on both platforms after passing formatting, compilation and Clippy. Review of the workspace profiles showed that the ordinary `cargo test` command selects Cargo's separate `test` profile, which can trigger a second full code-generation build of Bevy after the `dev`-profile compilation and Clippy gates have already built the dependency graph.

The CI test command is changed to `cargo test --profile dev --locked --workspace --all-targets -- --nocapture` on Linux and Windows. This retains the complete test suite and test harness, but it does **not** reuse fully code-generated dependency artefacts from `cargo check` or Clippy: those checks produce different artefacts. The first current-head run confirmed that the test-profile dependency graph still required a substantial code-generation build and exceeded the ten-minute timeout before reaching test execution. No test failed; no test result was obtained. The follow-up workflow raises both test-step timeouts to 30 minutes to accommodate the initial build. A successful run will determine whether subsequent Cargo caching makes that allowance comfortably sufficient. Workflow commits: `f69b70235709125ebf4fa217de7ae9dcade251f0` and `d70731451e461f899067d460b5a3412d9ffba186`.

Workflow change: `f69b70235709125ebf4fa217de7ae9dcade251f0`. The resulting current-head CI run must still pass both test suites and produce the Linux lavapipe screenshot before visual review can proceed.


## M1 shoreline geometry correction (2026-12-26)

A deeper source review found that the original coastal elevation was evaluated using the horizontally distorted radius. Because the shoreline radius intentionally varies with angle, this could produce a varying shoreline elevation even though the waterline test passed at its single sampled point. The test therefore did not adequately validate the generated mesh.

Corrected `build_coastal_surface` so elevation follows the normalised radial ring (`radial * extent`) while the asymmetric coastline profile affects horizontal X/Z placement. This preserves the same underlying elevation where the inset vegetation meets the sandy surface and puts every outer shoreline vertex on the same sea-level contour.

Replaced the single-point waterline test with a generated-mesh test that inspects all 160 outer-ring vertices and checks their world-space elevation against the ocean plane. The inland-rise test was updated to the simplified one-argument elevation profile. No per-frame work was added.

Source commit: `4c31eab2b496271d143956869b7a29130936823c`. This change is not considered verified until the current-head Linux and Windows test suites pass and the new rendered capture is inspected.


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


## M1 test-build timeout diagnosis and correction — 2026-12-26

Hosted CI run [52004547499](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52004547499), source commit `4484b4305d284c10c84fc325d48a860d152b6400`, passed Linux formatting, action-pin validation, workspace compilation and Clippy. Rust 1.97.1 MSRV and dependency-policy jobs also passed. The Linux test step then timed out after ten minutes while Cargo was still compiling dependencies for the test harness; the log ends with `context canceled` and the explicit step-timeout error. No Rust test binary had reported a result. The Linux smoke test was skipped and no PNG artifact was created. Windows compilation and Clippy passed; its test step was cancelled when the overall run was already failing, so Windows tests are unverified, not failed.

The diagnosis corrects the previous profile-refinement assumption: `cargo check` and Clippy do not generate the fully code-generated artefacts required by `cargo test`. Selecting `--profile dev` aligns profile settings but does not eliminate the first test-harness dependency build. The workflow now grants 30 minutes to both Linux and Windows test steps. This preserves the complete test command and output; it does not weaken coverage. Workflow correction: `d70731451e461f899067d460b5a3412d9ffba186`.

**Next gate:** inspect the fresh CI run triggered by that workflow commit. Require both platform test suites to complete, then Linux lavapipe startup and capture. The 30-minute allowance is a pragmatic first-build bound, not evidence that tests pass. M1 remains ACTIVE; M2 remains NOT STARTED.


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


## M1 capture timing correction — 2026-12-26

Current candidate [52013597341](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52013597341) has passed Linux formatting, compilation, Clippy and all 9 workspace tests; MSRV, dependency policy and CodeQL also passed. Windows compilation and Clippy passed; its all-target tests were still running when the next correction was committed, so no Windows test pass is claimed for that run.

The isolated window-capture script correctly selected the `vivarium` X11 client window and rejected its contents. The 1280×720 PNG was not black, but was nearly uniform X11 window background (mean 0.718373, standard deviation 0.00189012). The capture occurred approximately four seconds after the startup marker, which is emitted before the first completed render. The software Vulkan path was still preparing the scene; the image is therefore a failed capture, not a scene render. No shader parse/validation error was reported in the application log.

Commit `30ca8e97c67d10951321279f2e39e45219d0ed67` first added a 15-second pixel-variance wait. Subsequent commits `5a1d399ecb5037dba0926353c103b9d093a2936c` and `981128ea27beda2d1d4ee6ce17c68b3fb8ea9aa6` extended the observation window to 30 seconds, the application lifetime to 45 seconds and the outer smoke timeout to 60 seconds. The script checks shader/render-pipeline diagnostics during the wait and requires a 1280×720 non-uniform image from the actual Vivarium window. A startup marker alone cannot produce a passing capture.

Latest source-head CI is [52015991069](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52015991069), pending at the time of this update. The preceding 30-second-capture candidate was superseded before it reached full verification; no result is claimed. The previous images remain rejected. M1 remains ACTIVE; M2 remains NOT STARTED.


## M1 runtime capture investigation — 2026-12-26

The previous candidate (`b124327c02b3ad0954a96466f9ac95d121bd1e11`) passed the full Linux all-target test suite: 7 Vivarium geometry/camera tests and 2 vivarium-core tests, all green. The Linux smoke test then launched Vivarium on Mesa llvmpipe and found the correct 1280×720 application window, but its captured frame was effectively uniform beige (mean 0.718373; standard deviation 0.00189012). No shader or render-pipeline diagnostic was reported. The capture was rejected and retained only for diagnosis as [artifact 17937328880](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52013597341/artifacts/17937328880). Windows tests were cancelled after the Linux job failed, so they remain unverified.

The capture harness had been taking one screenshot shortly after the startup marker. A startup log does not prove that the first visible frame has rendered, particularly on the two-core software Vulkan runner. The current source candidate `981128ea27beda2d1d4ee6ce17c68b3fb8ea9aa6` changes only the smoke capture timing/validation: it polls the actual application window for up to 30 seconds, allows the application to run for 45 seconds, and gives the outer Xvfb wrapper 60 seconds. It retains the 1280×720 and non-uniform-image requirements and still treats shader/pipeline diagnostics as fatal.

Current hosted verification: [run 52015991069](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52015991069). At the last inspection, MSRV and dependency policy had passed; Linux compilation and Windows compilation were still running; Linux/Windows Clippy, tests and smoke capture were pending. No artifact had been produced yet. The previous source candidate's CodeQL analyses passed in [run 52013597266](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52013597266).

**Disposition:** M1 remains ACTIVE. If the longer polling window still yields a uniform frame, investigate camera/scene visibility and the Bevy render/atmosphere state rather than extending the timeout indefinitely. Do not accept the milestone or begin M2 without a valid current-head render and visual inspection.


## M1 capture-wait candidate — 2026-12-27 00:16 SAST

Source candidate `981128ea27beda2d1d4ee6ce17c68b3fb8ea9aa6` is under GitHub-hosted verification in [run 52015991069](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52015991069). At the latest API inspection, the Rust 1.97.1 MSRV and dependency-policy jobs had passed. Linux and Windows all-target test steps were both still running; Linux smoke capture remained downstream of Linux tests. No artifact had been published. The paired CodeQL run [52015991096](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52015991096) had completed Actions analysis and was still running Rust analysis.

This candidate changes the smoke harness only: it waits up to 30 seconds for a non-uniform 1280×720 frame from the actual application window, permits the application to run for 45 seconds, and extends the outer Xvfb timeout to 60 seconds. It preserves shader-diagnostic rejection and the non-uniformity threshold. The preceding candidate's Linux tests passed 9/9, but its first-frame capture was uniform beige and was correctly rejected. No visual acceptance is claimed for either candidate. M1 remains ACTIVE; M2 remains NOT STARTED.


### Capture-script static validation — 2026-12-27 00:20 SAST

The revised `scripts/capture-window.sh` was independently checked with `bash -n` in the working environment and passed shell syntax validation. This establishes only that the shell parses; it does not validate X11 window selection, Vulkan startup, shader execution, rendered pixels or artifact upload. Those remain the responsibility of hosted run [52015991069](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52015991069), which was still running its Linux and Windows all-target tests at the time of this check. No render artifact was yet available.


### 2026-12-27 — render-pipeline isolation and Windows test timeout

Run [52015991069](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52015991069) completed. Linux formatting, compilation, Clippy, 9/9 all-target tests, smoke capture, MSRV and dependency policy passed. The new 1280×720 artifact (ID 17939462953) is the correct application window, but visual inspection shows only a dark island silhouette; the numeric non-uniformity guard was therefore too permissive. Windows compilation and Clippy passed; the first all-target test dependency build exceeded its 30-minute limit while compiling Bevy crates, so Windows tests remain unverified.

Two controlled changes are now on `main`: `20d8f0a97e1122ad9c2232e2d79aa2137f964fe0` removes the custom WESL/ExtendedMaterial path temporarily and restores ordinary StandardMaterial for both terrain surfaces, isolating whether the custom fragment path is suppressing material colour. `c6e9781b3c7a76818961067a490df1aada64d760` raises both platform test-step limits to 60 minutes without changing test coverage. Follow-up run [52022587990](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52022587990) is queued. The capture rubric now explicitly requires visual distinction between sky, ocean, sand and vegetation; pixel variance alone cannot pass M1. M1 remains ACTIVE; M2 remains NOT STARTED.


### 2026-12-27 — direct image inspection and unlit terrain diagnostic

The actual uploaded 1280×720 image was opened and inspected. It is a dark navy island silhouette; sand and vegetation are not rendered legibly. The non-uniformity guard is insufficient and this image is rejected. Commit `b72fe4d141cc8e8d99869029b23e4889af908eb3` sets only the two terrain StandardMaterials to `unlit: true` as a controlled diagnostic, holding camera, geometry, ocean, atmosphere and daylight constant. A colour-restored capture will implicate the lighting/shadow/exposure/atmosphere interaction; continued darkness will move the investigation upstream to material assignment, mesh visibility, depth or render ordering. This unlit state is diagnostic only. Hosted CI [52023102900](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52023102900) and CodeQL [52023102940](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52023102940) were pending at this checkpoint. M1 remains ACTIVE / NOT ACCEPTED; M2 NOT STARTED.

### 2026-12-27 — visual diagnostic resolved to the lighting pipeline

Inspected the actual 1280×720 unlit diagnostic artifact from CI run 52023102900 (artifact 17941567641). Sand, green upland, ocean and sky are all present. This narrows the previous dark-silhouette failure to the lit rendering path; geometry/material assignment is no longer the leading hypothesis. CI run 52023102900 passed Linux and Windows quality, all-target tests, MSRV and dependency-policy gates; CodeQL run 52023102940 passed.

Committed `e5af46d461a64477199dafea8b0103bb3341ef8b`: restore lit terrain materials and change camera exposure alone from EV100 13 to EV100 0, leaving daylight, atmosphere, geometry, normals, ocean and camera fixed. This is a controlled exposure diagnostic, not a final art-direction setting. Hosted validation: [52028176313](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52028176313).

M1 remains ACTIVE / NOT ACCEPTED. Inspect the new render and then correct the actual lighting cause; do not accept unlit flat colour or infer visual success from a passing smoke test. M2 remains NOT STARTED.

### 2026-12-27 — review correction to exposure experiment

Line-by-line review found the preceding exposure-isolation edit had changed only the sandy StandardMaterial. The vegetated material remained `unlit: true`, so the EV100 0 candidate was not a valid test of both surfaces under daylight. Corrected in `6dd2759f7197c1958d874aae3669d16291a89c01`: both terrain materials now explicitly use `unlit: false`; EV100 remains 0. Disregard run 52028176313 for conclusions about vegetated terrain lighting. Revalidate this corrected source and inspect a fresh render before changing lighting or accepting M1. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.

### 2026-12-27 — daylight vector corrected; regression guard added

Bevy 0.20.1 documents DirectionalLight as shining along the entity transform's forward direction (local -Z). The prior X rotation `-PI/4` sent that vector upward, away from the island. Corrected the X rotation to `+PI/4` in commit `c95eb77f103e41ebc61ba26122e4c1614c74bb6a`; both terrain materials are lit and exposure remains EV100 0 for the first corrected-light render. Factored the Euler angles into `DAYLIGHT_EULER` and added a unit test requiring the transformed light direction to point downward in commits `6853b4c0430d9ee50023056609cd5ca0f930dca1` and `49e5db027fbb132438a7530e6f29553fa8ad16e2`. The earlier EV100 0 run is invalid: it was cancelled and its source had one unlit terrain material. Await the current source-head CI and inspect a new capture before further art-direction changes. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.

### 2026-12-27 — daylight direction expressed as an explicit vector; diagnosis corrected

Review found that the previous Euler X-rotation sign interpretation was wrong; the claim that the original `-PI/4` necessarily pointed upward is withdrawn. Replaced the Euler transform with explicit light-travel direction `(-0.35, -0.85, -0.4)` using `Transform::IDENTITY.looking_to(DAYLIGHT_DIRECTION, Vec3::Y)` in `30f51f54ed747cb9d3b8d255d7cc5adfbaadb702`. The regression test now checks the transformed local -Z vector itself, not a presumed Euler sign. Removed the obsolete PI import in `0d9e505db2e7b4a56bd2844b8e601a04f395d695`. Prior sign-based diagnosis is withdrawn; fresh CI and image inspection must establish whether this correction improves the lit terrain. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.

### 2026-12-27 — resolve rustfmt gate

CI run 52030134134 caught only rustfmt import ordering/wrapping in the daylight regression-test module. Formatting failed before compile/test/render, so the run provides no runtime evidence. Applied the exact formatter diff in `a2468df357e8c9a7a2326595a8aafbc19bdcde0e`; validate this head afresh.

### 2026-12-27 — current validation candidate and evidence state

Current source head: `1063194d6e28cf0c2a363c0f92f09a19ecfcb85b`. Current hosted CI: [52030261892](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52030261892); CodeQL: [52030261906](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52030261906). At last inspection, formatting, asset provenance, action-pin checks, dependency policy and Rust 1.97.1 MSRV had passed on the CI candidate; Linux compilation and Windows setup/compilation remained in progress. CodeQL Actions analysis had passed while Rust analysis remained in progress. No current-head all-target test, runtime capture or visual result is claimed. The M1 dossier and README have been reconciled to the active StandardMaterial implementation and current source SHA.


### 2026-12-27 — current candidate validation and documentation correction

### 2026-12-27 — current candidate validation and documentation correction

Application source candidate `1063194d6e28cf0c2a363c0f92f09a19ecfcb85b` is being validated by [hosted CI run 52030261892](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52030261892). Windows compilation, Clippy and all-target tests passed. Rust 1.97.1 MSRV and dependency-policy checks passed. Linux formatting, asset provenance, action-pin validation, compilation and Clippy passed; Linux all-target tests remained in progress at the latest inspection. No render artifact was yet available. CodeQL [52030261906](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52030261906) passed.

A documentation consistency audit found stale historical status text in the README, including an obsolete CI candidate and the withdrawn Euler-sign explanation. The README's current milestone and project-status records have been reconciled in documentation-only commit `611db8042e24931e9eb5d65a290dfe540287e62f`. The application source under test is unchanged.

M1 remains ACTIVE / NOT ACCEPTED. Do not advance to M2 until a fresh lit render from the current application source is inspected and visually accepted. The flat unlit diagnostic and dark lit silhouette remain rejected; a passing variance check is not a substitute for visual review.


### 2026-12-27 — first current-source lit render reviewed; exposure calibration

CI [52030261892](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52030261892) completed successfully for source `1063194d6e28cf0c2a363c0f92f09a19ecfcb85b`: Linux and Windows compilation, Clippy and all-target tests passed; Linux runtime smoke and artifact upload passed; MSRV and dependency policy passed. CodeQL [52030261906](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52030261906) passed. The fresh 1280×720 application capture, artifact `17945026068`, was inspected directly and rejected because EV100 0 with raw-sunlight illumination clips the sky and washes both terrain materials almost white.

The visual review establishes the immediate defect as overexposure. Candidate commit `e051362da36100fe3642f7bfa8d4df87050b8f9f` changes only camera exposure to EV100 13.0 for a controlled daylight calibration; the value remains provisional pending a new current-head capture. The smoke test's non-uniformity condition is not a visual acceptance criterion.

M1 remains ACTIVE / NOT ACCEPTED. Do not begin M2 until a fresh, correctly exposed render is inspected and accepted.


## M1 visual review and coastline refinement — 2026-12-27

- **Verified source:** `e051362da36100fe3642f7bfa8d4df87050b8f9f`.
- **CI:** [52034831859](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52034831859) completed successfully. Linux formatting, compilation, Clippy, all-target tests, smoke launch and rendered-scene artifact upload passed; Windows quality, MSRV 1.97.1 and dependency policy passed.
- **CodeQL:** [52034831839](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52034831839) completed successfully.
- **Render evidence:** artifact [17946806506](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52034831859) was downloaded and inspected at 1280×720. EV100 13 corrected the previous severe overexposure. Sky, ocean, sand and vegetation are distinguishable.
- **Visual finding:** the image is still not a professional M1 deliverable. The island silhouette and beach read too uniformly oval, and the upland remains visually smooth. This is a visual-quality finding, not a CI defect.
- **Refinement committed:** `d1a29842029a1b3c1a56aee7da6dd0d49109057b` increases coastline mesh resolution to 192 angular segments × 40 radial rings, strengthens asymmetric headland/embayment harmonics and adds a restrained 13th-order contour variation. The shoreline-shape regression bounds were updated to test the intended stronger variation.
- **Current validation:** CI [52037519473](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52037519473) and CodeQL [52037519523](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52037519523) were queued when this record was written. A fresh capture from the refined head is mandatory.
- **Task pointer:** M1 CI and initial render inspection are complete. The active task is the coastline/landform refinement, followed by another native-resolution capture and review. M1 remains ACTIVE / NOT ACCEPTED; M2 has not started.


### 2026-12-27 — refined coastline source review and current validation

The current `main` head is `be4ac178b4374824f8c1482925fb0396884e55de`. It includes the M1 coastline refinement introduced in `d1a29842029a1b3c1a56aee7da6dd0d49109057b`: mesh sampling increased to 192 angular segments × 40 radial rings, the broad asymmetric coastline harmonics were strengthened, and restrained 9th/13th-order contour detail was added. The subsequent source change only applied rustfmt's line-wrapping correction to the harmonic expression; it did not change the calculation.

- CI [52037599410](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52037599410): Windows quality passed, including tests; MSRV 1.97.1 and dependency policy passed. Linux formatting, action-pin validation, compilation and Clippy passed. Linux all-target tests remained in progress at this checkpoint; no smoke capture or artifact was yet available.
- CodeQL [52037599459](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52037599459): in progress at this checkpoint.
- The previous EV100 13 capture is from the earlier source head and is not evidence of the refined coastline's appearance. The current-head render must be downloaded and reviewed before the refinement is accepted.
- Review note: higher mesh resolution and harmonic variation are implementation facts, not proof of a naturally convincing silhouette. The next decision is image-led. If the beach remains uniformly elliptical or the upland remains visually flat, continue M1 art direction rather than marking the milestone complete.

**Task pointer:** complete current-head CI/CodeQL, inspect the fresh render, and continue M1 refinement until the visual acceptance rubric is met. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — material-aware terrain colour candidate

The current M1 source now adds deterministic vertex colours to both generated land meshes. The green inset receives broad canopy variation and restrained elevation response; the sand receives subtle warm variation and a damp-edge darkening. RGB multipliers are bounded to 0.82–1.16 and alpha is fixed at 1.0. Two tests cover colour variation bounds and vertex/colour cardinality.

Source commits: `f909e63b0acce039f91c9b044c877f6242b0cdd7` and `26ee31fca014a602c16bea794c4fbb9d62f26668`. CI [52038500847](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52038500847) and CodeQL [52038500746](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52038500746) were pending after the source update. Earlier CI [52037599410](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52037599410) remained stalled at Linux all-target tests; it has no render artifact. The new source must pass its own validation and produce a fresh image before any visual acceptance.

**Task pointer:** inspect the new CI and CodeQL runs, then download and assess the exact-head render. The colour pass is a candidate, not accepted art direction. Continue adjusting M1 landform/material presentation until the scene satisfies the visual review dossier. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — formatting defect corrected; exact-head validation restarted

The first CI run for the new terrain vertex-colour pass, [52038535346](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52038535346), failed at the formatting gate. Its log isolated two rustfmt line-wrapping differences in the new helper and test; compilation, tests and smoke capture were therefore not reached on Linux. Commit `e890c4e13cc7ba5ba9d22f67c85ae6eccd23a140` applies the exact formatting correction without changing the colour calculation.

Fresh current-head checks: CI [52038629342](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52038629342) and CodeQL [52038629344](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52038629344) were queued/pending at documentation time. No artifact is available from the vertex-colour candidate yet.

**Task pointer:** complete exact-head CI and CodeQL; inspect compiler/test results; obtain and visually review a fresh capture. Do not accept the vertex-colour treatment on code inspection alone. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — corrected terrain-colour source validation progress

The exact current source head is `e890c4e13cc7ba5ba9d22f67c85ae6eccd23a140`. CI [52038629342](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52038629342) has passed Linux asset provenance, formatting, action-pin validation, Rust 1.97.1 MSRV and dependency policy. Linux compilation is in progress; Windows toolchain setup passed and its Cargo cache step was still running at the last check. CodeQL [52038629344](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52038629344) is in progress. Tests and smoke capture have not yet run, and no current-head image artifact exists.

**Task pointer:** finish compilation and all-target tests, resolve any compiler/test findings, obtain the exact-head render and inspect it. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — Clippy defect corrected; M1 validation restarted

CI [52038629342](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52038629342) compiled the source on Linux and Windows but failed both Clippy jobs on `clippy::four_forward_slashes`: two lines in the new terrain-colour helper's documentation comment used `////`. Formatting, Rust 1.97.1 MSRV and dependency-policy checks passed; tests and smoke capture did not run, and no artifact was produced. Commit `702ebee5d1c4d29c90510786cadf3ad355124ad4` corrects the comments directly on `main`, with no executable-code or lint-policy change.

**Current task:** exact-head hosted CI and CodeQL, then obtain and inspect the new render. The colour pass remains unverified visually. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — corrected source clears compilation and lint gates

The new exact-head CI run [52039546076](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52039546076) has passed Linux and Windows compilation and Clippy, Windows all-target tests, Rust 1.97.1 MSRV and dependency policy. CodeQL [52039546039](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52039546039) passed. Linux all-target tests are still running; smoke launch/capture has not yet been reached and there is no render artifact. The vertex-colour treatment remains a candidate until its own image is inspected.

**Task pointer:** complete Linux tests, obtain and inspect the exact-head render, and continue visual refinement against the M1 rubric. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — native-resolution render rejected; upland sculpting is the active M1 task

The exact source head `702ebee5d1c4d29c90510786cadf3ad355124ad4` passed the complete hosted verification pipeline: Linux and Windows compilation, Clippy and tests; Linux application smoke/capture; Rust 1.97.1 MSRV; dependency policy; and CodeQL. CI [52039546076](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52039546076), CodeQL [52039546039](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52039546039). Its exact-head 1280×720 image, artifact [17948382949](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52039546076), was downloaded and inspected.

The image is legible and correctly exposed, but is not a professional M1 deliverable: the green interior reads as a smooth dome, the beach is too uniform, and the terrain lacks a convincing ridge/valley hierarchy. M1 therefore remains ACTIVE / NOT ACCEPTED. This review supersedes earlier notes that said the first current-head capture was still unavailable.

The next deterministic terrain refinement is committed directly to `main`:
- `be52b58fb911181a5f2ad179e626826a5091dd2a`: terrain mesh increased to 256 angular × 64 radial samples; upland relief now combines interlocking ridges, three broad summits, a cross-ridge shoulder and a shallow drainage hollow; canopy and sand tonal fields are strengthened while remaining bounded.
- `d38cb078a6de30363a3c0b269cc3b941b34914eb`: regression-test range updated to reflect the deliberately stronger but clamped canopy field.

Current source head is `d38cb078a6de30363a3c0b269cc3b941b34914eb`. CI [52042073244](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52042073244) and CodeQL [52042073200](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52042073200) were pending when this entry was written. No new validation or visual result is claimed for the candidate. The next task is to complete those checks, inspect its exact-head render, and continue M1 art direction until the native-resolution acceptance rubric is met. M2 is NOT STARTED.


### 2026-12-27 — rustfmt correction and exact-head validation restart

The first CI attempt [52041968123](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52041968123) for the sculpted-terrain candidate failed at formatting only; its log supplied the exact rustfmt changes. Commit `d38cb078a6de30363a3c0b269cc3b941b34914eb` applies those changes without altering the relief or material calculations. Corrected source head: `d38cb078a6de30363a3c0b269cc3b941b34914eb`. Fresh CI [52042073244](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52042073244) and CodeQL [52042073200](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52042073200) are queued. Continue from this exact head; do not treat the failed formatting attempt as validation. M1 remains ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — sculpted-relief candidate validation checkpoint

Current M1 source candidate: `d38cb078a6de30363a3c0b269cc3b941b34914eb`. The previous exact-head image was rejected for its smooth-dome interior and uniform beach. The candidate now uses a denser 256 × 64 terrain grid, interlocking ridges, three broad summits, a shoulder, a shallow drainage hollow and stronger bounded material variation. Shoreline continuity and conforming interior geometry remain regression-tested.

CI [52042073244](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52042073244): Linux formatting, compilation and Clippy passed; Windows compilation, Clippy and tests passed; MSRV and dependency policy passed. Linux all-target tests remain in progress. CodeQL [52042073200](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52042073200) passed. The Linux smoke capture has not yet run and no candidate render artifact is available.

**Next task:** complete Linux tests, inspect the exact-head 1280 × 720 capture, and continue M1 terrain/art-direction work until the review rubric is met. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — visual evidence decoupled from long-running tests

CI run [52042073244](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52042073244) remained in the Linux all-target test step, with the smoke capture sequenced after it. This meant a stalled/slow test suite withheld the visual artifact even though formatting, compilation, Clippy, Windows tests, MSRV and dependency policy had passed.

Commit `2bae79e5a3334d1718607869b215aeb2c94ea92c` reorders the Linux job: after compile and Clippy, it now builds and smoke-renders the application, then runs the unchanged all-target tests. The capture upload remains unconditional after the test step. This makes the visual review artifact available independently of test-suite duration while retaining tests as a required gate.

Fresh run [52043946403](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52043946403) is queued against the workflow change. No image is claimed until its artifact is downloaded and inspected.

**Immediate task:** inspect the 52043946403 Linux job, retrieve its render artifact as soon as uploaded, and continue M1 refinement based on the actual image. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — artifact publication moved ahead of tests; exact-head validation underway

The prior workflow change moved smoke capture before tests but left artifact upload after the 60-minute test gate. That did not actually decouple artifact availability from a stalled test suite. Commit `4eedb4832b1228c92dd52999ba66c78f29f029be` corrects the ordering: capture, upload artifact, then run the unchanged all-target tests.

Exact-head CI [52044187798](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52044187798) is running on `main`. Linux asset provenance, formatting, action-pin checks, compilation and Clippy have passed. Windows compilation, Clippy and tests have passed; Rust 1.97.1 MSRV and dependency policy have passed. Linux is in the smoke-test step; artifact upload and the unchanged all-target test suite are downstream. No render is claimed until the exact-head artifact is downloaded and visually inspected. CodeQL [52044187878](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52044187878) is the companion analysis.

The README was synchronized in documentation commit `761d647d96be159bdf007a662bd090a849bd4e6d`. This does not alter the application source or the CI head being validated.

**Immediate priority:** obtain the fresh 1280×720 capture, inspect it at native resolution against the M1 visual rubric, revise the terrain/materials based on the actual deficiencies, and repeat exact-head validation. Do not start M2. M1 ACTIVE / NOT ACCEPTED.


### 2026-12-27 — exact-head M1 render rejected; radial profile corrected

CI [52044187798](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52044187798) and CodeQL [52044187878](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52044187878) passed on head `4eedb4832b1228c92dd52999ba66c78f29f029be`. The 1280×720 capture, artifact [17950391498](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52044187798/artifacts/17950391498), was downloaded and inspected. It is rejected: the green interior remains a smooth radial mound, the beach is nearly uniform, a large hard blue-green shadow patch is visually unexplained, and the near shoreline contains an abrupt angular inset.

The source review found the structural cause: `coastal_height` encoded a 1.65-unit centre-to-shore rise and a test explicitly preserved it. Commit `565f63dd3a608f638ede06088a31f305703eabea` replaces that radial summit with a broad, low upland platform and continuous beach ramp, revises the terrain-profile invariant accordingly, and strengthens bounded sand material variation. These changes are a new candidate, not an accepted render.

Fresh exact-head CI [52046271427](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52046271427) is queued. **Current task:** validate the candidate, obtain and inspect its own image, and continue art direction against the actual render. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — false-positive render capture corrected

The broad-platform candidate `0008ff506ecd7e8e4c142027a048164c03f9eb7c` passed formatting, compilation, Clippy, all 13 tests, Windows quality, MSRV and dependency policy in CI [52046358995](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52046358995). Its render artifact [17951271245](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52046358995/artifacts/17951271245) was inspected and rejected: it is an almost uniform tan frame, with no visible ocean, vegetation or island. The existing smoke capture had accepted this premature frame because it measured only global mean and variance.

Commit `12659044c15b5a8574070634c4893b6de8f6342b` changes the capture gate to require visible sky, ocean, sand and vegetation regions, as well as native 1280×720 dimensions and non-blank pixels. Fresh CI [52048514026](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52048514026) and CodeQL [52048513982](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52048513982) are queued.

**Current task:** validate the stronger capture gate, inspect a complete scene frame, then correct the underlying camera/geometry/material issue. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — unified island surface candidate

The exact-head image from `b6cd5b74` (CI [52050885765](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52050885765), artifact [17952833368](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52050885765/artifacts/17952833368)) was inspected and rejected. Disabling directional shadows did not remove the dark polygonal patches. Source inspection identified intersecting terrain surfaces: the inset green mesh's negative relief passed below the sandy mesh, which occluded it and created hard-edged patches.

The corrective candidate at `9c6dd08da35f1cce3c12a2fc9f6455ee8a1d98f2` replaces the two overlapping surfaces with one continuous heightfield and a smooth linear-space vertex-colour transition. Regression coverage checks the unified surface and palette boundary. CI [52053030542](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52053030542) and CodeQL [52053030521](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52053030521) are validating it. No new image has yet been reviewed. The next gate remains exact-head render inspection; M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — unified-surface formatting correction

The first unified-surface validation [52053030542](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52053030542) failed only at rustfmt. Commit `a6046ba0595a2e18b8a76f5e699a7782640d2e57` applies the formatter's exact wrapping changes. Fresh CI [52053119945](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52053119945) and CodeQL [52053119910](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52053119910) target the corrected source. The render has not yet been produced or inspected. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — bound CI capture operations

The unified-surface candidate passed compilation and Clippy, but its Linux smoke-capture step did not publish an artifact. The job log was unavailable, so no exact blocked subprocess is asserted. Commit `8c67dbf2ffe2ecc29fbe8332d6d29c544d131449` adds per-command timeouts around X11 enumeration, XWD capture and ImageMagick inspection, with retries for transient capture failures. This is CI reliability work only; it does not constitute visual acceptance. The next exact-head run must publish a native 1280 × 720 render for inspection. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — whole-phase capture deadline

The first capture watchdog revision bounded individual external commands but left cumulative retry time unbounded. Commits `d2249936` and `1cba5055` add a 35-second whole-phase deadline and check it between pixel-classification operations. This prevents repeated slow image checks from extending the smoke stage indefinitely. The visual outcome is still unknown; the unified-surface candidate requires a fresh inspected render. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — outer smoke-stage watchdog

The Linux smoke step continued beyond the script's own capture deadline, with the background `cargo run`/timeout lifecycle the suspected but unconfirmed cause (job logs were unavailable). Commit `51cf9222` adds a two-minute workflow-step timeout. Artifact upload remains unconditional so failed captures are still surfaced. This is an execution bound, not a visual result; the unified-surface render remains unreviewed. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — separate build from renderer launch

The smoke stage [52056778160](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52056778160) reached its two-minute timeout without an artifact. The combined `cargo run` path obscured whether build latency or renderer startup was responsible. Commits `eacbd25d` and `269afcbd` add a dedicated `cargo build --locked --package vivarium` step and launch `target/debug/vivarium` directly for capture. The smoke stage remains bounded at two minutes. Await the new exact-head render before assessing the geometry. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — renderer build and capture timeout correction

The exact-head run [52056778160](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52056778160) passed source checks but its two-minute smoke timeout expired during a clean Cargo code-generation build. Logs confirmed dependency compilation was still underway; no render was produced. The workflow now separates the application build from visual capture and allows 20 minutes for the smoke stage. Capture operations and the application observation window are bounded. Workflow candidate `23b8d42089c31470c2fe9a984a921af4946ac274` is queued in CI [52057517510](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52057517510); CodeQL [52057517566](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52057517566) is running. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — first unified-surface render

Exact-head CI [52057517510](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52057517510) produced render [artifact 17955952561](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52057517510/artifacts/17955952561), inspected at 1280 × 720. The overlapping-mesh defect is removed, but broad near-black upland facets remain; M1 is rejected. Insufficient ambient/environment fill is the current lighting hypothesis. Commit `ff47ed6` adds restrained cool global ambient fill; commit `709738c` accepts the expected SIGTERM exit code from the renderer after capture. Both await exact-head CI and a fresh render. The clean full executable build took approximately 18 minutes; Cargo caching should improve subsequent builds. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — upland facet and capture lifecycle correction

The unified-surface render [artifact 17955952561](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52057517510/artifacts/17955952561) was inspected at 1280 × 720. It confirms the mesh intersection is removed, but the upland still has near-black facets and the beach is too uniform. The prior short-wavelength, high-amplitude relief is replaced with broad rolling forms and wide summits; regression limits now guard against steep cuts. CI logs also showed the capture succeeded after four seconds but then waited for a nested timeout, causing the outer smoke timeout to return 124. The capture script now shuts the application down immediately after saving the verified frame.

Commits: `87c5d5c5` (terrain relief), `01fb686e` (capture lifecycle), `b2b1a489` (relief regression bounds). The latest source candidate is awaiting exact-head CI and a fresh visual inspection. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — sky-fill and material variation candidate

The softened-relief capture [artifact 17957441481](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52060857210/artifacts/17957441481) is a clear improvement in landform scale, but retains two large near-black regions. Candidate `f92072e7fff530a5cbacfd5564d7619eb46ca4cf` adds a strong cool global sky-fill term (4,500 cd/m²), shifts sunlight closer to overhead and increases broad bounded vertex-colour variation. Exact-head CI [52063291178](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52063291178) and CodeQL [52063291205](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52063291205) are running. No render from this candidate has yet been reviewed. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — revise dark-upland diagnosis and increase ambient fill

The softened-relief capture [17957441481](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52060857210/artifacts/17957441481) shows two uniform near-black regions despite broader, lower-amplitude terrain. The previous relief-only diagnosis is withdrawn. The working hypothesis is insufficient ambient contribution at fixed EV100 13, with cast shadows disabled. The global fill was raised from 4,500 to 18,000 units, retaining the overhead direct-light direction and restrained material variation. This is an experiment, not an accepted visual fix; the next capture must decide it.

The candidate's Windows, MSRV and dependency-policy checks were green; CodeQL completed successfully. Linux visual capture was still building when superseded. Current application candidate: `b960b0569d762801eb604374aa1c4b1d925a211d`. Fresh exact-head CI and render pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — ambient-fill hypothesis rejected; unlit isolation test

The 18,000-unit ambient-fill render [17958594494](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52065353100/artifacts/17958594494) passed CI and was inspected at native resolution. The dark-green regions were essentially unchanged. Pixel samples distinguish them from both adjacent lit vegetation and ocean, so the ambient-fill change is not an adequate fix. The next diagnostic sets the terrain material to unlit while retaining geometry and vertex colours. This will determine whether the fault lies in material/vertex data/topology or PBR normals/lighting. Diagnostic commit a4e9556d; exact-head CI and capture pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — unlit isolation confirms PBR lighting/normal defect

The unlit diagnostic capture [17959870813](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52067259912/artifacts/17959870813) removes the dark regions while preserving the terrain palette and topology. This isolates the defect to PBR lighting or generated normals rather than vertex colour or missing geometry. Unlit is diagnostic only. A regression test now checks that every generated terrain normal remains upward-facing (Y component above 0.55). Exact-head CI pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — generated-normal regression finds zero-Y normals

The first terrain-normal regression failed on Windows with minimum normal Y = 0. The dark regions are therefore plausibly caused by generated normals, not insufficient ambient fill. The test now reports zero-length normal vertex indices separately from downward/horizontal normals. Commit 81dde0ec is awaiting exact-head CI. The next fix will target mesh/normal generation. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — correct normal test magnitude assumption

The first normal test incorrectly classified area-weighted vectors with squared magnitude below 0.5 as degenerate. The revised test checks true zero-length vectors separately and normalises nonzero vectors before checking upward orientation. This corrects the test, not the renderer. Commit 0130b80c is awaiting exact-head CI; PBR fix remains open.


### 2026-12-27 — explicit heightfield normals replace degenerate smooth accumulation

The unlit diagnostic isolated the dark patches to PBR lighting. A correctly normalised regression then identified zero-length normals on many innermost polar rings. The renderer now derives normals explicitly from angular and radial finite differences, assigns an up normal to the centre, and restores the PBR material. This directly addresses the identified defect rather than further tuning ambient light. Commit e9c43e17; exact-head CI and a fresh render pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — correct explicit-normal build ordering

CI caught that positions were moved into the mesh before the explicit normal generator borrowed them, and rustfmt required a line wrap. Normals are now calculated before position ownership transfers to the mesh. This is a build correction, not yet a visually validated fix. Commit 2581a81e; exact-head CI pending.


### 2026-12-27 — evaluate normals in world space

The local-space normal regression reported Y = 0.148, but the terrain is non-uniformly scaled (12.0, 1.85, 8.5). The relevant orientation is the inverse-transpose transformed normal. The test now applies inverse scale and normalises before asserting upward orientation; the actual finite-difference normal generator is unchanged. The same run saw a transient RustSec advisory database HTTP 403 in dependency policy, requiring a clean rerun. Commit d6018d39; exact-head CI pending.


### 2026-12-27 — isolate PBR lighting; inspect terrain normals

The unlit capture [17959870813](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52067259912/artifacts/17959870813) removes the dark regions entirely while preserving the continuous island silhouette. The defect is therefore in the lit material pipeline, not mesh overlap or missing geometry. The same image shows the upland relief is too subtle and reads as a flat plateau. The next diagnostic renders generated terrain normals as RGB in an unlit material, distinguishing bad normal data from PBR light/exposure configuration. Diagnostic commit 252e80e14ea72b2ba6275b23edf577c3161f3fb1; exact-head CI and capture pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — world-space normal visualisation diagnostic

A temporary unlit diagnostic encodes inverse-scale-transformed, normalised world-space terrain normals into RGB. This allows direct inspection of the generated normal field without PBR lighting. It is a diagnostic-only render and must be reverted before final M1. Current candidate 66cfe964; exact-head CI and capture pending.


### 2026-12-27 — isolate runtime normal map from unit tests

The normal-map diagnostic initially replaced authored vertex colours in test builds, correctly tripping the palette-transition regression on Windows. The RGB override is now compiled only outside cfg(test); unit tests continue to exercise the authored material palette. The failure is documented, not hidden by weakening the test. Fix commit fa7d4fd976d8d7707a53a8947e8aefe637ceb014. No exact-head run was yet associated with this commit; the following docs commit triggers a fresh CI run. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — restore PBR and authored palette after normal diagnosis

The inverse-scale world-space normal regression passed on Windows. The temporary RGB normal-map encoding replaced terrain vertex colours and tripped the beach-palette test, as expected for a diagnostic. It has been removed; authored palette and PBR shading are restored while explicit heightfield normals remain. Candidate 20b114e3; exact-head CI and render pending.


### 2026-12-27 — PBR normals fixed; terrain contrast refinement

The PBR capture [17961487863](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52072281752) confirms the dark patches are gone. Explicit finite-difference normals over the polar heightfield, corrected for non-uniform world scale, resolve the lighting artefact. The image is still too pale and flat for M1. The next candidate reduces global ambient fill from 18,000 to 3,500, shifts direct daylight slightly off vertical, and increases broad upland relief by 2.2×. Tests now require greater relief at observer scale while bounding peak amplitude. Candidate c4fa2905ebea254b0f333cc540aecc1957414bce; exact-head CI and render pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — explicit normals eliminate dark patches; terrain articulation remains

The exact-head workflow [52072281752](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52072281752) passed Linux build/capture/tests, Windows, MSRV, dependency policy and CodeQL. Render [17961487863](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52072281752/artifacts/17961487863) was inspected at 1280 × 720: the dark patches are gone with PBR restored. The remaining deficiency is an overly shallow, smooth upland and uniform beach. Next pass will strengthen broad ridge/summit articulation and restrained low-frequency colour variation, preserving the fixed camera and upward-normal regression. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — broaden upland articulation and elevation palette

The first PBR render with explicit normals is free of dark patches but remains too smooth. The new art-direction candidate widens and strengthens overlapping summits, broadens rolling ridges, softens the upland boundary fade, and uses height-driven green palette variation while keeping the beach warm. Normal-orientation regression remains the guardrail. Candidate e1c438a9; exact-head CI and capture pending.


### 2026-12-27 — broaden relief and smooth its boundary

The first 2.2× relief experiment failed the world-space normal regression (minimum upward component 0.299 versus required >0.55), showing that narrow summits and a power-law boundary fade created excessively steep slopes. The gate is retained. Rolling wavelengths and summit/drainage footprints are broadened, and the boundary fade is changed to cubic smoothstep so its slope returns to zero at the vegetation edge. A rustfmt wrap was corrected. Candidate 630b2df2607de5401b08338bc909e8663f625b36; exact-head CI and capture pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — ease terrain gradients without weakening normal validation

The 2.4× relief candidate failed the world-space normal gate (minimum Y 0.299, required >0.55) and rustfmt. The regression remains unchanged. The broad ridge system is retained, but the power-law boundary fade is replaced with cubic smoothstep and relief gain reduced to 2.0×, eliminating the abrupt terminal gradient while retaining stronger terrain. Candidate c73a94118c335398846635ad78d3060ddf5ba59f; exact-head CI and capture pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — constrain ridge art-direction after regression feedback

The first stronger-ridge candidate failed world-space normal orientation (minimum Y 0.106), the gentle-peak bound, and painterly colour limits. The revision retains broader shoulders but reduces peak amplitudes, restores bounded low-frequency material variation, and uses cubic smoothstep at the upland boundary to avoid a steep fade derivative. Existing geometry and normal guardrails remain unchanged. Candidate 6a8cbf92; exact-head CI and capture pending.


### 2026-12-27 — restore validated slope envelope; articulate with palette

The broadened summit candidate remained too steep (world-space normal minimum Y 0.122) and failed the gentle-peak bound. The smoothstep boundary fade was insufficient. The revision restores the last known passing relief function and uses a stronger but bounded height-responsive green palette, with only modestly increased low-frequency colour modulation. Candidate a3af692e; exact-head CI and fresh render pending.


### 2026-12-27 — remove accidental relief multiplier

Source comparison with the last passing candidate found that the restored relief formula had retained an extra 2.2 multiplier, amplifying slopes beyond the validated normal envelope. The current revision removes that multiplier, restores the known passing colour-variation limits, and retains only a modest elevation-responsive green tint. Candidate ee900a11; exact-head CI and render pending.


### 2026-12-27 — return relief and palette to validated bounds

The 2.0× broadened ridge pass and subsequent 2.2× restoration both failed the world-space normal regression (minimum upward component 0.299). The elevated material-variation pass also exceeded the painterly bounds. The thresholds remain unchanged. The current candidate returns to the proven baseline relief field with a modest 1.25× gain, retains 3,500-unit ambient fill and angled daylight, uses elevation-responsive green tones, and restores the original bounded variation. Candidate 9d24eeb18f549d4dec5c282e190d91e66f6270cd; exact-head CI and render pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — restore normal-validated relief profile

The broad-shoulder 1.4× relief candidate failed the unchanged world-space normal gate (minimum upward component 0.245; required >0.55). Previous 2.2× and 2.4× attempts failed likewise. The normal gate remains intact; terrain relief is restored to the exact profile that passed with explicit normals on 20b114e3. Current art direction relies on 3,500-unit ambient fill, angled daylight and elevation-responsive vegetation colour within existing variation bounds. Candidate ca5259bfa96fc1c657c0d42a629c49a56cc85cf5; exact-head CI and render pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — apply relief consistently to the polar centre

The mesh centre-fan vertex previously used only coastal_height(0), while all surrounding ring vertices also included upland relief. The centre now evaluates the same upland_relief(0, 0, 0) contribution as the rest of the interior. This removes an inconsistent centre point in the heightfield. Candidate 288fd4eb43ece75e7e4243719ae98e935e0ae9ff; exact-head CI and fresh visual capture pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — correct polar centre height continuity

Source inspection found that the centre vertex omitted the upland relief while adjacent ring vertices included it. The centre fan therefore did not sample the same heightfield function as the rest of the mesh. The centre now applies the same relief term; the validated low-frequency profile and explicit normals remain. Candidate 288fd4eb; exact-head CI and render pending.


### 2026-12-27 — restore baseline relief regression

The polar centre relief correction passed the world-space normal test. The remaining Windows failure was the relief-amplitude threshold, which had been raised to >0.20 for the rejected exaggerated-relief experiment. The restored baseline profile is validated against >0.08; this threshold is restored while retaining the world-space normal floor, valley floor and peak ceiling. Run 52076954223 had 11/12 tests pass; only the stale threshold failed. Candidate 9cd2dc0e02dc83c81b1d9e72128e0b210c6cb75b; exact-head CI and render pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — broad low-gradient ridges with consistent centre fan

The centre-fan correction resolves the world-space normal regression; the 9cd2dc0e Windows run had 11/12 tests pass, with only the stale >0.20 relief-spread threshold failing. The threshold has returned to the validated >0.08 contract. A new terrain candidate uses broad overlapping shoulders, wider summit/drainage footprints and cubic boundary fade at 1.4× relief gain. Existing normal, peak, valley and palette gates remain unchanged. Candidate b0d9eee45879ecf2bd84c4b9bb6d5be25546529c; exact-head CI and fresh capture pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — restore directional terrain contrast

Inspection of the 20d131 exact-head 1280×720 render found that 2.2× relief still reads as a smooth green plateau. The 3,500-lux ambient fill is compressing directional response; the upland elevation palette is also too narrow. Candidate da8d40f11188ff9f3d5be9e29460a79db4e126dd reduces ambient fill to 1,400 lux and increases elevation separation in the upland palette. Geometry and all regression bounds remain unchanged; hard shadows remain disabled. Exact-head CI and capture pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — separate overlapping upland summits

The 1,400-lux lighting and deeper palette improved tonal separation, but the upland remained a single smooth cap. The height field's three wide Gaussian summits overlapped into one plateau and the drainage was too diffuse. Candidate d32c866cb593e710c49c80defaf1f8e066fb8796 separates the three summit centres, narrows their footprints and sharpens the central drainage while reducing peak amplitudes. Existing normal, valley, peak and palette gates are unchanged; exact-head CI and capture will determine whether the new landform reads correctly. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — remove radial dome beneath authored upland

Inspection of the separated-summit render found that the upland remained one broad cap. Source review found `coastal_height` still imposed a 0.30-unit radial dome beneath the ridge/valley field. Candidate 2aad6a7e0669bc5e6e22891166e22da029840659 holds the upland datum at 0.035 so distinct summit and drainage geometry controls the interior. The beach still rises continuously from −0.53 to 0.035 (0.565 units); all existing geometry and normal regression gates remain. Exact-head CI and capture pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — correct vertical relief compression

The 1280×720 render from d32c866cb593e710c49c80defaf1f8e066fb8796 remained a nearly featureless plateau despite separated summit functions. Review identified world-transform compression: island horizontal scale is 12.0/8.5 but vertical scale was only 1.85. Candidate 70066d7584e5fcef7f43aad237e8f41c22579b70 raises vertical scale to 3.2 while leaving the validated heightfield, camera, footprint, shoreline and regression gates unchanged. Exact-head CI and fresh capture pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — bound vertical terrain scale

The 3.2× vertical-scale experiment failed the unchanged world-space normal floor (minimum Y 0.4315; required >0.55) and shoreline alignment (shoreline 0.7155 below ocean). Candidate 163fddc75989045b69301439bafc8cc9548af38b uses 2.2× vertical scale and translates the landform to Y=0.046, preserving the exact −1.12 waterline. No regression thresholds are relaxed. Exact-head CI and capture pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — constrain vertical exaggeration to geometry invariants

The 3.2× vertical transform failed two genuine geometry invariants: it moved the shoreline from the ocean datum (sample −0.7155) and reduced the world-space normal floor to 0.4315 (<0.55). The tests remain unchanged. Candidate 6756438df9938319ce33d82fcc609b26f9495916 moderates vertical scale to 2.2× and moves the mesh origin to y=0.046 to preserve the shoreline at approximately −1.12. Exact-head CI must validate both the datum and normal floor before a new render is accepted. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — confine upland taper to the outer boundary band

The 2.2× datum-preserving render passes Windows geometry tests and preserves the shoreline and world-space normal bounds, but visual inspection still shows a flat green cap. Source review found that the cubic relief fade began at radial zero, attenuating summit amplitude by roughly half at the authored summit centres. Candidate d61715d90998d322a83e68572f9e57477f55896 keeps full relief through 78% of the upland and tapers smoothly only through the outer 22%. Summit positions, valley, transform, shoreline datum and tests remain unchanged. Exact-head CI and a new capture pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — tune expanded relief to preserve world-space normals

The outer-band taper exposed the intended summits but one Windows regression measured minimum world-space normal Y=0.5424 (<0.55); the other 11 tests passed. The threshold remains unchanged. Candidate 72ae51dd8410237634dd1c532953714e9e8c9403 keeps the full-relief central 78% and 22% outer taper while reducing relief gain from 2.2 to 2.0. Exact-head CI and render pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — strengthen terrain form at observer scale

Inspection of exact-head render 17978562524 found that the island interior still reads as a broad plateau despite green/beach/ocean separation. Candidate `2c3a7e63ecffb1162d3aa589a4ce8a0997b01514` broadens summit and drainage features, increases rolling relief, and raises relief gain to 2.55× (bounded by the existing sample maximum <0.60 and spread >0.20 tests). The upland colour gradient now spans a narrower 0.10–0.44 local-height interval. No regression gates are relaxed. Exact-head CI and capture pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — widen relief fade to retain normal margin

The strengthened summit/valley candidate passed 11/12 Windows tests; the sole failure was the unchanged world-space normal floor (0.3969 vs >0.55). Relief-spread and peak-ceiling tests passed. Candidate `ad0addacd90c76138a86a5496f2e4019ad2017e4` keeps the 2.55× relief and broad summits but widens the outer fade from 22% to 38% of the vegetated interior. Numerical reproduction of the polar finite-difference normal calculation estimates minimum world-up ≈0.595. No test thresholds are relaxed. Exact-head CI and capture pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — three separated hills and a measurable drainage saddle

The exact-head 2.55× capture 17980846429 improved visible elevation but still reads as one connected plateau. Candidate `c74f30dcd936e68d3eb87138d9301cb001b7bb8c` separates the three hills, strengthens the central drainage saddle, uses a broad 55%-to-edge runout and maps the elevation palette over 0.05–0.60 local height. A new mesh-level test checks every interior vertex for peak/saddle range and absolute bounds; existing world-normal and shoreline gates remain unchanged. Exact-head CI and capture pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — discrete upland hills and mesh-wide relief assertion

The latest inspected capture 17980846429 improved elevation but remained a connected plateau. Candidate `4127a2ee268c216f06aee5cb6fb5964478b46d3a` uses three separated summit masses, a central drainage saddle, 55%-to-edge fade and 2.5× relief. The elevation palette spans 0.05–0.60 local height. A new mesh-wide test validates every generated interior vertex's peak/saddle range and absolute bounds. A first CI attempt found rustfmt-only issues, now corrected. Exact-head CI and capture pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — switch the terrain source to Rootcause

> **Historical / superseded:** This records the interim direct-library experiment. The current M1 implementation uses the pinned RootCause CLI-generated R16 asset; no RootCause crate is linked by the application. See the later M1 RootCause CLI integration record.

The bespoke hand-authored upland field duplicated the intended terrain engine. Vivarium now pins `wrong-nebula/rootcause` at `3c993c50bb1ac86576d937660b1fc7a65131b9a1` and uses `rootcause-terrain::generate_alpine_massif` with the EmeraldCrags preset (128², 1,080 m source extent, 195 m relief, seed 42). Rootcause generates the geomorphology, hydraulic incision and talus relaxation. Vivarium only adapts its Z-up metre heightfield to the Bevy Y-up island mesh and applies the coastline/beach envelope. The adapter is committed in `0208f99442fb8f78676f218e35688fc079f02efd`; the dependency pin is in the immediately preceding commit. Existing mesh tests now exercise Rootcause output; no visual acceptance is claimed until exact-head CI and a fresh capture are inspected. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — correct RootCause terrain method for a tropical island

> **Historical / superseded:** The `generate_uplift_ridge` library candidate described here was replaced by the offline `01_tropical_moist` CLI recipe and committed R16 heightfield. It is not the current application path.

Review of the first RootCause-backed candidate found that `EmeraldCrags` belongs to the explicitly alpine `generate_alpine_massif` generator. Although it is snow-free at the selected parameter, it remains an alpine highland archetype and is not the appropriate geomorphology source for a tropical island.

The interim direct-library integration described here was superseded on 2026-12-27 by the offline RootCause CLI asset pipeline. The current application no longer calls `generate_uplift_ridge` or `erode_analytical` at startup; see the later M1 RootCause CLI integration record. The source field is deterministic (128×128, 8.5 m cells, 195 m uplift envelope, 28° ridge azimuth, seed 42); erosion uses 0.9 Myr and 16 stages with the pinned library defaults for the remaining coefficients. Vivarium retains only the island-specific radial coastline, coastal shelf, beach transition, Bevy mesh adaptation and presentation. The change removes the alpine preset and its snow/rock-specific model from the tropical-island path.

Historical implementation commit: `1d941bd43f412892ca9f1105022f600289d0fc9b`. This source candidate is superseded by the pinned CLI-generated R16 asset integration. Exact-head build, tests, CI and a fresh rendered capture are still required; no visual acceptance is claimed yet. Existing peak/saddle and world-space-normal tests remain acceptance gates and must be corrected in source—not weakened—if the new general terrain exposes a real mismatch.

M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — validate the pinned RootCause CLI export path without confusing it with the runtime island

The pinned RootCause CLI now has a reproducible M1 diagnostic recipe and a dedicated generation workflow. The recipe `assets/recipes/m1-tropical-island.rcp` evaluates `biome_world("01_tropical_moist", weather="fair", road=false, size=129, tex_res=512, density=0.0, seed=42)` and exports a GLB, R16/EXR heightfields, splat/normal/albedo/roughness maps, terrain diagnostics, a six-view lookdev sheet and a manifest. Workflow [52126011513](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52126011513) succeeded at pinned RootCause revision `3c993c50bb1ac86576d937660b1fc7a65131b9a1`; artifact [17982459167](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52126011513/artifacts/17982459167) contains the complete output. RootCause reported 84,976 vertices, 121,648 triangles, 65.54 m relief, 40.16° maximum slope and 1,420 ecological instances.

The lookdev and terrain diagnostic confirm that RootCause can produce a coherent tropical-moist landform and its supporting heightfield/material data. They also show that this particular `biome_world` export is a terrain/biome tile, not the final island-with-ocean composition. It is therefore a generator/export compatibility proof and visual reference, not an accepted runtime asset and not a substitute for the app's island coastline adapter. The application now consumes the committed RootCause CLI R16 heightfield as a static asset, with Vivarium applying its own coastline, beach and Bevy presentation. The RootCause CLI is invoked only by the offline generation workflow; no RootCause crate, CLI, MCP or WASM code is shipped in the app.

The application source candidate is `16f9ad8aa8bbbfe05ab7d14b445741d45c70cfe5`; exact-head Linux/Windows/MSRV/dependency CI and a fresh application-window capture are in progress. The CLI generation workflow is green, but M1 remains ACTIVE / NOT ACCEPTED until the app render is inspected at 1280×720.


### 2026-12-27 — offline RootCause R16 asset integration and verification repair

The M1 application now consumes the pinned RootCause CLI's committed `01_tropical_moist` R16 heightfield as a compile-time asset. It bilinearly samples the 129×129 little-endian uint16 field and adapts it to Vivarium's continuous island mesh, irregular coastline, coastal shelf and beach envelope. RootCause is no longer a Cargo dependency of the application; the CLI is used only by the dedicated offline generation workflow. This is the intended production boundary: RootCause generates natural terrain source data; Vivarium owns island composition and Bevy presentation.

The source/provenance pair is `assets/generated/rootcause/m1/island_height.r16` and `island_source.json`. The recorded heightfield SHA-256 is `b1281b9e6c1dbb2f9605e5684e597dda348ec08241bb953ae7ee855bde58b996`. The generator is pinned to `3c993c50bb1ac86576d937660b1fc7a65131b9a1`, seed 42, grid 129×129. Source-tile metrics are 84,976 vertices, 121,648 triangles, 65.54 m relief, 40.16° maximum slope and 1,420 generated ecological instances; these do not describe the final island mesh.

Review of exact-head CI [52127526237](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52127526237) found rustfmt-only source differences and a stale lockfile retaining the removed `rootcause-core` and `rootcause-terrain` packages. The formatting was corrected and `Cargo.lock` reconciled. The earlier Windows failure was a Rust toolchain download/checksum failure before compilation, not a compile diagnostic. Exact-head CI [52129452543](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52129452543) is the verification run for the corrected source and lockfile. Do not mark this task complete until all required jobs finish successfully and the capture is inspected.

**Current source candidate:** `c71d9512cbf046fcbf1296707da1629d6232cf00`. **Status:** CI run 52130054549 queued; fresh 1280×720 capture pending; M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — correct RootCause relief gain against transformed normal regression

The first completed Windows test suite for the R16 integration passed 13/14 application tests. The failing test, `generated_terrain_normals_remain_upward_facing`, measured minimum world-space normal Y=0.49466 against the unchanged >0.55 floor. This is a genuine geometry regression, not a toolchain or dependency issue.

The source heightfield remains unchanged and valid. Vivarium's adapter gain was reduced from 0.90 to 0.75; the normal threshold was not weakened. A numerical reproduction of the committed 129×129 R16 data, 256×64 polar mesh, and non-uniform island transform predicts minimum world-up 0.5640, mesh relief spread 0.5887 and observer-scale ring spread 0.5425. Exact-head tests must confirm these values within floating-point tolerance. Candidate `c71d9512cbf046fcbf1296707da1629d6232cf00`; CI [52130054549](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52130054549) queued. No visual acceptance is claimed; a fresh 1280×720 capture remains mandatory.


### 2026-12-27 — correct compact-island transform against exact-head Windows tests

The first compact-footprint candidate reduced all three transform axes and failed two existing geometry invariants on Windows: shoreline +0.371 m above the ocean datum and minimum world-space normal Y=0.42625 (<0.55). Compilation and Clippy passed; 13/15 application tests passed. The new footprint regression passed. Corrective commit 348bf635e258bc0e053a2276686119f4142d641c keeps the compact 11 × 8 m horizontal footprint and restores the previously validated vertical scale 2.2. The shoreline and normal tests remain unchanged. A duplicate test-only cfg attribute was also removed. The exact-head verification and fresh 1280×720 capture must confirm the correction; no visual acceptance is claimed. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — calibrate world-space slopes after horizontal compression

The candidate restoring vertical scale 2.2 returned the shoreline to the −1.12 m ocean datum but failed the unchanged world-space normal floor: minimum Y=0.30588 (<0.55), with 14/15 Windows tests passing. The compact footprint test and shoreline test passed. The new candidate 2d67ead1660621fc2e2362c760b505ba454d0d09 reduces vertical scale to 1.0 and translates the mesh to Y=−0.59, preserving the datum from the local shoreline height −0.53 while moderating slopes. No threshold is relaxed. Exact-head CI and fresh capture pending. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — exact-head verification advances; capture gate remains open

Candidate `2d67ead1660621fc2e2362c760b505ba454d0d09` is under CI [52132919314](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52132919314). Windows compilation, Clippy and all-target tests passed. Rust 1.97.1 MSRV and dependency-policy jobs passed. CodeQL [52132919329](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52132919329) passed for Rust and Actions. Linux asset provenance, formatting, action-pin validation, workspace compilation and Clippy passed. The Linux Bevy application build for the 1280×720 capture is still running; smoke launch, artifact upload and Linux all-target tests remain pending. The prior candidate's failed normal tests are superseded by this passing Windows suite; no visual acceptance is inferred. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — first native render reviewed; composition correction underway

The exact-head Linux application capture for `2d67ead1660621fc2e2362c760b505ba454d0d09` is now available as [artifact 17985922646](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52132919314/artifacts/17985922646). It was downloaded and inspected at 1280×720. The complete CI run [52132919314](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52132919314) passed Linux provenance/format/compilation/Clippy/build/smoke/capture/all-target tests, Windows compilation/Clippy/all-target tests, MSRV and dependency policy; CodeQL [52132919329](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52132919329) passed both analyses.

The render is valid and visibly lit, but visual review rejected the composition: the island is too small in the frame, the ocean/sky field is excessively undifferentiated, and the upland relief does not yet read as a sufficiently sculpted landform. The continuous sand/beach and green interior are visible, but the island silhouette and vegetation boundary are too oval and uniform. This is a visual-quality failure, not a runtime or capture-harness failure.

A focused observer-framing correction was committed directly to `main` as [`e8ecd4d`](https://github.com/zharia/uews_simulation_vivarium/commit/e8ecd4d373bcfb91459be1d29dab0d0c93044af7): camera position `(0, 8, 16)`, target `(0, 0, 0)`; the island's approximately 11 × 8 m footprint, source heightfield, ocean datum and terrain geometry remain unchanged. The camera-distance regression test was updated accordingly. Exact-head CI [52135521404](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52135521404) and CodeQL [52135521377](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52135521377) are in progress. The next decision is evidence-led: inspect the new render, then either accept the composition for M1 review or correct the underlying relief/material hierarchy. M1 remains ACTIVE / NOT ACCEPTED; M2 remains NOT STARTED.


### 2026-12-27 — maintainer approves original island composition

The maintainer has inspected the 1280×720 application render from `2d67ead1660621fc2e2362c760b505ba454d0d09` and explicitly approved its visual character, describing it as “fucking gorgeous”. This supersedes the internal review's initial rejection of that composition. The compact island, soft relief, sandy rim, green upland and expansive blue negative space are now the approved art-direction reference. Do not enlarge the island or zoom the camera merely to satisfy the previous generic framing critique.

The closer-camera experiment committed as `e8ecd4d373bcfb91459be1d29dab0d0c93044af7` was already in flight. Its new render is to be compared against the approved reference, not treated as an automatic improvement. If it compromises the miniature-world quality, revert the camera to the approved `2d67ead` values. Keep the underlying 11 × 8 m terrain footprint, RootCause source field, shoreline datum and material palette stable during this comparison.

The maintainer's approval applies to the observed composition, not to outstanding technical or material requirements. The M1 material-aware illustrated-rendering standard and remaining exact-head verification still need explicit closure. M1 remains ACTIVE; M2 remains NOT STARTED.


### 2026-12-27 — M1 visual approval and camera comparison evidence

The maintainer has explicitly approved the exact-head `2d67ead` application render as the M1 composition reference. Its compact island scale, soft RootCause-derived relief, pale sandy littoral, green upland and expansive blue negative space are intentional product qualities. The initial internal rejection of this image is superseded; it remains in the dossier only as historical critique. Do not enlarge the island or tighten the camera merely to satisfy that obsolete critique.

The 1280×720 capture is available from [CI run 52132919314](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52132919314), artifact [17985922646](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52132919314/artifacts/17985922646). Exact-head CI passed Linux asset validation, formatting, action-pin validation, workspace compilation, Clippy, application build, runtime capture, Linux all-target tests, Windows compilation/Clippy/tests, Rust 1.97.1 MSRV and dependency policy. CodeQL [52132919329](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52132919329) passed Rust and Actions analyses.

The already-committed camera experiment `e8ecd4d` remains comparison-only. It moves the observer from `(0, 13, 24)` to `(0, 8, 16)` and the target from `(0, 1, 0)` to `(0, 0, 0)`; it does not alter terrain geometry, footprint, source field, datum or materials. On exact-head CI [52135521404](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52135521404), Windows compilation, Clippy and all-target tests passed; MSRV and dependency policy passed; Linux provenance, formatting, action-pin validation, workspace compilation and Clippy passed. The Linux application build for the comparison capture remains in progress at this record; smoke capture, artifact upload, Linux tests and CodeQL are not yet confirmed. Do not infer a visual result from compilation.

**Next M1 task:** complete the exact-head camera comparison. If the closer view weakens the approved miniature-world composition, restore the original camera and its regression assertion. Once the composition is fixed, return to the outstanding material-aware illustrated-rendering requirement: the current active scene uses ordinary `StandardMaterial`; `assets/shaders/natural_terrain.wesl` exists but is not bound to the scene. Any reactivation must be tested with the real application capture and shader-diagnostic gate, not accepted from source inspection alone. Close only the applicable M1 criteria; keep M2 NOT STARTED.


### 2026-12-27 — restore the maintainer-approved observer composition

The closer-camera experiment `e8ecd4d` preserved the viewing angle but reduced camera distance from approximately 26.8 m to 17.9 m, increasing projected scene scale by approximately 1.5×. This materially compressed the negative space and contradicted the explicitly approved miniature-world composition. The Linux application build for that experiment remained in progress without producing a capture; no visual inspection is claimed. The experiment was rejected on its known framing geometry rather than treated as an unverified improvement.

Commit [`53dc431`](https://github.com/zharia/uews_simulation_vivarium/commit/53dc4317f19ec4c53e141809c22a0d03f53d2b38) restores the original camera position `(0, 13, 24)`, target `(0, 1, 0)` and `>20 m` distance assertion. No terrain, source asset, datum or material code changed. Exact-head CI [52137429428](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52137429428) and CodeQL [52137429392](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52137429392) are in progress. The next M1 task is the controlled activation and real-render verification of the material-aware terrain shader; M2 remains NOT STARTED.


### 2026-12-27 — bind the illustrated terrain material

The previously dormant `assets/shaders/natural_terrain.wesl` is now bound to the island via Bevy 0.20.1 `ExtendedMaterial<StandardMaterial, NaturalTerrainExtension>` in commit [`b64ac5f`](https://github.com/zharia/uews_simulation_vivarium/commit/b64ac5fe4ba1eb97e0204abdb951051e9867d442). The extension exposes a four-band tonal parameter at material binding 100. Its fragment shader performs normal forward PBR lighting, then applies a restrained quantised luminance treatment before Bevy's normal post-lighting processing. The material prepass is explicitly disabled so a prepass/deferred route cannot silently bypass the intended fragment path. The ocean remains on its existing standard material.

The change is deliberately isolated: the approved camera `(0, 13, 24)` looking at `(0, 1, 0)`, island footprint, RootCause R16 heightfield, mesh topology, shoreline waterline, terrain vertex colours and ocean are unchanged. The expected result is a more legible illustrated value structure while retaining the original miniature-world composition. This is an implementation candidate, not yet an accepted visual result.

Exact-head CI [52141842904](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52141842904) and CodeQL [52141842942](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52141842942) are running. The required acceptance evidence is successful Linux/Windows/MSRV quality, a real 1280×720 Bevy application capture, and no shader/render-pipeline diagnostics. Inspect the actual capture before deciding whether the band count or blend strength needs tuning. M1 remains ACTIVE; M2 NOT STARTED.


### 2026-12-27 — first live illustrated-material capture and tonal correction

The material-bound candidate at `6206998bb0856080395a150aa3a876f74034ceab` completed its exact-head Linux application build, smoke launch, capture upload and all-target tests. Windows compilation, Clippy and tests passed; Rust 1.97.1 MSRV, dependency policy and CodeQL passed. CI [52142001917](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52142001917) completed successfully; CodeQL [52142001889](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52142001889) passed. The fresh 1280×720 capture is artifact [17989519900](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52142001917/artifacts/17989519900).

Native-resolution inspection confirmed that the custom shader executes and preserves the approved camera, island footprint, shoreline and ocean composition. It also exposed a material-quality defect: four quantised luminance bands blended at 0.82 create hard, mottled upland patches. The result is too posterised for the intended refined stylised naturalism. This is a visual finding, not a shader compilation or runtime failure.

Two narrow corrective commits were made directly to `main`: [`ff29478`](https://github.com/zharia/uews_simulation_vivarium/commit/ff29478c4b1983e02fe3559676cdb6d0259591f1) raises the band count from four to six; [`5339d78`](https://github.com/zharia/uews_simulation_vivarium/commit/5339d789eab3de107c17116380110df4eb2ce9e5) reduces the cel-treatment blend from 0.82 to 0.38. No geometry, source data, lighting, camera or ocean parameters changed. This is a controlled tonal refinement, not yet accepted. Exact-head CI [52144441788](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52144441788) and CodeQL [52144441747](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52144441747) are the verification runs for the refined candidate.

**Next M1 gate:** inspect the refined candidate's real application capture, compare it directly with the approved smooth reference, and judge whether the treatment adds illustrated form without mottling. Then close remaining scene acceptance and runtime stability/resource-use evidence. M1 ACTIVE / NOT ACCEPTED; M2 NOT STARTED.


### 2026-12-27 — M1 terrain material verification and refinement

The custom terrain material has now passed a complete exact-head application pipeline. CI [52144441788](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52144441788) passed Linux asset provenance, formatting, action-pin validation, workspace compilation, Clippy, Bevy application build, runtime smoke launch, 1280×720 capture and all-target tests; Windows compilation, Clippy and tests; Rust 1.97.1 MSRV; and dependency policy. CodeQL [52144441747](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52144441747) passed both Rust and Actions analyses.

The resulting capture [artifact 17989419881](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52144441788/artifacts/17989419881) was downloaded and inspected. Six tonal bands with a 0.38 blend substantially improve on the first four-band / 0.82 treatment: the terrain's broad sculpted form is legible again and the large posterised patches are reduced. The approved island scale, camera, sand rim, shoreline and surrounding ocean composition remain unchanged. Some tonal boundaries remain too discrete for the intended soft, material-aware illustration.

A further isolated shader refinement is committed as `cd17d207349e79ea42fedf930305f7b20a6f5c68`: six bands remain, band transitions now use smoothstep interpolation, and the treatment blend is reduced to 0.30. No other scene or geometry parameter changes. Exact-head CI and a new native capture are pending. M1 remains ACTIVE / NOT ACCEPTED; M2 remains NOT STARTED. Continue with the capture comparison, then complete the remaining M1 scene, window/fullscreen, sustained-frame and idle-resource checks before any milestone closure.


### 2026-12-27 — current M1 candidate and review-document reconciliation

- Reconfirmed the active application source: the island uses the Bevy 0.20.1 `ExtendedMaterial` path with the custom `natural_terrain.wesl` fragment shader. The prior six-band / 0.38 blend render is the latest completed visual baseline; it was inspected at native 1280×720 and judged substantially better than the rejected four-band / 0.82 treatment, while retaining some overly discrete tonal boundaries.
- Current source candidate `cd17d207349e79ea42fedf930305f7b20a6f5c68` keeps six tonal groups, uses smoothstep interpolation across each band interior and reduces the cel-treatment blend to 0.30. It changes only the shader; the approved camera, RootCause heightfield, mesh, island transform, shoreline, vertex colours, lighting and ocean remain fixed.
- Exact-head CI [52149710053](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52149710053): formatting, action-pin validation, asset provenance, workspace compilation and Clippy passed; Windows compilation, Clippy and all-target tests passed; Rust 1.97.1 MSRV and dependency policy passed. Linux Bevy application build remains IN PROGRESS; smoke launch, capture upload and Linux all-target tests have not yet run. CodeQL [52149709970](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52149709970): Actions analysis passed; Rust analysis remains IN PROGRESS. No visual claim is made for the 0.30 candidate until its own render is available and inspected.
- Reconciled the executive status and material implementation description in the [M1 visual-review dossier](reviews/m1-visual-review.md), which previously retained stale text claiming the active scene used only ordinary `StandardMaterial` instances and that the custom shader was unbound. Updated the README to expose the current source candidate and link the evidence dossier. Historical entries remain as dated history; current-state sections now describe the active ExtendedMaterial path.
- Next M1 work remains evidence-led: finish exact-head CI and CodeQL; inspect the 0.30 capture against the approved original composition and the 0.38 baseline; retain or correct the material treatment; then complete the remaining scene acceptance, window/fullscreen behaviour, sustained-frame stability and idle-resource checks. M1 remains ACTIVE / NOT ACCEPTED. M2 remains NOT STARTED.


### 2026-12-27 — CodeQL closure for the smooth-transition candidate

- CodeQL run [52149709970](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52149709970) has now completed successfully for both Rust and GitHub Actions analysis.
- CI [52149710053](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52149710053) remains in progress at the Linux `cargo build --locked --package vivarium` step. Formatting, action-pin validation, asset provenance, workspace compilation and Clippy have passed; Windows compilation, Clippy and all-target tests have passed; MSRV and dependency policy have passed. The Bevy application build has not yet completed, so runtime smoke, render upload and Linux all-target tests remain pending. No candidate render is available and no visual acceptance is claimed.
- The current documentation head is `2e8990c9786ba31cbc98cd41c9abb5d25e1f29c8`; the source candidate under CI remains `cd17d207349e79ea42fedf930305f7b20a6f5c68`. The intervening commits update documentation only.


### 2026-12-27 — native-resolution baseline review

- Re-opened the six-band / 0.38 baseline PNG at its native 1280×720 resolution. The approved compact island/ocean composition is intact: asymmetric sand rim, raised green interior, broad cool negative space, continuous-looking beach and no obvious floating shoreline edge or stacked terrain surface.
- The image's remaining weakness is material nuance: upland tonal boundaries remain perceptible and some facets read as discrete patches. The next isolated shader candidate (`cd17d207349e79ea42fedf930305f7b20a6f5c68`) addresses only that issue by smoothstep-softening the six bands and lowering the blend to 0.30. Do not change the approved camera, island scale, coastline, shoreline datum or ocean composition to compensate for a material-only issue.
- Updated the visual-review dossier with the actual baseline observations and rubric statuses. This is an evaluation of the 0.38 baseline, not acceptance of the 0.30 candidate or closure of M1.
- CodeQL `52149709970` is now fully PASS (Rust and Actions). CI `52149710053` still reports the Linux `cargo build --locked --package vivarium` step in progress; Linux application smoke, current-candidate render upload and Linux all-target tests remain pending. Windows, MSRV and dependency-policy gates have passed.


### 2026-12-27 — bounded application-build verification

- The first exact-head candidate run [52149710053](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52149710053) completed its earlier gates but remained active in the Linux application-build step without producing a capture. It was cancelled by the subsequent push; no failure or success is inferred from that cancellation.
- Hardened `.github/workflows/ci.yml` so `Build application for visual capture` has an explicit 30-minute timeout. This prevents an unbounded wait before the render smoke test and its artifact can run.
- Fresh CI [52152018697](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52152018697) and CodeQL [52152018708](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52152018708) are queued for head `39f0d76c48c212e3262dea53c1117ceb62a2aa79`. The 0.30 shader candidate remains unchanged; this commit changes CI timeout policy only. No fresh candidate capture is available yet.


### 2026-12-27 — replacement verification run started

- Replacement CI [52152018697](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52152018697) is now running on `main` with the explicit 30-minute Bevy application-build timeout. The dependency-policy job has passed; MSRV has passed; Windows and Linux quality jobs are progressing, with Linux still at workspace compilation. The Linux application capture and tests have not yet run.
- Replacement CodeQL [52152018708](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52152018708): Actions analysis passed; Rust analysis remains in progress. The earlier candidate CodeQL run `52149709970` passed both analyses.
- The current inspectable render remains the verified six-band / 0.38 baseline. The 0.30 smooth-transition candidate has not yet produced its own render. The review pack remains explicitly labelled as baseline evidence, not the unverified successor.


### 2026-12-27 — replacement CI advances through Linux quality gates

- On workflow head `39f0d76c48c212e3262dea53c1117ceb62a2aa79`, replacement CI [52152018697](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52152018697) has passed Linux asset provenance, formatting, action-pin validation, workspace compilation and Clippy. Windows compilation, Clippy and all-target tests passed; Rust 1.97.1 MSRV and dependency policy passed.
- The Linux Bevy application build is now running. The runtime smoke/capture and Linux all-target tests remain pending; no artifact exists for this candidate yet.
- Replacement CodeQL [52152018708](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52152018708): GitHub Actions analysis passed; Rust analysis remains in progress.
- The source candidate remains `cd17d207349e79ea42fedf930305f7b20a6f5c68`; the current head commit changes only CI timeout policy and documentation. The six-band / 0.38 image remains the latest inspectable render. The smooth-transition / 0.30 candidate is not visually judged until its own current-head capture is retrieved and inspected.

### 2026-12-27 — visual evidence package and renewed baseline review

- Re-opened the verified six-band / 0.38 baseline at native 1280×720. The approved compact miniature-world composition remains intact: asymmetric island, continuous pale beach, green upland and broad ocean negative space. No camera or terrain-scale change is warranted.
- Recorded the remaining visual issue: some upland tonal boundaries remain perceptible. The six-band / 0.38 material is an improvement over the rejected four-band / 0.82 treatment, but the smoothstep / 0.30 candidate still requires its own actual render before a material decision.
- Assembled a portable review pack containing the verified PNG, detailed assessment, and standalone HTML presentation. Its evidence identity is source `5339d789eab3de107c17116380110df4eb2ce9e5`, CI `52144441788`, artifact `17989419881`, and PNG SHA-256 `edfed85424027b6cfbe4336a1dd226adb9a46d7dcdbac4f03ff69e2d444c3dea`. The pack is explicitly a baseline, not a depiction of the 0.30 candidate.
- Replacement CI `52152018697`: Windows compilation/Clippy/tests, Linux provenance/formatting/action-pin/workspace compile/Clippy, MSRV and dependency policy passed. Linux Bevy application build remains in progress; runtime capture and Linux all-target tests are pending. Replacement CodeQL `52152018708`: Rust and Actions analyses passed.
- M1 remains ACTIVE / NOT ACCEPTED. M2 remains NOT STARTED. Next gate is the 0.30 candidate's own current-head application render and native-resolution comparison, followed by the outstanding window/fullscreen, sustained-frame and idle-resource checks.

## M1 candidate verification and CI review — 2026-12-27 (continued)

The smooth-transition terrain shader candidate remains the active M1 visual refinement. This review reconciles the public README with the actual evidence and records the distinction between the last inspected render and the unrendered candidate.

- Candidate source: `cd17d207349e79ea42fedf930305f7b20a6f5c68`; six tonal bands, smoothstep-softened within-band transitions and 0.30 blend. The shader refinement does not alter the approved camera, geometry, heightfield, shoreline, ocean or composition.
- Replacement CI: [52152018697](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52152018697), workflow head `39f0d76c48c212e3262dea53c1117ceb62a2aa79`. Windows compilation, Clippy and all-target tests pass. Linux asset provenance, formatting, action pins, workspace compilation and Clippy pass. Rust 1.97.1 MSRV and dependency policy pass.
- The Linux Bevy application build remains in progress. Its smoke launch, render capture and Linux all-target tests have not yet run; no candidate artifact exists. CodeQL run [52152018708](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52152018708) passes both Rust and GitHub Actions analysis.
- The latest inspected image remains the six-band / 0.38-blend baseline from CI 52144441788, artifact 17989419881. The 0.30 candidate must not be described as visually verified until a fresh exact-head image has been captured and inspected at native resolution.
- Documentation audit found that the README's previous project-status paragraph incorrectly attributed the completed baseline build/capture to the unverified 0.30 candidate. Corrected in commit `4a2c618d51e0c1a269dcdd9c020e47b2ae8515e6`.
- CI workflow review found that the Linux job invokes `cargo build --package vivarium` as a dedicated step and then invokes the same build again inside `scripts/smoke-launch.sh`. This is redundant work. Do not alter the active run; after it concludes, consolidate the compile and smoke sequence so there is one bounded build path while preserving artifact-before-tests ordering.

**Disposition:** M1 remains ACTIVE / NOT ACCEPTED. No M2 implementation is authorised by this review. The next acceptance-critical result is the current-candidate Linux build, runtime smoke, capture and Linux tests, followed by native-resolution visual comparison against the 0.38 baseline.


### 2026-12-27 — remove duplicate Linux application compilation

- Audited the Linux visual-capture path end to end: the workflow previously ran `cargo build --locked --package vivarium` and then called `scripts/smoke-launch.sh`, which independently ran the same Cargo build before launching the executable. This duplicated the most expensive step and made the 30-minute build timeout separate from the actual smoke/capture timeout.
- Consolidated the path into one bounded workflow step, `Build, smoke-test and capture M1 scene`, with a 35-minute ceiling. The existing smoke script remains the single owner of compilation, Lavapipe selection, startup verification, full-scene pixel checks, PNG production and clean application shutdown. Artifact upload still occurs before the all-target test suite, so a later test timeout cannot erase an already-produced review image.
- Committed directly to `main` as `25dbef2179e67aea3268ca067af05aefa8ec0aba`. This is a CI execution-path correction, not a claim that the 0.30 shader has rendered or that M1 is accepted.
- The prior run [52152018697](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52152018697) was still inside its standalone Bevy application build at the time of correction. The push supersedes that run under the workflow's existing cancel-in-progress policy. The replacement run must establish whether a single build plus capture completes within the new bound.

**Disposition:** M1 remains ACTIVE / NOT ACCEPTED. The next meaningful deliverable is a fresh exact-head render and its native-resolution comparison with the 0.38 baseline, not further documentation-only iteration.

### 2026-12-27 — M1 presentation operation and sustained-render acceptance harness

- Implemented explicit primary-window configuration: product title, 1280×720 initial resolution and resizable window. Added F11 to toggle between normal windowed presentation and borderless fullscreen on the current monitor. This is the only presentation control; the observer camera remains fixed and no editor/game controls were introduced.
- Extracted the mode transition into a small pure function and added a regression test for both windowed → borderless-fullscreen and borderless-fullscreen → windowed transitions.
- Extended the headless render harness beyond first-frame capture. After verifying sky, ocean, sand and vegetation pixels, it now observes the application for 60 seconds, samples process CPU and resident memory every five seconds, requires the process to remain alive, captures a second frame and checks its dimensions/non-blank content, then shuts the application down cleanly. The outer runtime timeout is 180 seconds to accommodate capture plus observation.
- Corrected the Linux CI execution path so compilation occurs once inside the smoke script, rather than once in a separate workflow step and again inside the script. The combined build/capture step has a 35-minute bound; artifact upload remains before the longer all-target test suite.
- Code changes: window/fullscreen and regression test in 55b51cd / d0adc8f / d31107c; sustained observation in c842a94 / ea0c5bc; single-build CI path in 25dbef2. Current application source head: d31107c6dc8bc97fd39b1ac33e8b014dbc00516a.
- Current exact-head CI [52154406037](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52154406037) and CodeQL [52154406114](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52154406114) are queued. No compile, runtime, render or fullscreen success is claimed until those checks complete. The Linux runner uses Lavapipe; its CPU/RSS observations will be labelled as software-rendering measurements, not target-GPU performance claims.

**Disposition:** M1 remains ACTIVE / NOT ACCEPTED. This increment closes a real product-operation gap and makes the acceptance harness measure sustained execution rather than merely the first frame; visual material acceptance and target-desktop profiling remain open.

- First exact-head attempt [52154406037](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52154406037) exposed one rustfmt-only import-order correction in the new test module. Applied the formatter's requested ordering in 15ef0ef; no compilation had yet run on that attempt. Replacement exact-head CI/CodeQL must verify the corrected source.

- Exact-head CI [52154534492](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52154534492) passed formatting and asset provenance but exposed missing explicit imports for Bevy 0.20.1 window types in the new presentation system. The compiler diagnostics were retrieved and the imports added explicitly from Bevy's window module in b713501. This is corrected source, not yet verified; the replacement run must compile the new head.

- Increased the outer Xvfb runtime bound to 180 seconds in 66e4808. The previous 120-second allowance was too close to the sum of the 30-second first-frame search, 60-second observation and bounded second-frame capture operations; the larger ceiling avoids truncating a valid observation while remaining finite.

- Replacement attempt 52154759414 again stopped at rustfmt before compilation because the explicit window-module import needed to follow Bevy's `shader::ShaderRef` ordering. Applied the exact formatter order in 3b6ab52; the next exact-head run is the first one able to compile the presentation implementation. No application build or render is claimed from the superseded attempt.

- Current corrected-source verification is [CI 52154874841](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52154874841) and [CodeQL 52154874899](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52154874899), on application source commit 3b6ab52f238a87d93930e84daf470e0c72feeb1a. Windows compilation, Clippy and all-target tests pass; MSRV and dependency policy pass; Linux asset provenance, formatting and action-pin validation pass. Linux workspace compilation is currently running. No current candidate render is available yet.


## M1 exact-head verification — 2026-12-27 (corrected presentation implementation)

The current application source head is `3b6ab52f238a87d93930e84daf470e0c72feeb1a`. This supersedes the earlier `d31107c` checkpoint recorded above; the intervening changes corrected Bevy imports, formatting and the outer Xvfb runtime allowance.

- Linux asset provenance, formatting, action-pin validation, workspace compilation and Clippy: PASS.
- Windows compilation, Clippy and all-target tests: PASS.
- Rust 1.97.1 MSRV and dependency policy: PASS.
- CodeQL Rust and GitHub Actions analyses: PASS ([52154874899](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52154874899)).
- Linux Bevy build, Lavapipe startup, complete-scene capture and 60-second observation: IN PROGRESS ([CI 52154874841](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52154874841)).
- Linux all-target tests: PENDING, after capture upload.
- Fresh 0.30 shader candidate image: NOT YET AVAILABLE; the only inspected render remains the 0.38 baseline.

The application now has explicit 1280×720 resizable-window defaults and F11 windowed/borderless-fullscreen transitions, covered by a two-direction regression test. The headless acceptance path checks the scene's sky/ocean/sand/vegetation regions, keeps the app alive for 60 seconds, checks a second frame and shuts down. Its CPU reporting uses `ps` process `%CPU`, which is a lifetime-average value rather than an interval-delta measurement; it must not be used as a rigorous five-second idle-CPU metric. This instrumentation limitation is recorded for correction before performance conclusions are drawn. RSS observations remain specific to the software-rendered CI runner.

**Disposition:** M1 remains ACTIVE / NOT ACCEPTED. The next acceptance-critical deliverable is the current-head image and completed Linux test result, followed by native-resolution comparison and real-desktop/target-hardware validation. M2 remains PENDING.


## M1 runtime evidence instrumentation correction — 2026-12-27

A review of the sustained-render harness found that `ps -o %cpu` reports a process lifetime-average CPU percentage, not utilisation over the immediately preceding five-second interval. The old values were unsuitable as idle-CPU evidence. The measurement has been replaced rather than relabelled:

- `scripts/measure-runtime.py` samples Linux `/proc/<pid>/stat` user+system CPU ticks and divides each tick delta by the actual monotonic elapsed interval. Percentages are relative to one logical CPU; multithreaded processes may exceed 100%.
- RSS is read from `/proc/<pid>/status` at each sample. The report records each interval, CPU seconds, CPU percentage, RSS, observation duration, sampling interval and environment limitation.
- `scripts/test-runtime-measurement.sh` runs a short live-process integration check and validates the JSON schema, sample count, interval and RSS values. CI syntax-checks the Bash harnesses, byte-compiles the Python helper and executes this integration test before the application build/capture stage.
- The CI artifact now contains both `vivarium-m1.png` and `vivarium-m1-runtime.json`, allowing the visual frame and runtime measurements to be reviewed as one evidence set.
- The old `ps %CPU` accumulator and its misleading summary have been removed.

Implementation commits: telemetry helper `e7e297f`; capture integration `2ca257c`; artifact publication `6cd5a9b`; obsolete metric removal `50c828c`; telemetry integration test and CI gate `4659aa4`.

The earlier exact-head CI [52154874841](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52154874841) never produced a terminal Linux render result or artifact. It is treated as inconclusive, not passed. The new corrected instrumentation is under exact-head verification in [CI 52157459613](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52157459613); [CodeQL 52157459643](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52157459643) is also queued. The 0.30 shader candidate still has no inspected render.

**Disposition:** M1 ACTIVE / NOT ACCEPTED. Do not use software-rendered Lavapipe metrics as a proxy for target-GPU frame pacing, power or thermals. The next evidence gate is the exact-head render + JSON observation artifact, Linux all-target tests, then native-resolution comparison against the 0.38 baseline and direct desktop validation.


## Linux CI execution bounds — 2026-12-27

The latest Linux job remained active at workspace compilation without reaching the render stage or exposing retrievable job logs. To prevent another unbounded wait, the Linux workspace compilation and Clippy steps now each have explicit 25-minute step timeouts. The combined application build/smoke/capture stage retains its 35-minute bound; the inner Xvfb runtime remains separately bounded. This is a guardrail, not a claim that the stalled job's root cause has been diagnosed.

The updated workflow is source head `f00cbe9f21f384c85f9e1fa9d297e9109527e1a6`, with CI [52157730263](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52157730263) and CodeQL [52157730273](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52157730273) queued. The preceding run [52157459613](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52157459613) has passed Windows, MSRV, dependency policy, and the new Linux smoke/telemetry script-validation step; its Linux workspace compilation remains in progress and its render artifact has not been produced.

**Disposition remains unchanged:** M1 ACTIVE / NOT ACCEPTED. The 0.30 candidate has no current-head render. Do not infer visual or target-hardware performance success from the baseline image or software-rendering checks.


## M1 execution audit — 2026-12-27

The current exact-head gate state, shader-source comparison, capture/telemetry methodology and outstanding acceptance checklist are recorded in [M1 execution audit](reviews/m1-execution-audit-2026-12-27.md). CI 52157730263 has passed provenance, formatting, action-pin validation, smoke/telemetry script checks, Linux workspace compilation and Clippy, Windows compilation/Clippy/tests, MSRV and dependency policy. CodeQL 52157730273 has completed successfully for both Rust and GitHub Actions. At the latest observation (19:23 UTC), the Linux application build/smoke/capture step remained in progress; artifact upload and Linux all-target tests were pending. The job-log endpoint returned BlobNotFound, so no root cause is inferred. The audit and README were corrected on main in commits e80c1c4 and 5c21c27. M1 remains ACTIVE / NOT ACCEPTED; M2 remains NOT STARTED.


## M1 candidate render and exact-head verification — 2026-12-27

The 0.30 smoothstep candidate has now been rendered and inspected. Exact-head CI [52157730263](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52157730263) completed successfully on `f00cbe9`; CodeQL [52157730273](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52157730273) passed for Rust and Actions.

- Linux: provenance, formatting, action pins, smoke/telemetry script validation, workspace compilation, Clippy, Bevy application build, llvmpipe Vulkan startup, full-scene 1280×720 capture, 60-second unattended observation, second-frame verification, clean shutdown and all-target tests passed.
- Linux tests: 16 Vivarium application tests and 2 core tests passed.
- Windows: compilation, Clippy and all-target tests passed.
- Rust 1.97.1 MSRV, dependency policy and CodeQL passed.
- Fresh candidate image: [artifact 17995483979](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52157730263/artifacts/17995483979). Approved 0.38 baseline: [artifact 17989419881](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52144441788/artifacts/17989419881).

The candidate preserves the approved miniature-world framing and softens the dark tonal discontinuity on the upland. Review prefers the 0.30 blend over the 0.38 baseline; maintainer visual acceptance remains open. CI llvmpipe telemetry reported 274.05% CPU relative to one logical CPU and maximum RSS 511,292 KiB over 60 seconds/12 samples. These software-rendering measurements are not target-hardware performance evidence.

**Evidence defect found:** artifact 17995483979 contains the PNG but not the runtime JSON, although the measurement process wrote the report. The CI log confirms the 60-second observation and aggregate values, but the raw sample series is not downloadable. This is now corrected in source: `af542fb` writes telemetry to the ignored workspace `target/m1-evidence/` directory and validates its schema/sample count; `d7f34a1` adds a mandatory evidence-file check and uploads the workspace JSON path. Replacement CI [52160419747](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52160419747) is queued on the corrected source/workflow head; CodeQL [52160419735](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52160419735) is running.

**Disposition:** M1 remains ACTIVE / NOT ACCEPTED. The next task is to verify the replacement artifact contains both PNG and runtime JSON. Then complete real-desktop resizable/windowed and F11 fullscreen checks and target-GPU frame-pacing/idle-resource observations. M2 remains NOT STARTED.


## M1 evidence-path correction — 2026-12-27

Replacement CI [52160419747](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52160419747) proved that the telemetry JSON is generated and validated inside the job container (12 samples over 60 seconds), but its evidence-verification step used the host-expanded `github.workspace` path. That path did not resolve to the container's `$GITHUB_WORKSPACE` mount, so the step failed, only the PNG was uploaded, and Linux all-target tests were skipped. The render and telemetry generation themselves passed.

Workflow commit `3f1b6d0` now verifies the JSON using the container's `$GITHUB_WORKSPACE` environment variable and uploads the file via a workspace-relative path. The next exact-head run must pass the evidence check, upload both PNG and JSON, and complete Linux tests before this subtask is closed.

**Disposition:** M1 remains ACTIVE / NOT ACCEPTED. The fresh 0.30 candidate image is available and visually preferred in review; the remaining automated evidence task is to prove two-file artifact publication and the full Linux test gate. Real-desktop F11/window behaviour and target-hardware performance remain outstanding.


## M1 artifact gate: remove invalid host/container path check — 2026-12-27

CI [52162648803](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52162648803) confirmed that the corrected smoke process writes and validates the runtime JSON and that the artifact action can find and upload both the PNG and JSON (artifact [17997613682](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52162648803/artifacts/17997613682)). The job failed immediately beforehand because a separate host-shell verification step tried to test the container's workspace path using the host's `$GITHUB_WORKSPACE` value. The build, render, 60-second observation and telemetry generation succeeded; Linux all-target tests were skipped because that redundant check failed.

Workflow commit `1ab18cd` removes the invalid host-shell path test. The artifact uploader now acts as the mandatory evidence gate: it uploads the runner-temp PNG and workspace-relative JSON and uses `if-no-files-found: error`. Linux tests follow successful upload. This is the smallest structural correction to the actual failure mechanism; it avoids another host/container path workaround.

**Next gate:** a fresh exact-head CI run must complete Linux evidence upload and all-target tests. M1 remains ACTIVE / NOT ACCEPTED pending that run, native desktop window/F11 checks, target-GPU performance observations and maintainer visual acceptance. M2 remains NOT STARTED.


## M1 exact-head verification close-out — 2026-12-27

The corrected workflow at `1ab18cd2184373880214e96d02a5b6c27499c061` is now verified. CI [52167656256](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52167656256) completed successfully, and CodeQL [52167656321](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52167656321) completed successfully for Rust and GitHub Actions. The Linux quality job passed provenance validation, formatting, action-pin checks, telemetry-script integration tests, workspace compilation, Clippy, application build, full-scene capture, sustained runtime observation, mandatory evidence upload, and all-target tests. Linux tests: 16 application + 2 core, all passing. Windows compilation/Clippy/tests, Rust 1.97.1 MSRV, dependency policy and both CodeQL analyses also passed.

The upload step's log confirms **two files uploaded** to [artifact 18000535581](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52167656256/artifacts/18000535581): the 1280×720 render and raw runtime JSON. The render appeared after 3 seconds and passed scene-content checks (sky 22.03%, ocean 68.65%, sand 3.69%, vegetation 2.04%). The 60-second unattended observation recorded 12 interval samples, 277.99% average CPU relative to one logical CPU and maximum RSS 509,280 KiB. The second frame and clean shutdown passed. The unusually high CPU reading is from Mesa llvmpipe software Vulkan on a two-vCPU runner; it is diagnostic evidence about the CI software-rendering path, not a target-GPU efficiency result. No power or thermal measurement was taken.

**Automated disposition:** the repeated artifact-publication failure is closed. The host/container path-check workaround is no longer needed; the artifact action itself enforces both files with `if-no-files-found: error`, and the Linux tests now run after publication. This supersedes the earlier sections that describe the exact-head run as pending.

**M1 remains ACTIVE / NOT ACCEPTED.** The remaining acceptance gates are native desktop validation of resizable window behaviour and F11 borderless fullscreen, target-GPU frame pacing and idle-resource measurements, and final maintainer visual sign-off. M2 remains NOT STARTED. The pinned RootCause CLI R16 asset remains an offline generated input; no RootCause runtime dependency has been introduced.


## M1 coastal-shallows refinement — 2026-12-27

The latest source review identified a remaining weakness in the first island scene: the sandy beach met the single deep-ocean plane at one abrupt material boundary. This was a scene-composition issue within M1's island/ocean/shoreline objective, not a request to begin dynamic weather or M2.

Implemented on main in [0585ce0](https://github.com/zharia/uews_simulation_vivarium/commit/0585ce0d2517a8e0d3f03d9748a1e3d941b57444):

- Added a dedicated 256-segment, 12-ring shallow-water shelf that follows the same angular coastline profile as the landform.
- Graded its vertex colours from lagoon turquoise at the beach to the existing deep-ocean palette at the outer edge.
- Placed the shelf four millimetres above the ocean plane to avoid coplanar overlap while preserving the existing sea datum.
- Generated the shelf once during startup. It has no per-frame CPU update, time-dependent shader, weather state or new dependency.
- Added regression tests for mesh dimensions, finite vertex data, colour progression, coastline conformity and exact world-space waterline offset.

**Scope preserved:** the observer camera, island footprint, terrain heightfield, terrain shader, ocean datum and RootCause provenance are unchanged. No weather, cloud, wind, vegetation or inhabitant system has been pulled forward from later milestones.

**Verification state:** implementation commit is 0585ce0d2517a8e0d3f03d9748a1e3d941b57444. The new tests and full Linux/Windows/MSRV/dependency/CodeQL checks must pass on this code before it is considered technically verified. A fresh 1280×720 render must be inspected against the prior candidate to determine whether the shallow shelf improves the coast or creates an artificial halo. No visual acceptance is claimed from source inspection alone. See [M1 coastal-shallows review](reviews/m1-coastal-shallows.md).

**M1 disposition:** ACTIVE / NOT ACCEPTED. This is a candidate shoreline refinement, not a milestone completion. Native desktop window/F11 validation, target-GPU performance observations and final visual sign-off remain open. M2 remains NOT STARTED.


## Automated review corrections — 2026-12-27

The first candidate run identified two source-quality issues before rendering:

- CI [52171272766](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52171272766) stopped at rustfmt. The formatter corrections were applied in [c75e2ef](https://github.com/zharia/uews_simulation_vivarium/commit/c75e2ef6331f62996ce07e55db830b07b72a6e6b); the corrected run passed formatting, provenance validation, action-pin checks and smoke-script validation.
- Windows compilation then passed, but Clippy identified an unnecessary index-expression parenthesis and a range loop indexing the position array. Both were corrected without suppressing lints in [24833a6](https://github.com/zharia/uews_simulation_vivarium/commit/24833a624e323e9ee3268109f20716c486bafc74).

The next exact-head CI [52171637354](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52171637354) and CodeQL [52171637375](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52171637375) are queued on the corrected source. The preceding c75e2ef run is not acceptance evidence because Windows Clippy failed and Linux compilation/capture had not completed. The coastal-shallows candidate remains unverified and unreviewed until the corrected run produces its render artifact.


## M1 coastal-shallows engineering hardening — 27 December 2026

The coastline-conforming shallow-water annulus has received a second engineering review. The shelf's outer vertex-colour endpoint already matches the open-ocean base colour, but its material response differed. The shelf now uses the same perceptual roughness and metallic values as the ocean, reducing the risk of a specular discontinuity at the outer boundary. This is a source-level correction; visual success is not presumed.

Regression coverage now checks the shelf's expected indexed topology, index bounds, finite upward normals and representative triangle winding in addition to the existing coastline-conformity, waterline-offset and colour-gradient assertions. This protects the annular mesh against malformed or back-facing geometry.

Hardening commit: [bee9db6](https://github.com/zharia/uews_simulation_vivarium/commit/bee9db67c692cb16298947228631524bfed3aecc). Review dossier: [M1 coastal-shallows](reviews/m1-coastal-shallows.md).

**Verification gate:** the prior CI run was executing against the pre-hardening source and is not evidence for this new head. Exact-head formatting, Linux/Windows compilation and lint, Linux/Windows tests, MSRV, dependency policy, CodeQL, rendered capture and runtime observation must be confirmed. Do not accept M1 or start M2 until the render is visually examined and the native desktop and target-GPU gates are closed.


### Coastal shelf resource estimate

The static annulus contains 3,328 vertices, 6,144 triangles and 18,432 32-bit indices. Its raw position, normal, colour and index payload is approximately 206,848 bytes (202 KiB), excluding engine/allocator/driver overhead. It is generated once and has no per-frame CPU update. This is a bounded geometry estimate, not a GPU-memory or frame-time measurement. Full derivation and caveats are in the [coastal-shallows dossier](reviews/m1-coastal-shallows.md).


## Consolidated M1 candidate review — 27 December 2026

A self-contained engineering review brief is now available at [M1 Candidate Review Brief](reviews/m1-candidate-review-2026-12-27.md). It consolidates the current source candidate, visual/design invariants, coastal annulus geometry, resource estimate, rendering construction, regression coverage, exact-head CI/security evidence and remaining M1 acceptance gates. It supersedes earlier fragmented candidate notes as the recommended review entry point, while this roadmap remains authoritative for milestone order and status.

Current candidate: `cbcdca8d1dfdc78c678103cde706c7a1760d6309`. Cross-platform quality checks and both CodeQL analyses have passed. The exact-head Linux render/runtime evidence step is still running; the PNG/JSON artifact and Linux all-target tests remain unconfirmed. M1 is ACTIVE / NOT ACCEPTED. Do not start M2.


### M1 water-treatment compliance gate

The current static coastal annulus is a first geometric treatment, not a complete water material. The canonical [Visual Style Guide](style/visual-style-guide.md) requires shallow-water presentation to suggest transparent colour layering, visible substrate influence and gentle value transitions; the water system also calls for broad, slow wave structure where visible. The current candidate supplies coastline conformity and a static colour ramp only. It does not yet implement transparent/substrate-aware shading or water motion.

This gap is explicitly part of M1 visual review. The exact-head render must be inspected at the intended viewing distance. If the annulus reads as an opaque turquoise plate or hard ring, revise the material/shoreline treatment before acceptance. Do not introduce a fluid solver: the target is a convincing low-overhead illustrative approximation. See the [M1 Candidate Review Brief](reviews/m1-candidate-review-2026-12-27.md).

## M1 evidence close-out and corrected coastal candidate — 28 December 2026

The previous candidate `cbcdca8d1dfdc78c678103cde706c7a1760d6309` passed the full automated evidence path: Linux Bevy build/startup, 1280×720 scene capture, 60-second unattended runtime observation (12 samples), second-frame check, clean shutdown, PNG + runtime JSON publication, and Linux all-target tests (19 application + 2 core). Windows compilation/Clippy/tests, Rust 1.97.1 MSRV, dependency policy and both CodeQL analyses passed. See [CI 52174417229](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52174417229), [CodeQL 52174417331](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52174417331), and [artifact 18003870254](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52174417229/artifacts/18003870254). The Linux render ran on Mesa llvmpipe; no target-GPU performance claim follows from it.

The source audit then corrected the shelf's colour interpolation to convert authored sRGB endpoints before linear-light blending, and strengthened topology tests to validate every triangle, all finite position/colour values and every angular seam. Implementation: [0a1322e](https://github.com/zharia/uews_simulation_vivarium/commit/0a1322e64ee31ed0561c2fc318a78ff1db623b7c). Exact-head CI [52179422996](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52179422996) and CodeQL [52179422989](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52179422989) are running. The earlier render artifact is evidence for the prior candidate only; the corrected source requires a fresh image and telemetry artifact.

**M1 remains ACTIVE / NOT ACCEPTED.** The opaque static shelf still requires visual evaluation and likely material refinement to meet the shallow-water art direction. Native desktop resize/F11 checks, target-GPU frame pacing and idle-resource measurements, and maintainer visual acceptance remain outstanding. M2 remains NOT STARTED.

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

### M1 translucent shallow-water candidate — 28 December 2026

The last fully evidenced source candidate is [4340ff1](https://github.com/zharia/uews_simulation_vivarium/commit/4340ff1569acfc862ebacc7c977295e7c23e2027). Exact-head [CI 52180010127](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52180010127) and [CodeQL 52180010151](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52180010151) passed. The run published [artifact 18003199653](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52180010127/artifacts/18003199653) with the 1280×720 PNG and runtime JSON; Linux tests passed 20 application + 2 core tests. The 60-second Mesa llvmpipe report recorded 276.67% average CPU relative to one logical CPU and 535,396 KiB maximum RSS on a two-vCPU CI runner. These values are diagnostic software-renderer measurements only.

A bounded material refinement is now committed: [81937a8](https://github.com/zharia/uews_simulation_vivarium/commit/81937a823cdc0c6b5bba46b46d253a3afdb33041) adds a dedicated shallow-water extension and monotonic 0.58-to-0.30 shore/offshore opacity; [c9e5c9a](https://github.com/zharia/uews_simulation_vivarium/commit/c9e5c9aec28d90962d2c089cb44450ceb5d8db04) adds two broad, low-frequency fragment-shader wave fields; [bf02d1e](https://github.com/zharia/uews_simulation_vivarium/commit/bf02d1e38f00918eb8a3aaf9f6a52128fa69374b) corrects rustfmt. The shelf mesh remains static. The only per-frame CPU-side water work is updating one elapsed-time material uniform; the broad wave pattern is evaluated on the GPU. No dependency, fluid solver or additional geometry was added. An opacity regression checks the shore/offshore endpoints, monotonic gradient and midpoint.

The first exact-head CI [52183753732](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52183753732) stopped at rustfmt. The formatter output was applied without behavioural changes. Replacement [CI 52183853012](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52183853012) and [CodeQL 52183853061](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52183853061) are pending against `bf02d1e`. The new water treatment is not accepted until the exact-head render is available and visually inspected. M1 remains ACTIVE / NOT ACCEPTED; M2 remains NOT STARTED.

### Material-uniform mutability correction — 28 December 2026

The first replacement CI reached the MSRV compile and exposed a Rust mutability error in the time-uniform update: the material asset returned by `Assets::get_mut` must be bound as mutable before changing its extension field. Corrected directly in [e84d242](https://github.com/zharia/uews_simulation_vivarium/commit/e84d2420bb366316e959081edb8713a972e8d993). This is a compile correction; no shader, material response or geometry values changed.

The prior `bf02d1e` CI [52183853012](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52183853012) is not a pass: its MSRV check failed on this error. Current exact-head [CI 52184008195](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195) and [CodeQL 52184008134](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008134) are queued against `e84d242`. No render or visual acceptance is claimed until those gates and the fresh capture complete.


## Current exact-head verification — 28 December 2026

The active source is [e84d2420bb366316e959081edb8713a972e8d993](https://github.com/zharia/uews_simulation_vivarium/commit/e84d2420bb366316e959081edb8713a972e8d993). Exact-head [CI 52184008195](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195) has passed Windows compile/Clippy/tests, Rust 1.97.1 MSRV and dependency policy. Linux workspace compilation and Clippy have also passed. The Linux render/smoke step remains in progress; evidence upload and Linux all-target tests are pending. No artifact is yet published. Exact-head [CodeQL 52184008134](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008134) has passed Actions analysis; Rust analysis is still running. Do not treat the previous 4340ff1 PNG as evidence for the translucent-water shader. M1 remains ACTIVE / NOT ACCEPTED; M2 remains NOT STARTED.



## Superseding verification result — 28 December 2026

This section supersedes the earlier pending/in-progress status above. The exact source candidate [e84d2420bb366316e959081edb8713a972e8d993](https://github.com/zharia/uews_simulation_vivarium/commit/e84d2420bb366316e959081edb8713a972e8d993) is now fully green:

- [CI run 52184008195](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195): all jobs passed, including Windows quality, Rust 1.97.1 MSRV, dependency policy, Linux compile/Clippy, rendered-scene smoke/capture, mandatory artifact upload and Linux tests.
- [CodeQL run 52184008134](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008134): Rust and GitHub Actions analyses both passed.
- Linux test results: **21 application tests passed; 2 core tests passed; zero failures**. This includes coastal mesh topology, linear-light palette, shoreline tracking, outward opacity fade and presentation-mode transition coverage.
- Fresh candidate artifact: [vivarium-m1-render, artifact 18005578584](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195). It contains the 1280×720 PNG capture and runtime JSON; artifact SHA-256: 768fa5d444472e30499ba09eeb0675dbfea45637f0381293fb18d3cf2779c947. GitHub expiry is 3 January 2027; retain a local copy if needed.
- The capture harness verified a full-scene frame (sky, ocean, sand and vegetation), then a second non-blank 1280×720 frame after the 60-second observation. Runtime telemetry: 12 samples over 60.0 seconds; average CPU **276.95% of one logical CPU**; maximum RSS **515,604 KiB**.
- **Interpretation limit:** these resource figures are from Mesa llvmpipe software Vulkan on a GitHub-hosted Linux runner. They are diagnostic software-renderer measurements, not target-GPU performance, power or frame-pacing claims.

The new translucent-water render now exists as a CI-produced candidate. The capture's automated checks establish that the application rendered the expected broad scene components; they do not establish aesthetic quality, correct transparency perception, absence of visual artefacts, or compliance with the approved water art direction. The PNG has not yet received human visual inspection. M1 therefore remains **ACTIVE / NOT ACCEPTED**. Outstanding acceptance work is actual image inspection, native desktop resizable-window/F11 validation, and target-GPU frame-pacing/idle-resource observations. M2 remains **NOT STARTED**.


## M1 current baseline and remaining acceptance gates — 28 December 2026

The exact-head candidate `e84d2420bb366316e959081edb8713a972e8d993` passed CI 52184008195 and CodeQL 52184008134. CI passed Linux/Windows quality, Rust 1.97.1 MSRV, dependency policy, the rendered-scene smoke test, 60-second observation, two-file artifact publication and Linux tests (21 application + 2 core). The fresh artifact 18005578584 contains a 1280×720 PNG and runtime JSON. Its llvmpipe CPU/RSS figures are software-renderer diagnostics only, not target-GPU evidence. The current translucent-water render has not yet received human visual inspection. M1 remains ACTIVE / NOT ACCEPTED; native desktop resize/F11 validation, target-GPU frame pacing/idle-resource observations and maintainer visual sign-off remain open. M2 remains NOT STARTED. The consolidated [M1 Candidate Engineering Review](reviews/m1-candidate-review-2026-12-27.md) is the authoritative technical review for this candidate and supersedes stale candidate-status statements in earlier chronological entries.


## M1 current candidate — wave phase continuity refinement — 28 December 2026

The coastal shader now receives two independently wrapped wave phases rather than a shared elapsed-time value reset at 4,096 seconds. This prevents the simultaneous phase discontinuity at that arbitrary reset while preserving the existing spatial fields and ±3.5% luminance modulation. The implementation adds one small phase calculation and regression coverage; it does not alter the mesh, camera, composition, shoreline or material response. The first exact-head CI attempt stopped at rustfmt; formatting was corrected in `4c308807d25505852ee5c9e6763c653f286c5992`. Replacement [CI 52191916560](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52191916560) and [CodeQL 52191916491](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52191916491) are in progress. The preceding `e84d242` candidate remains the last fully verified source. M1 remains ACTIVE / NOT ACCEPTED; M2 remains NOT STARTED.



## Current candidate — long-uptime wave precision — 28 December 2026

Source head: `0851910c4faa0803ecb583df45a6db5faefb3872`.

The wave animation now performs phase reduction using double-precision elapsed time before passing bounded values to the GPU shader. This improves numerical stability over long application uptimes. The regression test includes a one-billion-second elapsed-time input and continuity checks at each independent phase boundary. No terrain, water geometry, shader spatial field, camera or composition change is included.

Exact-head [CI 52192700003](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192700003) and [CodeQL 52192700016](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192700016) were pending at documentation time. The earlier `e84d242` render remains the last fully verified visual baseline; it is not an exact-head artifact for this update. M1 remains ACTIVE / NOT ACCEPTED. M2 remains NOT STARTED.


## Candidate verification update — 28 December 2026

Source head `7f6c61628cc16fa68958fcc6df8f6652ee37172e` hardens long-uptime wave-phase tests: a one-millisecond increment at (10^9) seconds must change both phases, and each wrap test now asserts the correct side of the phase seam. Exact-head CI [52192943212](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943212) is queued; CodeQL [52192943230](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943230) is pending. No pass or render is claimed. M1 remains ACTIVE / NOT ACCEPTED.


## Current M1 execution checkpoint — 28 December 2026

The current source candidate is [7f6c616](https://github.com/zharia/uews_simulation_vivarium/commit/7f6c61628cc16fa68958fcc6df8f6652ee37172e). Exact-head CI [52192943212](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943212) has passed Windows quality, MSRV and dependency policy. Linux provenance, formatting, action-pin and smoke-script checks have passed; Linux compilation remains in progress. Linux Clippy, render/runtime capture, evidence upload and Linux tests are pending. CodeQL [52192943230](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943230) has passed Actions analysis; Rust analysis remains in progress. No fresh render is available for this source candidate. The prior e84d242 render remains historical baseline only. M1 remains ACTIVE / NOT ACCEPTED; M2 remains NOT STARTED. The [M1 execution status](reviews/m1-execution-status-2026-12-28.md) and [M1 Evaluation Pack](reviews/m1-evaluation-pack.md) hold the current evidence ledger.


## M1 execution checkpoint — 28 December 2026, 00:29 UTC

The current source candidate is [7f6c616](https://github.com/zharia/uews_simulation_vivarium/commit/7f6c61628cc16fa68958fcc6df8f6652ee37172e). Exact-head [CodeQL 52192943230](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943230) passed both Rust and GitHub Actions analysis. [CI 52192943212](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943212) has passed Windows compile/Clippy/tests, Rust 1.97.1 MSRV, dependency policy, Linux provenance/formatting/action-pin/smoke-script checks, Linux workspace compilation and Clippy. The Linux build/smoke/render-capture step remains in its configured 35-minute bound; artifact upload and Linux all-target tests are pending. No exact-head render artifact exists yet. M1 remains ACTIVE / NOT ACCEPTED; M2 remains NOT STARTED. See the [M1 execution status](reviews/m1-execution-status-2026-12-28.md) and [M1 Evaluation Pack](reviews/m1-evaluation-pack.md).


## M1 status — exact-head CI complete, visual review outstanding

As of 28 December 2026, source candidate [7f6c616](https://github.com/zharia/uews_simulation_vivarium/commit/7f6c61628cc16fa68958fcc6df8f6652ee37172e) has passed [CI 52192943212](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943212) and [CodeQL 52192943230](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943230). CI includes Linux and Windows quality, MSRV, dependency policy, a 60-second Linux runtime smoke, fresh 1280×720 capture, artifact upload and all-target tests. CodeQL passed Rust and GitHub Actions analyses.

The exact-head artifact is [vivarium-m1-render / 18009198241](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943212). Runtime telemetry records 60.001 seconds, 12 samples, 274.361% average CPU relative to one logical CPU and 519,036 KiB maximum RSS, on Mesa llvmpipe software Vulkan. Do not treat these as physical-GPU performance or power results.

**Next M1 work is review, not feature expansion:** independently score the fresh render against the M1 visual matrix; then complete native desktop resize/F11 and target-GPU frame-time/resource checks. M1 remains ACTIVE / NOT ACCEPTED until explicit sign-off. M2 remains NOT STARTED. See [M1 Candidate Evidence Report](reviews/m1-candidate-evidence-2026-12-28.md), [M1 Evaluation Pack](reviews/m1-evaluation-pack.md) and [execution status](reviews/m1-execution-status-2026-12-28.md).


## M2 implementation record — deterministic weather, hydrology and coupled environmental response — 28 December 2026

**This record supersedes older chronological statements in this file that say M2 has not started.** M1 is DONE; M2 is ACTIVE.

### Implemented on `main`

- `6cfd3de` and `29cb45e`: introduced an engine-independent, seeded tropical environment model in `vivarium-core`. It evolves temperature, humidity, cloud fraction, wind, convective instability, localised showers and a 4×4 hydrology field. Hydrology records soil moisture, surface water and cumulative runoff. Rainfall is spatially sampled; infiltration, drying and runoff create consequences that persist after a shower passes.
- `a07ad62` and `e572eae`: registered the environment as authoritative Bevy resource state. The fixed simulation schedule advances weather once per completed logical world minute, using the world clock's solar position and deterministic random stream. It does not depend on render-frame cadence.
- `0439fac`: corrected the Rust formatting failure reported by the first integrated-head Linux quality job. The earlier CI attempt was cancelled by subsequent pushes; it is not verification.
- `88058e9`, `7681f79`, `560fd60`: connected the live weather state to both the open-ocean plane and coastal shelf through one shared water material. The shader now biases broad wave directions and amplitude using wind speed, and modulates the surface response using cloud and rainfall. The material receives bounded wind/cloud/rain uniforms each render update.
- `a2eff73`: connected cloud cover and rainfall to scene illumination. Increasing cloud and rain attenuate direct sunlight; cloud cover increases diffuse ambient fill. Regression tests cover monotonic response and bounded outputs.

### Verification added

- Core tests cover deterministic seeded histories, long-run bounded state, localised rainfall, persistent soil wetting, runoff generation, post-rain drying, finite/bounded rainfall sampling, and transitions through unsettled, wet, dry-spell and trade-wind regimes.
- Application tests cover weather-uniform packing/clamping, cloud/rain lighting response, per-minute solar phase during catch-up, and long-uptime wave-phase continuity.
- No camera, terrain, shoreline, ocean datum, shelf geometry, RootCause asset, or fixed observer composition was changed.
- No image capture or visual-review task is part of this M2 implementation checkpoint.

### Exact-head verification state

The formatting-only correction was committed at `0439fac`; its CI/CodeQL run was superseded by subsequent direct-to-main commits and cancelled. The first exact-head CI for `4b271585ccabb1baca1e48b25a065fd8e2c47df4` stopped at rustfmt. The reported differences were confined to line wrapping/import order in the new application systems and a trailing blank line in the core test module; both were corrected without behavioural changes in `cfb1ac4` and `2104197`. The current source head is `2104197a38f52069f128bfb4d47b293a43f13176`; its replacement CI and CodeQL must complete before the implementation is called verified. No passing CI, shader validation, runtime behaviour, or target-GPU performance is claimed yet.

### Remaining M2 work

1. Complete exact-head formatting, compile, Clippy, unit-test, MSRV, dependency-policy and CodeQL gates; resolve any failures before further feature work.
2. Validate the shader/material binding on the supported Bevy/WGPU path and run an unattended runtime observation. Existing CI render checks are useful for startup/frame continuity, not proof of weather quality.
3. Add representative weather-transition and causal tests beyond bounded-state checks: fair-to-unsettled-to-wet evolution, shower passage across cells, and recovery under drying conditions.
4. Measure the environmental update cost and confirm it remains bounded under long unattended operation.
5. Only after those gates, assess whether rain/cloud presentation needs additional runtime effects. Do not add visual embellishments without a demonstrated gap in the approved style.

**M2 remains ACTIVE.** The environmental model now has causal hydrology and drives water and lighting; it is not yet a completed, accepted vertical slice.



## M2 renderer overhaul verification — 29 December 2026

The prior fair/overcast/rain/storm captures were rejected by visual review. They demonstrated state differences but not professional cloud morphology or a convincing thunderstorm. The renderer was changed directly on `main`:

- [`febcdc6`](https://github.com/zharia/uews_simulation_vivarium/commit/febcdc62848def9859175caf87ce6bd5dd2c6fc5): continuous interpolated 3-D value noise, domain warping, broad/billow/fine cloud detail, revised volumetric extinction and lighting, and a 64-step raymarch.
- [`53333b3`](https://github.com/zharia/uews_simulation_vivarium/commit/53333b372ffa613df0dc186033745b13240e6cc0): replaced the trigonometric hash with an arithmetic hash to reduce per-sample shader cost.

Exact-source CI [52413167136](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52413167136) has passed Linux formatting, action-pin and runtime-script validation, compilation, Clippy, Windows compile/Clippy/tests, Rust 1.97.1 MSRV and dependency policy. The Linux job is currently at the actual Bevy/Mesa application smoke capture; the four weather-state captures, Linux test suite and performance artifact are downstream and not yet complete. CodeQL [52413165729](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52413165729) is still running. No shader-runtime or visual pass is claimed until those steps complete.

The current CI renderer is Mesa llvmpipe software Vulkan. It validates shader compilation/runtime compatibility and provides reproducible captures, but it cannot establish physical target-GPU frame pacing, GPU cost or power. M2 therefore remains ACTIVE. A human visual review of the new four-state captures is still mandatory; image-difference checks only establish that states differ, not that they look good.

Outstanding acceptance work remains:
1. Inspect new fair/overcast/rain/storm captures and refine cloud morphology/lighting until they meet the Visual Style Guide.
2. Add deterministic lightning and delayed thunder with bounded, replayable event lifecycles and tests.
3. Add humidity/temperature-driven mist and scene-conditioned rainbow activation/expiry, with lifecycle tests.
4. Complete normal-speed and accelerated unattended weather sequences across calm, trade-wind, overcast, shower, heavy rain, thunderstorm and clearing.
5. Profile physical target hardware for frame pacing, GPU cost, memory and idle/active power; CI software-renderer figures are not substitutes.
6. Preserve the reduced warm-cloud model limitations: no ice phase, pressure projection, resolved turbulence, drop-size distribution or external meteorological calibration.

M3 remains PENDING. No milestone acceptance is inferred from the shader commits or software-renderer CI alone.


### Shader-cost correction — 29 December 2026

The first post-overhaul CI reached the Bevy/Mesa scene-capture step after Linux formatting, compilation and Clippy, Windows compile/Clippy/tests, MSRV and dependency policy passed. Its software-renderer capture did not complete within the observation window available at review. The initial three-octave noise implementation performed 48 hash evaluations per ray sample, in addition to density-gradient texture reads; this was unnecessarily expensive for the required llvmpipe validation path.

Reduced the cloud-detail field to a three-component arithmetic warp plus two interpolated 3-D noise octaves, and restored the raymarch to 48 steps. This retains broad and billow-scale density erosion while materially reducing per-ray work. Committed as [`4a107e1`](https://github.com/zharia/uews_simulation_vivarium/commit/4a107e14cb7fcb1fa26feaa3b06c576a6f828213). The prior CI [52413167136](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52413167136) is superseded by this source change; exact-head runtime captures and visual inspection are required again. No visual acceptance is claimed.

## M2 compile-gate correction — 28 December 2026

Exact-head CI [52202614377](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52202614377) completed with failures on Windows, Linux and Rust 1.97.1. Formatting and dependency-policy checks passed; CodeQL [52202614345](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52202614345) passed. The compile failure was isolated to the application test module: the weather-lighting regression test called the module-private `weather_light_response` helper without importing it, and used `Vec2` without bringing that Bevy type into the test prelude. The production helper and runtime call site were present; this was a test-scope import defect, not a weather-model or shader error.

Corrected directly on `main` in [99ec035](https://github.com/zharia/uews_simulation_vivarium/commit/99ec03541d43984635acf47206620204cab78940) by importing `weather_light_response` and `Vec2` into the test module. This is a narrow compile correction; no runtime behaviour, simulation parameters, terrain, camera, water geometry or shader logic changed. Exact-head CI and CodeQL for `99ec035` are now the required gates. M2 remains ACTIVE and unverified pending those results.


The replacement CI for `99ec035` then passed compilation but exposed a Clippy-denied `unusual_byte_groupings` lint in the deterministic weather-test seed literal. The same lint reproduced on Linux and Windows; MSRV and dependency policy passed, and CodeQL passed. Normalised the literal to `0x0057_4541_5448_4552` in [59e6bad](https://github.com/zharia/uews_simulation_vivarium/commit/59e6bad8cfc8fa59b62ad74eeaf4401fcca1cb90). This preserves the numeric seed exactly; it changes only digit grouping. Exact-head CI and CodeQL for `59e6bad` remain outstanding.


## M2 three-dimensional cloud dynamics — 28 December 2026

- Added `vivarium_core::cloud::CloudDomain`, an engine-independent 3-D warm-cloud model with temperature, vapour, liquid condensate, velocity and precipitation state.
- Implemented semi-Lagrangian transport, saturation mixing ratio, condensation/evaporation, latent heating, buoyancy and bulk warm-rain autoconversion.
- Added six model tests covering thermodynamic ordering, condensation, evaporation, precipitation conversion, buoyancy/wind and bounded long-run state.
- Integrated the model into Bevy's authoritative fixed-time progression. Each logical weather minute advances six 10-second cloud steps; render frame rate does not advance cloud state.
- This is a reduced warm-cloud model. Ice microphysics, pressure projection, resolved turbulence and drop-size distributions are not implemented. The raymarched volume now consumes the 3-D liquid-water field, and bounded terminal-velocity fallout reaches surface hydrology. Exact-head shader/runtime validation and actual weather-state captures remain outstanding; no visual acceptance is claimed.
- Commits: `89fb347` (model), `ea66fbf` (public module), `3574b3d` (fixed-time integration). Exact-head CI: [52278389937](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52278389937); CodeQL: [52278390019](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52278390019).

## M2 shader and fixed-step test corrections — 28 December 2026

Exact-head CI [52208783571](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52208783571) completed and exposed two independent defects that were not caught by compilation alone. The Linux runtime capture rejected a WGSL compound assignment to the rgb swizzle; the shader now computes the scalar light response and assigns a complete vec4, preserving alpha. Windows all-target tests exposed a clock-test unit error: Duration::from_millis(15_625) represented 15.625 seconds, not 15.625 milliseconds. The test now uses Duration::from_micros(15_625), matching its intended 64 fixed steps × 15.625 ms × 60 time scale = 60 logical seconds. These are correctness fixes, not visual redesigns. CodeQL [52208783588](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52208783588) passed both Rust and Actions analysis. Replacement exact-head CI is required before M2 can be called verified.


## M2 verification and cloud-shadow integration — 28 December 2026

**Exact source head:** `2547f914f6e3a813f7593355ea5cba1223e66282`.

- Spatial wind is now consumed by the rain renderer per particle. Each particle samples the shared local wind field at its island coordinate; local wind controls streak shear and fall direction. The application regression `rain_streak_wind_uses_local_coastal_exposure` checks that exposed coastal rain responds more strongly than sheltered interior rain.
- Projected cloud shadows are integrated into the terrain material. The 3-D condensate field is vertically integrated, softened with a separable 3×3 tent filter and uploaded as a 2-D shadow texture. Solar direction displaces the projection; the terrain shader applies bounded attenuation. The texture updates when the cloud solver advances. Application tests cover non-empty/localised shadow output and deterministic texture sizing.
- Exact-head CI [52356596480](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52356596480) passed all jobs: Linux quality/runtime, Windows quality, Rust 1.97.1 MSRV and dependency policy. CodeQL [52356596423](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52356596423) passed. This includes the cloud-shadow integration and its Clippy/format/test corrections.
- Fresh Bevy weather captures for fair, overcast, rain and storm were retained in [artifact 18077271892](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52356596480/artifacts/18077271892). All four frames are 1280×720 and non-blank; the four regimes are visually distinct. Direct inspection confirms the island and ocean composition remains intact and rainfall intensity increases from rain to storm. The cloud field is now perceptible, but the fair/overcast formations remain too sparse and soft to count as final visual acceptance. Cloud morphology remains an open M2 quality task; do not describe these captures as final art approval.
- Release-mode benchmark artifact [18075459622](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52356596480/artifacts/18075459622) records the 24×12×24 cloud solver at 360 ten-second steps: 117.139 ms, 3,073.281 steps/s and 21.24 million cell updates/s. The 16-cell hydrology benchmark ran 10,000 minutes in 1.598 ms (6.256 million minutes/s). These are CI-host CPU measurements, not target-GPU renderer measurements.

### Remaining M2 acceptance

1. Improve cloud formation morphology and spatial continuity without changing the fixed island/camera composition; inspect new captures.
2. Implement deterministic thunderstorm lightning and delayed thunder, plus humidity-driven mist and conditional rainbows where the existing scene supports them; test event start, delay, duration, expiry and replay.
3. Complete an unattended normal-speed observation and accelerated deterministic sequence covering fair, trade-wind, overcast, shower, heavy rain, thunderstorm and clearing, including calm intervals.
4. Measure renderer frame pacing, GPU volume cost, memory and idle/active power on supported physical target hardware. llvmpipe results are not substitutes.
5. Keep reduced-model limitations explicit: no ice phase, pressure projection, resolved turbulence, drop-size distribution or external meteorological calibration.

**Disposition:** M2 remains ACTIVE. The source-level wind, rain, cloud volume, cloud-shadow and hydrology paths now pass exact-head CI/CodeQL. Visual refinement, event presentation and physical-hardware profiling remain outstanding.


## M2 cloud morphology refinement — 28 December 2026

The first morphology increment is committed directly to `main` as [82f9e6a](https://github.com/zharia/uews_simulation_vivarium/commit/82f9e6ac5682b5c0f3756458062c0d640e4d4d2d).

- Replaced the two-plume initial cloud seed with three spatially separated boundary-layer cumulus cells and one elevated turret in `crates/vivarium-core/src/cloud.rs`.
- The new formations are deterministic Gaussian condensate/updraft initial conditions. They remain initial conditions only: semi-Lagrangian transport, saturation adjustment, buoyancy and precipitation remain authoritative for subsequent cloud evolution.
- Added `initial_boundary_layer_contains_three_separated_cumulus_cells`, which measures condensate by horizontal column and requires three spatially separated lower-layer peaks. The existing lower/elevated formation test remains in place.
- This is a solver-field morphology correction, not a decorative renderer overlay. No island, camera, weather state, shader or dependency was changed.
- Exact-head CI [52388053974](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52388053974) and CodeQL [52388053960](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52388053960) were queued against this commit at the time of this record. No test, compile, visual or security pass is claimed yet.
- A fresh render artifact must be inspected before the morphology gate can be accepted. The test proves separated initial condensate formations, not that the final rendered cloud appearance is aesthetically accepted.

**Disposition:** morphology refinement is in progress; M2 remains ACTIVE and M3 remains PENDING. The next task is exact-head verification and fresh-capture inspection, followed by any narrowly evidenced correction.


### Exact-head formatting correction — 28 December 2026

CI [52388053974](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52388053974) correctly stopped at the Rust formatting gate. The failure was limited to rustfmt's preferred line wrapping in the new condensate-column test; no compile, Clippy or test result was produced by that run. Applied the formatter's exact layout without behavioural changes in [b756938](https://github.com/zharia/uews_simulation_vivarium/commit/b7569385d4a6cd18e00574e241877c14a4bb9584). Replacement exact-head CI [52388194218](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52388194218) and CodeQL [52388194070](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52388194070) are pending against `b756938`. The earlier 82f9e6a verification is superseded; no exact-head pass or visual acceptance is claimed.


## M2 shader runtime failure and correction — 29 December 2026

- Exact-head CI [52414003380](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52414003380) compiled the Linux workspace and passed Clippy, Windows compile/Clippy/tests, Rust 1.97.1 MSRV, dependency policy and the script/format checks. The Linux Bevy launch then rejected the cloud shader at runtime; the four-state capture, Linux tests and benchmark were correctly skipped. The failure was not a timeout: WESL reported an unexpected `fragment` identifier at `assets/shaders/cloud_volume.wesl:58`.
- Root cause: `cloud_detail()` lacked its closing `}` after its return expression. The `@fragment` entry point was consequently parsed as if it were nested inside that function. Rust compilation cannot validate this runtime WESL parse path.
- Corrected directly on `main` in [327a854](https://github.com/zharia/uews_simulation_vivarium/commit/327a85498409fc5a350b4787040d9efa054902c0) by closing `cloud_detail()` before the fragment entry point. No density, lighting, sampling or raymarch behaviour was changed.
- CodeQL [52414003387](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52414003387) passed both Rust and GitHub Actions analyses on the preceding shader source. This does not validate the corrective commit.
- **Exact-head revalidation:** push-triggered CI [52417524235](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52417524235) and CodeQL [52417524554](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52417524554) have now started on `327a854`. At the last poll, MSRV and dependency policy passed; Linux compilation, Windows quality and both CodeQL analyses were still running. Runtime shader validation, fresh captures, Linux tests and the benchmark remain unverified. The preceding failed run is not validation of this correction.

**Current disposition:** M2 ACTIVE / NOT ACCEPTED. The next mandatory gate is an exact-head Linux Bevy launch and shader/pipeline capture on `327a854`, followed by inspection of fresh weather captures, Linux tests and benchmark. Lightning/thunder, mist/rainbows, unattended sequence evidence and physical target-hardware profiling remain outstanding. No M3 work is authorised.


### Latest M2 source correction — 29 December 2026

CI [52423667246](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52423667246) exposed a Windows test failure in the lower-cumulus vertical-body assertion; Linux compile/Clippy and Windows compile/Clippy had passed. The source correction [9e55fbd](https://github.com/zharia/uews_simulation_vivarium/commit/9e55fbd6aaa5fa989b658dec558dd24fe453058a) broadens the lower condensate envelope (sigma 2.35 → 3.2 grid layers) to retain adjacent-layer body. This is not yet verified. The new exact-head CI/CodeQL and its render artefacts must be inspected before the morphology gate can close.

**M2 remains ACTIVE / NOT ACCEPTED.** Remaining gates: professional cloud morphology, lightning with distance-delayed thunder, humidity/temperature-driven mist, conditional rainbows, deterministic normal-speed and accelerated sequences, and physical target-hardware GPU/frame-pacing/memory/power measurements. Hosted llvmpipe data is not target-hardware evidence.


### 29 December 2026 — atmospheric effects and visual review

The 9e55fbd exact-head Linux/Windows CI, MSRV, dependency policy and CodeQL passed. Its four rendered captures were reviewed: cloud volumes remain cropped at the top of the observer frame and visually too rounded/isolated; do not accept the cloud morphology gate.

The new deterministic atmospheric-effects model and fixed-world-time wiring are recorded in the [M2 execution review](reviews/m2-execution-status-2026-12-28.md). It models seeded lightning, distance-delayed thunder, mist and rainbow conditions, and connects flash intensity to the cloud shader. Thunder audio and visible mist/rainbow renderers remain outstanding. A lowered cloud-volume placement is now committed but awaits fresh exact-head render evidence. Long unattended/accelerated application sequences and physical target-hardware profiling remain open. M2 is still ACTIVE / NOT ACCEPTED.


### Atmospheric renderer completion checkpoint — 29 December 2026

The renderer now contains humidity-driven mist haze and a conditional rainbow arc, alongside the cloud-shader lightning flash response. Geometry tests cover both new meshes. Latest exact-head CI/CodeQL for [ffdc4be](https://github.com/zharia/uews_simulation_vivarium/commit/ffdc4be3b7c3693d226b6a5c3aa0d7597c1f67d5) are pending; the immediately preceding run exposed and led to correction of a test-only missing mesh import. Do not mark these features accepted until exact-head CI passes and captures are reviewed. Thunder audio, long unattended/accelerated sequences and physical target-hardware profiling remain open. Cloud morphology also remains unaccepted pending fresh captures.


### Latest deterministic-effects regression correction — 29 December 2026

Humidity-driven mist response and thunder-distance regression logic were corrected after Windows tests exposed defects. The obsolete humidity intermediate was removed to satisfy warnings-as-errors. Candidate [4699658](https://github.com/zharia/uews_simulation_vivarium/commit/469965824122f47dd298d0cc694fb89d0aef63c0) passes Windows compile, Clippy and tests (35 app / 39 core), MSRV 1.97.1 and dependency policy. Linux quality/render capture and Rust CodeQL remain in progress. Do not accept cloud morphology or M2 until fresh captures are inspected and all gates pass.


### Exact-head weather visual review and corrective pass — 29 December 2026

The exact-head Linux/Windows CI, MSRV, dependency policy and Rust/GitHub Actions CodeQL passed on [4699658](https://github.com/zharia/uews_simulation_vivarium/commit/469965824122f47dd298d0cc694fb89d0aef63c0). The fresh four-state images were inspected rather than accepted on automated capture success: fair and overcast clouds remain rounded, disconnected masses; rain and storm show rain streaks but the rainbow is clipped and reads as magenta edge fragments. Cloud morphology and rainbow composition both remain unaccepted.

A new correction pass is committed directly to `main`: [bd8e174](https://github.com/zharia/uews_simulation_vivarium/commit/bd8e174110858ddd9a9bb70f95835b11c2b6ac90) strengthens shader billow and boundary erosion; [c2c16c7](https://github.com/zharia/uews_simulation_vivarium/commit/c2c16c77c452d36d25e9ae813e8c9805ef750d03) rebuilds the rainbow as seven bounded spectral bands; [6c74f04](https://github.com/zharia/uews_simulation_vivarium/commit/6c74f04137071a85097febe83caf9cb582be6704) enables WAV decoding; and [fac5261](https://github.com/zharia/uews_simulation_vivarium/commit/fac5261aaef0db7e9d074519337150c565878ac8) adds deterministic synthesized thunder playback when delayed thunder becomes audible. Exact-head CI [52436896396](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52436896396) and CodeQL [52436896336](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52436896336) are in progress; do not infer success until completion and review the new capture artifact.

M2 acceptance still requires: passing exact-head CI/CodeQL and lockfile refresh; visual inspection of the new fair/overcast/rain/storm captures; an audio-capable runtime check of delayed thunder playback and one-shot lifecycle; integrated unattended/accelerated application sequences across the representative weather regimes; and physical target-hardware GPU/frame-pacing/memory/power evidence. The final item cannot be established by hosted llvmpipe and requires the target machine. M2 remains ACTIVE / NOT ACCEPTED; M3 remains PENDING.


### WAV lockfile refresh — 29 December 2026

The thunder audio implementation's test module now imports its waveform and edge-trigger helpers explicitly ([ccedddd](https://github.com/zharia/uews_simulation_vivarium/commit/cceddd0dfbe97e8a4e348e507010830c5382d377)). The workspace Bevy dependency documents its WAV feature ([3169e54](https://github.com/zharia/uews_simulation_vivarium/commit/3169e54c3d4f1a534aef5b993b9ecf8bf05d713a)). Lockfile refresh [52437407466](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52437407466) passed `cargo metadata --locked`, `cargo check --locked --workspace --all-targets` and `cargo deny --all-features check`, publishing [5d6b846](https://github.com/zharia/uews_simulation_vivarium/commit/5d6b846bacbd4bde5613de23b94ba2aab7f8a511). The next exact-head CI/CodeQL must cover the lockfile-bearing main head; the prior runs were on the immediately preceding source commit. M2 remains ACTIVE / NOT ACCEPTED.


### Exact-head CI correction and verification — 29 December 2026

The spectral rainbow regression now checks finite, bounded RGBA values and seven distinct band colours. The thunder PCM regression uses fixed-size slice chunks to satisfy current Clippy. Latest source candidate [ec3a394](https://github.com/zharia/uews_simulation_vivarium/commit/ec3a394c55cc8e769af03b8c7dbb5d2610c421a0) has passed Linux formatting, script validation, compilation, Clippy, dependency policy, MSRV 1.97.1 and CodeQL [52439192564](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52439192564). Exact-head CI [52439192577](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52439192577) is still executing Windows tests and the Linux smoke/render stage; no pass is claimed for the full matrix yet.

M2 acceptance remains open for the new weather-capture visual review, Windows test completion, full Linux test/benchmark completion, audio playback verification on an audio-capable target, integrated unattended weather-sequence evidence, and physical target-hardware GPU/frame pacing/memory/power measurements. Hosted llvmpipe is not a substitute for the target hardware.

### CI stall and M2 acceptance disposition — 29 December 2026

CodeQL [52439192564](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52439192564) passed on source candidate [ec3a394](https://github.com/zharia/uews_simulation_vivarium/commit/ec3a394c55cc8e769af03b8c7dbb5d2610c421a0). CI [52439192577](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52439192577) remains incomplete: Windows tests and Linux M1 smoke/render capture are still reported in progress, with no published weather artifact. Do not interpret the run as green. Linux formatting/compile/Clippy/script/dependency-policy, Windows compile/Clippy and MSRV 1.97.1 have passed; the remaining CI stages are unverified.

M2 acceptance still requires a completed exact-source CI run and four-state screenshot review, audio-device playback verification, an integrated unattended/accelerated application sequence covering the named weather regimes, and physical target-hardware GPU/frame-pacing/memory/power measurements. The last gate requires access to the target machine; hosted llvmpipe is not an acceptable proxy. Cloud morphology and rainbow appearance remain unaccepted. M2 remains ACTIVE / NOT ACCEPTED; M3 remains PENDING.


### Visual acceptance findings and morphology revision — 29 December 2026

Full CI [52439192577](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52439192577) passed on `ec3a394`, including Windows and Linux tests, four-state render capture, benchmarks, MSRV and dependency policy. CodeQL passed. Manual review of the four weather captures nevertheless rejected cloud morphology: the main clouds still read as detached round puffs. CI image-difference checks are not a substitute for art-direction acceptance. Runtime observations were approximately 386% of one logical CPU and 570–573 MiB RSS under llvmpipe only; no physical GPU inference is valid. The capture logs also report no audio device, so actual thunder playback remains unverified.

Candidate [a1ee81d](https://github.com/zharia/uews_simulation_vivarium/commit/a1ee81da22112a2ffb739c620105ae21f0784e49) revises the initial condensate field to use overlapping anisotropic cloud columns with unequal vertical profiles and a weak irregular base. This must be validated by a fresh CI render and manual inspection. M2 remains ACTIVE / NOT ACCEPTED until that visual gate, real-device audio playback, integrated long-duration weather validation and physical target-hardware profiling are evidenced.

### Current execution checkpoint — 29 December 2026

The source-validation candidate is [faeb7d0](https://github.com/zharia/uews_simulation_vivarium/commit/faeb7d0ebfbfe0d463cbc6a47db168669e85e163); the progress-record commits were then added to `main` as [2a19bd7](https://github.com/zharia/uews_simulation_vivarium/commit/2a19bd70105e0529454e5e80f3fb0a6fdf2f88af), [601d6c5](https://github.com/zharia/uews_simulation_vivarium/commit/601d6c53878e52fe54d3d0a9ffee475d6d2a3b91) and [96ca886](https://github.com/zharia/uews_simulation_vivarium/commit/96ca88665d12de9ba64b04a4f9748a10ade0d67f). The source includes the asymmetric cumulus-column regression, the four-simulated-hour coupled weather/cloud/hydrology regression (240 logical minutes, 1,440 cloud steps, finite-state checks and non-zero cloud fallout), and the recent precipitation assertion correction.

Windows validation on this head completed successfully: compile, Clippy, formatting, and **37 application tests plus 41 core tests**. MSRV 1.97.1 and dependency-policy jobs passed. CodeQL [52494148035](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52494148035) passed on the same head.

Exact-head CI [52494148223](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52494148223) is **not complete**. The Linux quality job has passed formatting, script validation, compilation and Clippy, but its M1 render smoke/capture step remains reported in progress. The job log endpoint is not yet available and no render/weather artifacts have been published. The run's last reported update is 09:46 UTC; this is a stalled or exceptionally long render gate, not a pass. Consequently the fresh four-state image review and Linux test/benchmark stages have not been evidenced for this head.

The implementation already contains WAV decoding and a delayed, edge-triggered thunder playback path. A headless capture without an audio device cannot prove audible playback. The coupled four-hour core regression is evidence for deterministic model coupling, but it is not a substitute for the requested application-level unattended/accelerated regime sequence. That application-level sequence still needs execution and recorded output. Physical target GPU/frame pacing/memory/power profiling also remains unverified; hosted llvmpipe is not a substitute and no target-hardware runner is available in this execution context.

**Disposition: M2 ACTIVE / NOT ACCEPTED.** No visual, audio-device or physical-hardware acceptance is claimed. The remaining evidence gates are explicitly retained rather than waived.



### Exact-head continuation checkpoint — 29 December 2026

Implementation head [8d80e4e](https://github.com/zharia/uews_simulation_vivarium/commit/8d80e4e55c9f9ff399229b5c6fe9ae86dc88c73a) is under exact-head CI [52503606273](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52503606273) and CodeQL [52503606152](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52503606152). Windows quality, MSRV 1.97.1, dependency policy and both CodeQL analyses passed. Linux formatting, action-pin/script validation, compilation and Clippy passed; its M1 smoke/render capture remains in progress. No exact-head render artifact, four-state visual evidence, Linux test result or benchmark is yet claimed. The preceding source head 4993d61 passed the full CI/CodeQL matrix, including 41 core tests and the cloud/hydrology benchmark.

The active M2 task remains cloud morphology verification: inspect fresh fair/overcast/rain/storm captures of the anisotropic three-column solver field and condensate bridge. Do not advance the task pointer until the actual images are reviewed. Following that, M2 still requires audio-device thunder verification, an integrated unattended/accelerated weather sequence, and physical target-hardware GPU/frame-pacing/memory/power evidence. Hosted llvmpipe is not a substitute. M2 remains ACTIVE; M3 remains PENDING.


## M2 exact-head checkpoint — 29 December 2026, 11:42 UTC

Exact-head CI [52508367711](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52508367711) and CodeQL [52508367739](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52508367739) passed on `ce09dde`. Linux/Windows quality, MSRV, dependency policy, runtime capture, 37 application tests, 41 core tests and the cloud/hydrology benchmark passed. The four fresh images are in [artifact 18139324687](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52508367711/artifacts/18139324687). Visual review still finds three separate cloud lobes; the bridge is not sufficiently legible. The density/erosion shader correction did not pass the visual gate.

The next source correction is [7d48237](https://github.com/zharia/uews_simulation_vivarium/commit/7d482377f681c88ad1699e965255ba8da267151a), which strengthens the localized solver condensate shoulders and raises their vertical body without widening them into a scene-wide sheet. Exact-head CI [52512905287](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52512905287) and CodeQL [52512905208](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52512905208) are pending. Do not accept until the new images are inspected.

M2 remains ACTIVE / NOT ACCEPTED. The unattended seven-regime sequence, audible thunder on an audio-capable runtime, and target-GPU/frame-pacing/memory/power profile remain outstanding. M3 remains PENDING.


## Cloud morphology regression and correction — 29 December 2026

The initial stronger-bridge candidate [7d48237](https://github.com/zharia/uews_simulation_vivarium/commit/7d482377f681c88ad1699e965255ba8da267151a) failed two existing cloud morphology tests because the increased lower-base strength/spread flattened the cloud field. The tests were retained unchanged. Corrected candidate [c5fcd92](https://github.com/zharia/uews_simulation_vivarium/commit/c5fcd929352072b453d126a18b630a230ddc2a5c) uses a smaller localised bridge increase and restores the narrower vertical profile. Exact-head CI [52513404840](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52513404840) and CodeQL [52513404742](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52513404742) are pending. Fresh render inspection remains mandatory; M2 is not accepted.


## Condensate-path refinement — 29 December 2026

Candidate [5c91c55](https://github.com/zharia/uews_simulation_vivarium/commit/5c91c55c89a269ed680142afd3edded3b1a343b7) adds a small moisture excess along the existing narrow bridge path rather than further enlarging its geometry or thermal profile. The morphology regression now checks both intermediate links and the clear-sky control. Exact-head CI [52513653801](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52513653801) and CodeQL [52513653836](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52513653836) are pending; fresh image review remains mandatory.


## Localized bridge moisture refinement — 29 December 2026

Uniform bridge moisture in candidate `5c91c55` exceeded the renderer's existing initial-density headroom assertion. Candidate [3ca3ac2](https://github.com/zharia/uews_simulation_vivarium/commit/3ca3ac20bd37fa96daaf7efd3728dd0f696a3dfb) now tapers that moisture contribution against local cloud-core density, preserving core separation/headroom while targeting the weak bridge links. Exact-head validation and fresh image review remain pending.


The first localized moisture-taper candidate `3ca3ac2` stopped at the formatting gate; the source was corrected in `5f0e6c8`. Exact-head CI [52514336562](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52514336562) and CodeQL [52514336657](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52514336657) are pending. The earlier uniform-moisture attempt exceeded the existing renderer texture-headroom assertion; the tapered replacement retains the assertion and requires fresh visual review.


## Cloud renderer root-cause fix — 29 December 2026

The cloud bridge defect is now addressed at the renderer's density-erosion stage rather than by further altering the thermodynamic seed field. Commit [8547cc5](https://github.com/zharia/uews_simulation_vivarium/commit/8547cc5095b062120ad93b8d37c7e32f9eb8c192) makes procedural erosion proportional to raw condensate density; the former absolute noise subtraction could erase low-density bridge samples entirely. The approach is grounded in the density-remapping model used by real-time volumetric cloud rendering and published shallow-cumulus mixing research. Exact-head CI and visual evidence remain required; M2 is not yet accepted.


### M2 evidence update — 29 December 2026

The condensate-preserving shader correction [8547cc5](https://github.com/zharia/uews_simulation_vivarium/commit/8547cc5095b062120ad93b8d37c7e32f9eb8c192) passed exact-source CI [52515675727](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52515675727) and CodeQL [52515675750](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52515675750). Fresh four-state render evidence [18143736910](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52515675727/artifacts/18143736910) shows the condensate bridge connected across overcast, rain and storm. The detached-lobes defect is corrected; observer-scale cloud shape remains too smooth and horizontally flattened for final visual acceptance.

Measured release-mode cloud solver throughput is 3,632 steps/s on the 24×12×24 grid; surface hydrology completes the 16-cell/10,000-minute benchmark in 1.332 ms. These are CPU benchmark results. The render/runtime captures use Mesa llvmpipe and do not satisfy target-GPU performance or power gates.

M2 remains ACTIVE / NOT ACCEPTED; M3 remains PENDING. Outstanding M2 gates are: (1) final cloud-morphology review; (2) integrated deterministic unattended/accelerated weather-sequence evidence; (3) audible delayed one-shot thunder on a real audio-capable runtime; and (4) target-GPU frame-time, memory and idle/active power profiling. Full detail: [M2 execution record](reviews/m2-execution-status-2026-12-28.md).


## M2 evidence update — 29 December 2026, 17:04 SAST

The weather model now has a passing unforced 24-hour seeded regression: it progresses through fair, trade-wind, unsettled and wet regimes, reaches heavy rain and thunderstorm electrical activity, produces rainfall/runoff, and replays exactly from the same seed. The weather correction is in a85b57a; the first-hour cloud-onset test and full-day weather acceptance were separated in 03e0896. Exact-head CI 52540986874 and CodeQL 52540986901 passed, with 37 application tests and 43 core tests.

The first corrected cloud candidate, 03e0896, still failed visual acceptance. Its fresh overcast/rain/storm captures placed the central crown against the top edge and left the side clouds disconnected. Current code head 932efd4 lowers the central plume, side peaks and elevated formation, and strengthens the lower bridge without reducing existing morphology thresholds. Windows compilation, Clippy and tests pass; MSRV, dependency policy and CodeQL pass. Exact-head Linux CI 52545833656 is still in its Bevy smoke-render stage. Do not mark cloud shape accepted until its own four-state images are inspected.

Benchmark 03e0896 measured 3,483.472 solver steps/s on the 24×12×24 cloud grid and 6.82 million 16-cell hydrology minutes/s on hosted CPU. The render evidence is Mesa llvmpipe: it is not target-GPU, frame-pacing or power evidence. Hosted CI also has no audio device, so physical thunder audibility remains open.

**M2 remains ACTIVE / NOT ACCEPTED.** Outstanding exits: exact-head cloud visual acceptance; normal-speed unattended visual observation with recorded natural weather progression; thunder playback on an audio-capable runtime; target-GPU frame pacing, memory and idle/active power measurements. M3 remains PENDING. The detailed audit and evidence are in [the M2 execution record](reviews/m2-execution-status-2026-12-28.md).


### Production-seed verification note — 29 December 2026

The unforced 24-hour weather regression currently uses a dedicated validation seed. The application's fixed WORLD_SEED is distinct. The first-hour cloud-onset test uses the production seed, but full-day storm, lightning and recovery under that exact application seed remain to be verified. Do not treat the validation-seed replay as proof of the production-seed daily sequence; see the [M2 execution record](reviews/m2-execution-status-2026-12-28.md).

### Cloud morphology inspection — 29 December 2026

The four-state artifact [18156807128](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52545833656/artifacts/18156807128), produced from cloud candidate [932efd4](https://github.com/zharia/uews_simulation_vivarium/commit/932efd4ac4b42c5c8a5e43349957ca666cf1e1dd), has now been downloaded and visually inspected at 1280×720. The later commits through current head `e9ffc517` do not modify `cloud.rs`, `weather_visuals.rs` or `cloud_volume.wesl`; the candidate therefore remains the current cloud-rendering implementation. The later application change adds ordinary-runtime weather observation and uses the shared production seed; it does not change cloud geometry or the cloud shader.

**Visual disposition: REJECTED / NOT ACCEPTED.** The bridge is connected and the central crown is back within frame, but the overcast, rain and storm silhouettes still read predominantly as a broad, smooth, horizontally extended two-lobed shelf. The central rise is visible but insufficiently distinct at observer scale; the cloud lacks the convincing vertical billow hierarchy and irregular cauliflower silhouette required by the visual style guide. The fair-state wisps are also too faint to establish a compelling cloud form. This is a visual failure, not a solver-test failure. Do not relax existing condensate, taper, clear-sky or plume-separation assertions to obtain a pass.

The next cloud task is a narrowly scoped morphology correction to the seeded plume proportions and/or density shaping, followed by fresh exact-head four-state captures and manual inspection. M2 remains ACTIVE / NOT ACCEPTED. The current exact-head CI [52553893970](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52553893970) has Windows tests, MSRV and dependency policy passing; Linux remains in the Bevy smoke-render stage, and CodeQL [52553894155](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52553894155) has passed.

### Cumulus morphology refinement — 29 December 2026

Implementation [6594cd8](https://github.com/zharia/uews_simulation_vivarium/commit/6594cd85f6d258169a1e71f4a807e49a10289adc) narrows the west/east convective cores, tightens the central core slightly, lowers and tightens both side turrets, and narrows the two oblique condensate shoulders. The intended effect is a more decisive central vertical crown and deeper separation between the side shoulders, without losing the lower condensate bridge. Existing morphology and water-content thresholds remain unchanged.

Exact-head CI [52556530370](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52556530370) and CodeQL [52556530413](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52556530413) are running on `main`. The correction is **not visually accepted** until the new exact-head four-state artifact is inspected. Do not advance the cloud task pointer yet.


## M2 exact-head evidence and morphology acceptance — 29 December 2026

Parent source `3e72453` completed exact-head CI [52572253219](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52572253219) and CodeQL [52572253319](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52572253319). Linux and Windows quality, MSRV, dependency policy, Rust and Actions CodeQL passed. Linux rendered all four deterministic weather states, passed the complete workspace test suite and uploaded the weather-system benchmark.

The ordinary unforced application was observed for 165 wall-clock seconds at the production seed. Nine weather samples covered world minutes 0–80 and recorded Fair, Unsettled and Wet regimes; cloud cover rose from 0.38 to 0.662 and rainfall reached 16.552 mm/hour. The render and natural-weather JSON are retained in artifact [18168337572](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52572253219/artifacts/18168337572). This establishes a normal-speed progression, not the complete seven-regime integrated application sequence.

The four-state images in artifact [18167339209](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52572253219/artifacts/18167339209) are distinct. Manual native-resolution review accepts the connected three-column cumulus morphology: the central turret is clearly elevated above the two lower connected shoulders, and the prior broad two-lobed shelf defect is resolved. No morphology, bridge or density-headroom threshold was relaxed. The automated pairwise image-difference checks passed but were not used as a substitute for manual review.

The hosted render reported 334.78% average CPU relative to one logical CPU and 602,772 KiB maximum RSS under Mesa llvmpipe. These are software-renderer observations only. Benchmark artifact [18169795598](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52572253219/artifacts/18169795598) measured 2,041.208 cloud solver steps/s and 4,508,659.783 hydrology minutes/s on hosted CPU. Neither result establishes target-GPU performance or power.

Spatial wind consumers, local ocean response and projected cloud shadows are implemented and exact-head tested. The next task is real-device verification of audible distance-delayed one-shot thunder. The remaining exits are that audio check, an integrated application-level normal-speed and accelerated deterministic weather sequence, and target-hardware GPU/frame-pacing/memory/power measurements. Hosted CI has no audio device or physical target GPU. M3 remains PENDING.

A short-lived geometry-only experiment was subsequently reverted; the accepted cloud seed geometry from `3e72453` is restored unchanged. This avoids changing an already accepted visual result without a demonstrated need. The restored source is under exact-head CI [52579834348](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52579834348) and CodeQL [52579834275](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52579834275).

## M2 application-sequence acceptance correction — 30 December 2026

CI [52628869907](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52628869907) passed all hosted code, render, test, virtual-audio, integrated-sequence and CPU-benchmark jobs. The production-seed application trace contained the complete 1,441-sample day and 375 matched lightning/thunder events. Review exposed that the Fair regime was being treated as proof of clearing while measurable drizzle persisted. The M2 gate now requires a sustained 60-minute post-thunderstorm clear/dry interval (rain ≤0.15 mm/h, cloud cover ≤0.44, Fair or TradeWind). The light-rain cloud threshold was adjusted to permit the natural post-storm tail to end; a regression rejects Fair-with-drizzle false positives. Source commits: [602dcac](https://github.com/zharia/uews_simulation_vivarium/commit/602dcac89fb07276190b4584394fd106393dad67), [59ecffa](https://github.com/zharia/uews_simulation_vivarium/commit/59ecffa7a398022bd7db3c73afe1ef2edf499d2b), [9752321](https://github.com/zharia/uews_simulation_vivarium/commit/9752321cea7dfbf58fe63a03dcb9c633c511013c). Exact-head validation is pending. Do not accept M2 until this stronger trace passes and the real-device audio and target-GPU gates are evidenced.

### Integrated-day regime correction — 30 December 2026

The exact-head integrated application run rejected the first post-storm clearing correction because the production-seed application trace contained no `TradeWind` regime. Inspection found the classifier required wind magnitude above 0.62 although the ordinary prevailing breeze settles near 0.48. The classifier threshold is now 0.50, preserving a distinction between the ordinary breeze and stronger trade-wind episodes while allowing the production-seed day to express the regime. Source commit: [8fc0baa](https://github.com/zharia/uews_simulation_vivarium/commit/8fc0baa7c3fa1e47ed9fce0dccda7152f0174141). Exact-head CI [52645827342](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52645827342) and CodeQL [52645827277](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52645827277) are pending; no integrated-day pass is claimed. M2 remains ACTIVE and M3 PENDING. Physical-device thunder audibility and target-GPU profiling remain hardware acceptance gates.

### Regime-boundary correction and exact-head verification — 30 December 2026

Exact-head CI [52645827342](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52645827342) showed that lowering the TradeWind wind-speed threshold to 0.50 exposed an adjacent classifier defect: marginal cloud decks previously labelled Unsettled could be relabelled TradeWind. Windows compilation and Clippy passed, but one core regime-history assertion failed; Linux was cancelled by fail-fast. Both CodeQL analyses passed in [52645827277](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52645827277).

The classifier now keeps cloud cover above 0.42 in Unsettled and only permits TradeWind below that clearer-sky boundary, while retaining the 0.50 wind-speed threshold. This preserves the distinction between unsettled cloud conditions and genuinely clearer trade-wind episodes. Source commit [e63d7a9](https://github.com/zharia/uews_simulation_vivarium/commit/e63d7a9f6c77e6c461c1e6228f27d9b10aa6103c).

Exact-head CI [52649696702](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52649696702) and CodeQL [52649696698](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52649696698) are queued. The new integrated production-seed trace must still demonstrate all required regimes and the 60-minute post-storm clear/dry interval. No M2 acceptance is claimed. Physical-device thunder audibility and target-GPU frame pacing, memory and idle/active power remain mandatory M2 hardware gates; M3 remains pending.

### 2026-12-30 — Regime classifier regression correction

Exact-head Windows verification of `e63d7a9` passed compilation and Clippy but exposed a deterministic daily-replay regression: the 43-test core suite had one failure because the classifier labelled every clear interval as trade wind, leaving no fair interval. The classifier now requires both cloud cover below 0.36 and wind magnitude above 0.50 for `TradeWind`; cloud cover above 0.42 remains `Unsettled`, and intermediate conditions are `Fair`. This preserves the marginal-cloud distinction while giving fair and trade-wind regimes separate meteorological envelopes. New source commit: `8023b2729c908a9bafb22697bed051432ddec392`. Exact-head CI is required before treating the correction as verified. M2 remains active; physical-device thunder audibility and target-GPU profiling remain explicit acceptance gates, and M3 remains blocked.

### 2026-12-30 — Trade-wind eligibility refinement

Exact-head verification of `8023b27` confirmed the fair/unsettled/wet regimes and passed Windows compilation and Clippy, but the production-seed replay still did not enter `TradeWind`; all 43 core tests ran and one deterministic daily-regime assertion failed. The over-restrictive additional cloud-cover `<0.36` condition is removed. The classifier retains the decisive `cloud_cover >0.42` Unsettled boundary, then recognises TradeWind when wind magnitude exceeds `0.45` in the remaining clearer interval. This keeps marginal cloud decks out of TradeWind while allowing the model's prevailing breeze (approximately 0.48) to register. Source commit: `9e9ee812e7c1f4d4f8f5546d63fc91fdac399929`. Exact-head CI and CodeQL are required; no pass is claimed. M2 remains active and M3 remains blocked pending all acceptance gates.


### 2026-12-30 — Weather-cycle correction

The latest exact-head CI [52652653544](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52652653544) found Fair absent from the production-seed daily replay on both platforms. The defect was in the model, not the test: the wind target was nearly constant at 0.48 and the TradeWind threshold was 0.45. Commit [dbf5e47](https://github.com/zharia/uews_simulation_vivarium/commit/dbf5e47528c009318ea98a9b4a5b72ab91117cfb) introduces a solar-driven prevailing-wind target (0.32 at night to 0.56 in strong daylight), damps crosswind drift, and adds a 24-hour wind-envelope regression. Next: verify the new regime history and then rerun the complete integrated-day clearing and lightning/thunder evidence gates. Physical audio and target-GPU gates remain mandatory; M3 remains blocked.


## Cloud dynamics and precipitation presentation correction — 30 December 2026

User visual review correctly identified three defects: the initial cloud field was a fixed, art-directed three-column composition; shader billow noise had no time or wind input; and rain streaks always respawned at the fixed `RAIN_TOP` altitude regardless of the cloud above them.

Source corrections on `main`:
- [2023f65](https://github.com/zharia/uews_simulation_vivarium/commit/2023f659fcdd3faa6d5f4f655f5448dab4f1221e) replaces the explicit Gaussian plume/turret/bridge seed with spatially varying boundary-layer moisture and buoyancy, and replaces silhouette-specific tests with localisation, vertical-envelope and evolution tests.
- [905301b](https://github.com/zharia/uews_simulation_vivarium/commit/905301b818b68cb32198dfac6a24169af61c8896) animates shader billow detail using elapsed render time and shared wind.
- [c64f78e](https://github.com/zharia/uews_simulation_vivarium/commit/c64f78ec4f9720170aee40c7ac60a16cce4fcbac) aligns the rain field with the cloud volume and makes streak origins depend on local condensate/falling precipitation.
- [0f8139c](https://github.com/zharia/uews_simulation_vivarium/commit/0f8139ca2ec857191ea7955c8476b258a4928d2e) removes obsolete tests that enforced the authored three-column silhouette.

Exact-head CI [52666046722](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52666046722) is required before these changes can be treated as verified. Fresh four-state captures must be inspected; do not reuse earlier morphology acceptance. The visual gate is OPEN / NOT ACCEPTED until those captures demonstrate genuinely evolving clouds and rain originating at cloud base. M2 remains active; M3 remains blocked.

### Cloud rendering acceptance — 30 December 2026

The previous hand-authored cloud silhouette is superseded. Current source seeds an irregular moist boundary layer, evolves condensate through the cloud solver, applies time/wind-dependent billow detail in the volumetric shader, and derives rain streak origins from local cloud condensate/fallout columns. A normal-run temporal image check now compares fixed upper-sky edge maps across a 165-second observation and records the measured delta. This is only a guard against static morphology; visual inspection must still establish that the evolving structures are clouds and that their motion is credible.

Windows CI on [52672455674](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52672455674) passed compile and Clippy but failed 1 of 40 tests because a cloud-shadow test assumed grid corner zero must be darker than the peak. That positional assumption was removed; the test now checks non-uniformity without prescribing where the cloud forms. Correction [10a1045](https://github.com/zharia/uews_simulation_vivarium/commit/10a1045b37de4f6a64855e3ffadad2983fcf87a8). New exact-head CI [52672912669](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52672912669) is running. Required next evidence: successful full tests, actual startup/post-observation captures, four-state captures, inspected cloud morphology and cloud-base rainfall. M2 remains ACTIVE / NOT ACCEPTED; M3 remains blocked.


## CI runtime build deduplication — 30 December 2026

Corrected the Linux runtime-verification path so the application is built once per CI job, then the same `target/debug/vivarium` executable is reused by the smoke observation, four weather-state captures and integrated 24-hour application sequence. The scripts retain standalone convenience: by default they build the application; when CI sets `VIVARIUM_SKIP_BUILD=1`, they verify the prebuilt executable exists and do not invoke Cargo.

The all-target Rust test command still builds its test harnesses, and the release benchmark still builds the release profile; neither is the same build product as the debug runtime executable. This is intentional. See [CI runner images and dependency caches](ci-runner-images.md) for the execution contract. Exact-head CI is required to validate the workflow change; no performance saving or CI pass is claimed until that run completes.


### Natural weather cycle recovery correction — 30 December 2026

The exact-head CI run for the single-build workflow change confirmed that the shared debug executable was built once and reused successfully: the smoke observation and all four weather-state captures passed. The run then exposed an independent deterministic regression in `environment_tests::unforced_tropical_day_replays_fair_wet_trade_wind_and_natural_thunderstorms` on both Linux and Windows. The seeded day reached TradeWind, Unsettled and Wet, but never returned to Fair; the failure also blocked later test-dependent integrated-day and benchmark steps.

Corrected `TropicalEnvironment::advance_minute` to model additional near-surface drying from sustained convective downdraft/outflow (`rain_rate_mm_per_hour * 0.000020`, replacing the weaker `0.000012` term). This permits the post-storm boundary layer and cloud field to clear naturally; the existing deterministic full-day test continues to require Fair after Wet, as well as all four regimes, storm formation, lightning, audible thunder and hydrological consequences. Change: [11984c0](https://github.com/zharia/uews_simulation_vivarium/commit/11984c016dd5c5a2cf62dcb2d38be22414117e50).

**Verification status:** the failing baseline is confirmed on both operating systems. The corrected daily-cycle behaviour has been independently simulated against the production seed and reaches all four regimes, including Fair after the wet interval. A fresh exact-head GitHub Actions run for commit `11984c0` has not yet been observed; the fix is therefore pending CI confirmation and must not be described as fully verified. M2 remains ACTIVE / NOT ACCEPTED.


### Complete CI runtime executable audit — 30 December 2026

A follow-up audit found that the virtual-ALSA integration script `scripts/test-thunder-audio-virtual.sh` still invoked `cargo build --locked --package vivarium` unconditionally. This was a genuine omission from the first single-build correction: the audio step is part of the same Linux runtime verification path and must not build the debug application a second time.

The virtual-audio script now follows the same `VIVARIUM_SKIP_BUILD=1` contract as the smoke, four-state capture and integrated-day scripts. Standalone invocation still builds by default; CI invocation reuses `target/debug/vivarium` and fails clearly if the shared executable is absent. The CI workflow's existing Linux job-level environment applies to this script without another workflow change. Commit: [194d53f](https://github.com/zharia/uews_simulation_vivarium/commit/194d53f0d1ad356d8ec2b4868dc9cabbbadc1ec1).

The preceding run [52679619500](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52679619500) passed Linux formatting, script validation, compilation, Clippy, the one explicit debug build, smoke/render evidence, all four distinct weather captures and the complete workspace test suite. It was superseded while the virtual-audio step was in progress, because that step still contained the duplicate build. New exact-head CI [52683870173](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52683870173) is the authoritative validation of the corrected four-script contract. The previous run is not evidence that the final single-build path passed. M2 remains ACTIVE / NOT ACCEPTED; unrelated physical-device audio audibility and target-GPU profiling gates are unchanged.


**Verification update — 30 December 2026:** CodeQL for the four-script reuse correction passed on [run 52683869909](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52683869909). In exact-head CI [52683870173](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52683870173), Windows quality/tests, MSRV and dependency policy have passed; Linux formatting, script validation, compilation and Clippy have passed. The explicit shared application build is currently running. Runtime capture, full Linux tests, virtual-ALSA reuse, integrated-day execution and benchmark remain unverified until their steps complete.

**Runtime verification update — 30 December 2026:** Exact-head CI [52683870173](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52683870173) has now passed the single shared application build, M1 smoke/capture, all four weather-state render captures, the full test suite, and virtual-ALSA thunder playback. The integrated 24-hour Bevy weather sequence is running; its evidence upload and the cloud-solver/surface-hydrology benchmark are still pending. This item remains open until those final runtime and benchmark steps pass.


### CI build reuse and natural weather-cycle correction — VERIFIED, 30 December 2026

The corrective work is complete on `main` at [194d53f](https://github.com/zharia/uews_simulation_vivarium/commit/194d53f0d1ad356d8ec2b4868dc9cabbbadc1ec1). A final script audit included `test-thunder-audio-virtual.sh`, so all four Linux runtime scripts now use the same `VIVARIUM_SKIP_BUILD=1` contract. The shared debug application build is invoked once; standalone scripts retain their own build fallback.

Exact-head [CI 52683870173](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52683870173) passed all Linux and Windows quality/test jobs, MSRV, dependency policy, formatting, runtime-script validation, Clippy, one shared debug build, M1 smoke/normal-speed observation, four-state rendering and evidence upload, the full workspace tests, virtual-ALSA thunder playback, the integrated 24-hour Bevy sequence, and cloud/hydrology benchmark plus evidence upload. [CodeQL 52683869909](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52683869909) passed Rust and Actions analyses.

Integrated evidence: 1,440 world minutes, 1,441 samples, all four regimes, Fair after Wet, a 60-minute clearing period, 268 lightning events and 268 matching thunder arrivals. Benchmark: cloud solver 360 steps / 3,600 simulated seconds on 24×12×24 grid in 132.953 ms (2,707.731 steps/s; 18.72M cell updates/s); hydrology 10,000 minutes across 16 cells in 1.937 ms (5.16M cell-minutes/s). Artifacts: [M1 render](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52683870173/artifacts/18214460815), [weather states](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52683870173/artifacts/18213234037), [integrated sequence](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52683870173/artifacts/18213963223), [performance](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52683870173/artifacts/18214676743).

**Status:** this CI/runtime correction is VERIFIED and closed. M2 itself remains ACTIVE / NOT ACCEPTED pending physical-device thunder audibility and target-hardware GPU/frame-pacing/power evidence. Hosted llvmpipe and virtual ALSA do not satisfy those hardware gates. M3 remains blocked by the M2 exit criteria.


### M2 visual-fidelity refinement: natural rainbow and evolving cloud field — 30 December 2026

Maintainer review has added two explicit visual acceptance requirements within the existing M2 scope:

- **Rainbow:** soften the current over-defined arc into a rare atmospheric optical effect. Require feathered boundaries, continuous spectral blending, restrained saturation and contrast, and integration with sky/haze. Reject crisp discrete bands, uniform opacity and neon-like colour.
- **Clouds:** demonstrate actual spatial evolution in the solver-driven cloud field: coherent wind advection, buoyant growth, deformation, turbulent mixing, evaporation, edge diffusion/softening, fragmentation and dissipation. Shader billow animation alone is insufficient; a moving texture over a static density field does not pass.

The cloud solver now includes a bounded conservative sub-grid scalar-mixing step for vapour, liquid condensate, temperature and momentum, alongside semi-Lagrangian advection and phase changes. A regression test checks edge smoothing and conservation of vapour/liquid totals. This is a low-resolution turbulent-mixing approximation, not resolved turbulence or CFD. The rainbow mesh has been changed from seven hard-edged constant-alpha strips to a densely subdivided continuous spectral gradient with feathered radial and arc-end boundaries, subdued spectral colours and reduced overall contribution. These source changes are awaiting exact-head CI and fresh visual inspection; neither is accepted yet.

The canonical [weather specification](design/weather-and-environmental-systems.md), [visual style guide](style/visual-style-guide.md) and [M2 execution review](reviews/m2-execution-status-2026-12-28.md) now record these requirements. No implementation or visual acceptance is claimed by the documentation update. M2 remains ACTIVE / NOT ACCEPTED.
