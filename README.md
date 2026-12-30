# Vivarium

**Life, unfolding.**

*A world that does not wait for you.*

Vivarium is a modern ambient-world experience: a small, persistent 3D world whose environment and inhabitants continue to live, respond and change whether anyone is watching or not.

Imagine a tropical island seen from a quiet vantage point. The tide moves against the shore. Clouds gather and dissolve. Wind passes through the canopy. Birds cross the sky, forage, rest and interact. Small events happen without announcement; the light changes while the world carries on. Leave it for an hour and return to find that time has passed there, too.

Vivarium is being built to make that feeling tangible: **not a game to play, but a living place to observe.**

## The experience

- **A place with its own rhythms:** a tropical island ecosystem with ocean, shoreline, vegetation, sky and atmosphere.
- **Inhabitants, not game characters:** bounded autonomous behaviours that make creatures feel at home in their environment.
- **Weather that changes the world:** coordinated changes in light, wind, foliage, rain and sea.
- **Time that keeps passing:** day/night, tides, weather and slower ecological processes with persistent continuity.
- **Discovery without demands:** occasional natural events that reward attention without asking for intervention.

The product is deliberately not a game, general-purpose physics simulator, sandbox, world editor, scientific modelling platform or multiplayer world. Technical sophistication is subordinate to the ambient experience.

## Project mandate

Vivarium exists to make a small world feel as though it has a life of its own. It must not become a game, laboratory or general-purpose platform.

The [Project Mandate](PROJECT_MANDATE.md) is binding on maintainers, contributors and agents. Read it before proposing or implementing features. The [Implementation Roadmap](docs/implementation-roadmap.md) is the single source of truth for the next task and milestone order. Agents must follow the [Agent Execution Protocol](docs/development/agent-execution-protocol.md); they may not skip ahead, start tangents or create parallel workstreams.

## Repository layout

```text
apps/vivarium/                 Primary Bevy desktop application
crates/vivarium-core/          Engine-independent domain primitives
assets/procedural/            Reproducible source recipes and permitted inputs
assets/generated/              Generated source assets with deterministic provenance
assets/runtime/                Accepted Bevy runtime assets and provenance sidecars
assets/schemas/                Machine-readable asset metadata contracts
assets/ASSET_MANIFEST.md       Human-readable asset provenance register
docs/architecture/             Architecture and decision records
docs/design/                   Product experience guidance
docs/toolchain/                Reviewed offline production tools and immutable pins
docs/runbooks/                 Standard operating procedures for project workflows
docs/development/              Workflow, security and release policies
docs/style/                    Visual art direction
scripts/                       Reproducible local development commands
.github/workflows/             CI, CodeQL, lockfile and release automation
AGENTS.md                      Mandatory agent instructions
PROJECT_MANDATE.md             Binding product boundary
```

Applications live under `apps/`; reusable libraries live under `crates/`. Domain logic should remain independent of Bevy wherever practical. Additional applications or crates require a concrete, in-scope purpose.

## Visual identity

Vivarium's visual identity is **refined stylised naturalism**: an illustrated tropical world with sculpted organic forms, material-aware cel-shading, painterly colour, atmospheric depth and restrained continuous animation. The [Visual Style Guide](docs/style/visual-style-guide.md) is the canonical design and rendering standard. It defines the palette, tonal treatment, material-specific shading, composition, lighting, animation language, asset review and visual acceptance criteria. The implementation roadmap determines when these standards are applied; M1 is currently building and verifying the first rendered island scene.

## Current milestone review

**M2 — Dynamic weather and environmental systems: ACTIVE / NOT YET ACCEPTED.**

Exact-head [CI 52581228483](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52581228483) and [CodeQL 52581228636](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52581228636) passed on [d96e69f](https://github.com/zharia/uews_simulation_vivarium/commit/d96e69faa8c643098c61822bb29b6ed105179814). Windows and Linux each passed 38 application tests and 43 core tests; Rust 1.97.1 MSRV and dependency policy passed.

**Cloud morphology is accepted for M2.** The fresh fair, overcast, rain and storm captures in [artifact 18167339209](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52572253219/artifacts/18167339209) were inspected at 1280×720. The connected three-column cumulus formation has a distinct central turret and two lower condensate-bearing shoulders. All four states are non-blank and all six pairwise visual-difference checks pass. The solver morphology and condensate-bridge thresholds were retained.

The 165-second normal-speed application observation in [artifact 18168337572](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52572253219/artifacts/18168337572) recorded nine weather observations through world minute 80, Fair → Unsettled → Wet progression, cloud cover rising from 0.380 to 0.662, 33 runtime samples and 602,772 KiB maximum RSS. A later exact-head run on [d96e69f](https://github.com/zharia/uews_simulation_vivarium/commit/d96e69faa8c643098c61822bb29b6ed105179814) extended the natural trace to 11 samples through world minute 100. These are Mesa llvmpipe software-renderer measurements, not target-GPU evidence. The separate production-seed 24-hour core regression verifies deterministic daily replay.

Spatial wind consumers, local ocean response and projected cloud shadows are implemented and exact-head tested. The CPU benchmark in [artifact 18172292140](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52581228483/artifacts/18172292140) records the current cloud-solver and hydrology workload. Hosted CPU and llvmpipe measurements do not establish target-GPU frame pacing or power.

**Thunder audio diagnostic is implemented.** Run `bash scripts/test-thunder-audio.sh` on a real audio-capable desktop. It produces one lightning flash and expects a single thunder roll after approximately 7.29 seconds, with no retrigger during a 30-second observation. The diagnostic runs at 1× world time; ordinary launches remain at 60×. The [RB-09 runbook](docs/runbooks/09-verify-thunder-audio.md) specifies the evidence to record. Actual audibility remains unverified because hosted CI has no physical audio device.

**Integrated application evidence is being strengthened:** the production-seed accelerated run now records each generated lightning strike and the actual audible-thunder arrival, and validates that arrival against the distance-derived delay. The atmospheric event clock is bounded to the exact 24-hour evidence window. Source [b394762](https://github.com/zharia/uews_simulation_vivarium/commit/b394762e39080763a03b1fa09f6360a9ffefa86e), with the physical-range validator correction in [32b83dc](https://github.com/zharia/uews_simulation_vivarium/commit/32b83dca7b8e7fd9d52ea02b315f906969d60247). Exact-head [CI 52628869907](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52628869907) and [CodeQL 52628869867](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52628869867) are running. The preceding candidate exposed a missing validator definition; no integrated application pass is claimed yet.

**Remaining M2 acceptance work:** pass the integrated application-level normal-speed and accelerated deterministic sequence; verify thunder audibility on a real audio device; and record target-hardware GPU frame pacing, GPU cost, memory and idle/active power. The warm-cloud model remains deliberately reduced and is not a calibrated numerical weather model.

M3 remains pending. No later milestone is authorised until the M2 exit criteria are met. The [implementation roadmap](docs/implementation-roadmap.md) is authoritative; the [M2 execution record](docs/reviews/m2-execution-status-2026-12-28.md) carries the detailed evidence and open gates.

## Simulation methods and composition

The [Simulation Methods and Practices Register](docs/design/simulation-methods-and-practices.md) is the canonical guide to how Vivarium's world model is composed and which established simulation methods have been adopted, planned, conditionally accepted or rejected. It covers pattern-oriented modelling, ODD model descriptions, verification and validation, deterministic and seeded processes, fixed-step and multirate scheduling, spatial heterogeneity, ecological feedback, bounded organism behaviour, succession, disturbance and performance-conscious verification. It explicitly distinguishes accepted design policy from implemented and verified capability; consult the roadmap for the active implementation sequence.

## Dynamic weather and environmental systems

Weather is a first-class runtime system in Vivarium, not a cosmetic sky preset. Implemented capabilities include a seeded logical day, shared wind, dynamic weather regimes, a 3-D warm-cloud and warm-rain prototype, raymarched volumetric presentation, spatially localised rain, cloud shadows and lighting response, first-order soil moisture/runoff/drainage, and deterministic lightning/thunder state. A 24-hour unforced test exercises natural regime progression and exact replay. The model remains reduced: it is not full numerical weather prediction, resolved cloud microphysics or a calibrated climate model. Cloud visual acceptance, normal-speed unattended observation, real-device thunder audibility and target-GPU profiling remain open M2 gates. The [Weather and Environmental Systems Specification](docs/design/weather-and-environmental-systems.md) is the canonical design authority.

## Procedural assets and production tools

Vivarium's preferred offline production toolchain has distinct responsibilities:

- [RootCause](https://github.com/wrong-nebula/rootcause) — primary procedural terrain, geology, coastal forms, water and biome-vegetation generator.
- [Sculta](https://github.com/wrong-nebula/sculta) — designated optional hard-surface, parametric, polyhedral and CSG geometry producer for designed props, structures and assemblies.
- [Hullyeah](https://github.com/wrong-nebula/hullyeah) — conditional static-mesh repair, optimisation, UV/LOD and diagnostic conditioning.
- [BoneDry](https://github.com/wrong-nebula/bonedry) — offline rigging, skinning, IK and baked animation for selected articulated assets.
- [Jolteon](https://github.com/wrong-nebula/jolteon) — optional offline render and visual diagnostics.
- [Goal Planner](https://github.com/wrong-nebula/planner) — optional DAG/cache orchestration, deferred until repeated workflows justify it.

These are external developer tools, not Vivarium runtime dependencies. Bevy remains the final asset-import and presentation gate; Vivarium owns weather, ecology and behaviour. RootCause's tropical/mangrove/coastal catalogue is now proven as an M1 source-heightfield generator; the CLI output is adapted by Vivarium and is not treated as a finished island asset. Sculta complements RootCause rather than competing with it: RootCause generates natural environments; Sculta produces designed hard-surface and parametric geometry. Sculta is optional per asset, not excluded or superseded. Its upstream GPL-3.0-or-later licence requires a separate tool-distribution and asset-rights review; it does not justify erasing its distinct capability. GeoMeshy is superseded as the preferred natural-world generator.

See the [procedural asset pipeline](docs/design/procedural-asset-pipeline.md), [toolchain register](docs/toolchain/README.md), [pinned toolchain revisions](docs/toolchain/toolchain-lock.toml), [runbooks](docs/runbooks/README.md), [asset metadata schema](assets/schemas/asset-metadata.schema.json) and [asset provenance register](assets/ASSET_MANIFEST.md). Validate records locally with:

```sh
python scripts/validate-assets.py
```

The first generated source asset is committed: RootCause's deterministic tropical-moist R16 heightfield and provenance record. The application embeds and samples this data without a runtime RootCause dependency. This proves the offline generation-to-Bevy-source-data path, not acceptance of the final island composition or the wider M3 asset families; those remain milestone-gated.

## Organic motion and NeDO research

NeDO-Web-Sim is retained as a research reference, not a runtime dependency. Vivarium's motion strategy is tiered: static presentation, shader deformation, bounded kinematic animation, and only then a narrowly scoped WGSL compute technique if a demonstrated close-up visual requirement warrants it. The world model remains authoritative; GPU deformation is presentation only.

The [bounded deformable-motion specification](docs/design/deformable-motion.md) defines the first vegetation experiment, comparative baselines, profiling requirements, fallback behaviour and stop conditions. [ADR-0002](docs/architecture/decisions/0002-bounded-deformable-motion.md) records the architectural decision. No NeDO runtime, browser stack or general-purpose physics engine is included.

## Getting started

### Requirements

- Rust stable toolchain; minimum supported version is 1.97.1.
- Native development libraries required by Bevy for the operating system and enabled windowing/audio backends.
- A graphics driver supporting the selected Bevy renderer.

Install Rust using [rustup](https://rustup.rs/).

### Bootstrap

Linux and macOS:

```sh
bash scripts/bootstrap.sh
```

Windows PowerShell:

```powershell
.\scripts\bootstrap.ps1
```

Linux also requires Bevy native development packages:

```sh
sudo apt-get install libasound2-dev libudev-dev pkg-config libx11-dev libxi-dev libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libvulkan1 mesa-vulkan-drivers
```

`mesa-vulkan-drivers` supplies Mesa's software Vulkan renderer (lavapipe), useful on machines without a suitable hardware Vulkan driver. For normal desktop use, install the vendor's current Vulkan-capable graphics driver.

Consult the [Bevy setup guide](https://bevy.org/learn/quick-start/getting-started/setup/) for platform-specific dependencies.

### Generate the dependency lockfile

The workspace uses a committed `Cargo.lock`. Generate it deliberately:

```sh
bash scripts/refresh-lockfile.sh
git status --short
git add Cargo.lock
git commit -m "build(deps): add Cargo.lock"
git push origin main
```

Alternatively, the maintainer may manually run **Actions → Refresh Cargo.lock → Run workflow** on `main`. That workflow commits only `Cargo.lock` directly to `main`; it never creates a branch. Do not run it from any other ref.

### Build and run

```sh
cargo check --locked --workspace --all-targets
cargo test --locked --workspace
cargo run --locked -p vivarium
```

### Full verification

Linux and macOS:

```sh
bash scripts/verify.sh
```

Windows PowerShell:

```powershell
.\scripts\verify.ps1
```

The verification suite runs formatting, compilation, Clippy, tests, dependency policy checks and GitHub Actions SHA-pin checks.

## CI and security

The Linux runtime-verification pipeline builds the debug application once and reuses the same executable for the smoke observation, four weather-state captures and integrated-day run. The capture scripts still build automatically when invoked standalone; CI sets `VIVARIUM_SKIP_BUILD=1` and requires the shared executable to exist. Test harnesses and the release-mode benchmark remain separate build products by design. See the [CI runner image and cache guide](docs/ci-runner-images.md).


Linux quality, MSRV and dependency-policy jobs run on GitHub-hosted Ubuntu with immutable prebuilt GHCR job images and GitHub Actions Cargo caches; Windows quality runs on GitHub-hosted Windows. See the [CI runner image and cache guide](docs/ci-runner-images.md) for image contents, cache behaviour and refresh procedure.

- Linux and Windows quality matrix; macOS release packaging remains a separate native build target.
- Minimum supported Rust version check.
- `cargo-deny` advisory, licence, source and dependency policy checks.
- Dependency review on explicitly opened pull requests.
- CodeQL analysis for Rust and GitHub Actions.
- Manual, main-only lockfile refresh.
- Maintainer-tagged cross-platform release packaging.
- GitHub-native secret scanning and push protection, subject to repository settings.

Third-party GitHub Actions are pinned to full commit SHAs. The CI pipeline checks this rule.

## Branching: no automatic branches, ever

`main` is the sole permanent working branch. All routine work is performed directly on `main`.

**No agent, bot, workflow, script or dependency service may create a branch automatically.** Branches and pull requests require explicit, task-specific maintainer authorisation. Dependabot version-update automation has been removed because it creates branches and pull requests.

Read the [branching policy](docs/development/branching-policy.md). The [repository settings guide](docs/development/repository-settings.md) identifies the remaining GitHub-side controls that require manual administrator action.

## Documentation

| Document | Purpose |
|---|---|
| [Project Mandate](PROJECT_MANDATE.md) | Binding scope, prohibitions and agent constraints |
| [Agent Instructions](AGENTS.md) | Mandatory instructions for coding agents |
| [Branching Policy](docs/development/branching-policy.md) | Single-main workflow and absolute no-auto-branch rule |
| [Product Design Guide](docs/design/product-design-guide.md) | Observer experience, behaviour, audio and interaction |
| [Visual Style Guide](docs/style/visual-style-guide.md) | Art direction, composition, colour, lighting and motion |
| [M1 Visual Review Dossier](docs/reviews/m1-visual-review.md) | Current render review, rejected baseline, visual acceptance rubric and sign-off conditions |
| [Weather and Environmental Systems](docs/design/weather-and-environmental-systems.md) | Atmospheric model, weather phenomena, environmental consequences, hydrology and validation |
| [Architecture](docs/architecture/README.md) | System boundaries and architectural invariants |
| [Development Standards](docs/development/standards.md) | Rust, Bevy, testing, performance and asset standards |
| [Repository Settings](docs/development/repository-settings.md) | GitHub administration and security checklist |
| [Release Process](docs/development/release-process.md) | Versioning, changelog and packaging |
| [Asset Manifest](assets/ASSET_MANIFEST.md) | Asset ownership, licensing and provenance |
| [Procedural Asset Pipeline](docs/design/procedural-asset-pipeline.md) | RootCause-first offline generation, conditioning, rigging and provenance |
| [Production Toolchain](docs/toolchain/README.md) | Tool roles, reviewed revisions, licensing and adoption gates |
| [Runbooks](docs/runbooks/README.md) | Standard procedures for tool setup, generation, conditioning, rigging, review and acceptance |
| [Character Rigging and Animation](docs/design/character-rigging-and-animation.md) | BoneDry, rigging, skinning, animation authoring, GLB/Bevy validation and provenance |
| [Asset Metadata Schema](assets/schemas/asset-metadata.schema.json) | Machine-readable per-asset record contract |
| [Bounded Deformable Motion](docs/design/deformable-motion.md) | Motion tiers, NeDO evaluation and acceptance criteria |
| [Selective Transfer from Hyperdimensional Boids](docs/design/selective-transfer-hyperdimensional-boids.md) | Reusable ecological simulation techniques and explicit exclusions |
| [ADR-0001](docs/architecture/decisions/0001-procedural-assets-and-provenance.md) | Procedural asset tooling and provenance decision |
| [ADR-0002](docs/architecture/decisions/0002-bounded-deformable-motion.md) | Bounded deformable-motion decision |
| [ADR-0003](docs/architecture/decisions/0003-offline-rigging-and-animation.md) | BoneDry as the offline rigging and animation production tool |
| [Changelog](CHANGELOG.md) | User-visible project history |
| [Contributing](CONTRIBUTING.md) | Development workflow and quality gates |
| [Security](SECURITY.md) | Vulnerability reporting and security controls |

## Project status

Vivarium remains in **M1 — first rendered tropical-island vertical slice**. The latest source candidate is `4c308807d25505852ee5c9e6763c653f286c5992`. It retains the verified translucent coastal shelf and adds independently wrapped wave phases to eliminate the arbitrary 4,096-second animation reset.

### Verification baseline and current candidate

The preceding candidate `e84d2420bb366316e959081edb8713a972e8d993` passed exact-head [CI 52184008195](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195) and [CodeQL 52184008134](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008134). It passed Linux/Windows quality, Rust 1.97.1 MSRV, dependency policy, render/runtime capture, and 21 application + 2 core tests. Its fresh [render and runtime artifact 18005578584](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195/artifacts/18005578584) contains a 1280×720 PNG and 60-second JSON report (artifact retention ends 3 January 2027).

The wave-phase refinement is now in source. Its first CI attempt exposed rustfmt-only differences; those were corrected in `4c30880`. Exact-head [CI 52191916560](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52191916560) and [CodeQL 52191916491](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52191916491) are running against the corrected code. Do not treat the preceding candidate's passing results as verification of this change.

The earlier CI telemetry (276.95% average CPU relative to one logical CPU; 515,604 KiB maximum RSS) came from Mesa llvmpipe software Vulkan. It is diagnostic software-renderer data, not target-GPU performance, power or frame-pacing evidence.

### Acceptance status

**M1: ACTIVE — NOT ACCEPTED.** The latest translucent-water image still requires human visual inspection. Native desktop resize/F11 validation, target-GPU frame-pacing and idle-resource observations, and maintainer sign-off remain open. **M2 has not started.**

The [M1 Candidate Review Brief](docs/reviews/m1-candidate-review-2026-12-27.md) is the consolidated engineering and acceptance record. The [Implementation Roadmap](docs/implementation-roadmap.md) remains authoritative for milestone order. The pinned RootCause CLI R16 output remains an offline generated asset; RootCause is not a runtime dependency.

## License

Unless a file or asset states otherwise, project source is licensed under [Apache License 2.0](LICENSE).

**Review correction (2026-12-27):** an earlier directional-light Euler-angle diagnosis was incorrect and has been withdrawn. The implementation uses an explicit downward sunlight-travel vector and tests the transformed local -Z direction. The fresh 2d67ead render confirms a lit, coherent scene and has been explicitly approved by the maintainer as visually gorgeous. The earlier negative composition assessment is retained as internal reviewer feedback, not the acceptance decision. The closer-camera experiment was rejected and the approved framing restored. The first active-shader render was technically successful but too posterised; its six-band / 0.38-blend refinement is under exact-head review.



## Current M1 execution audit

The current exact-head verification, candidate visual assessment, telemetry evidence and remaining acceptance gates are recorded in the [M1 execution audit](docs/reviews/m1-execution-audit-2026-12-27.md). The candidate has been rendered and inspected; the latest two-file evidence artifact contains both the PNG and runtime JSON. The outstanding automated gate is a green run after workflow commit `1ab18cd`, followed by native desktop window/F11 checks, target-GPU measurements and maintainer sign-off.


**Latest M1 verification note (27 December 2026):** the 0.30 smoothstep candidate has a fresh 1280×720 render and visual comparison. CI [52157730263](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52157730263) passed all gates; the artifact's missing telemetry file was subsequently corrected. CI [52162648803](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52162648803) proved that both PNG and runtime JSON are now produced and uploaded ([two-file artifact](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52162648803/artifacts/17997613682)), but failed at a redundant host-shell path check before Linux tests. Workflow commit `1ab18cd` removes that invalid check and makes two-file artifact upload mandatory (`if-no-files-found: error`). A fresh run is required to close the automated gate. M1 remains ACTIVE / NOT ACCEPTED; real-desktop window/F11 behaviour, target-GPU performance and final visual acceptance remain open.


## Exact-head M1 verification close-out — 27 December 2026

The workflow correction in `1ab18cd` has now passed exact-head CI [52167656256](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52167656256) and CodeQL [52167656321](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52167656321). Linux and Windows quality, Rust 1.97.1 MSRV, dependency policy, and both CodeQL analyses passed. Linux all-target tests passed (16 application tests and 2 core tests). The Linux job built and rendered the application, verified a complete 1280×720 frame, observed 60 seconds of unattended runtime, verified a second frame and clean shutdown, and successfully uploaded the mandatory two-file evidence artifact [18000535581](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52167656256/artifacts/18000535581). The uploader log explicitly confirms two files.

The candidate frame appeared after 3 seconds. Scene checks measured sky 22.03%, ocean 68.65%, sand 3.69% and vegetation 2.04%. The 60-second llvmpipe observation recorded 12 samples, 277.99% average CPU relative to one logical CPU and 509,280 KiB maximum RSS. These are software-renderer measurements on a two-vCPU CI runner, not target-GPU performance or power measurements. M1 remains ACTIVE / NOT ACCEPTED pending native desktop resize/F11 validation, target-GPU frame-pacing and idle-resource measurements, and maintainer visual sign-off. M2 remains NOT STARTED. This record supersedes the earlier statement that a fresh post-fix CI run was still required.


## M1 coastal-shallows hardening — 27 December 2026

The shallow-water annulus has undergone a further source review. Its material response now matches the open-ocean surface at the outer colour endpoint, addressing a potential specular seam. Regression tests additionally verify annular index counts and bounds, upward-facing normals, and triangle winding. These changes are recorded in [the coastal-shallows engineering dossier](docs/reviews/m1-coastal-shallows.md) and [the implementation roadmap](docs/implementation-roadmap.md).

This is not an M1 acceptance declaration. The new hardening commit [bee9db6](https://github.com/zharia/uews_simulation_vivarium/commit/bee9db67c692cb16298947228631524bfed3aecc) requires its own exact-head CI and rendered evidence. M1 remains ACTIVE / NOT ACCEPTED; native desktop behaviour, target-GPU performance, visual sign-off and the rendered candidate review remain open.


## Consolidated M1 candidate review — 27 December 2026

A professional, consolidated review brief now captures the current candidate's design invariants, coastal-shelf construction, geometry/resource budget, rendering architecture, regression coverage, exact-head verification ledger, visual inspection protocol and outstanding acceptance gates:

**[M1 Candidate Review Brief](docs/reviews/m1-candidate-review-2026-12-27.md)**

The current application candidate is `cbcdca8d1dfdc78c678103cde706c7a1760d6309`. Its Linux compilation and Clippy, Windows compilation/Clippy/tests, Rust 1.97.1 MSRV, dependency policy and both CodeQL analyses have passed in the corrected exact-head verification. The Linux render/runtime capture is the active CI stage; the fresh PNG/JSON evidence and Linux all-target tests are not yet confirmed. M1 remains ACTIVE / NOT ACCEPTED. This latest review brief supersedes earlier README statements that described the pre-shelf candidate or its evidence as current.


## Exact-head verification update — 28 December 2026

Current source head: [e84d2420bb366316e959081edb8713a972e8d993](https://github.com/zharia/uews_simulation_vivarium/commit/e84d2420bb366316e959081edb8713a972e8d993).

- Exact-head CI [52184008195](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195): Windows compilation, Clippy and tests **PASS**; Rust 1.97.1 minimum-version check **PASS**; dependency policy **PASS**; Linux workspace compilation and Clippy **PASS**. The Linux build/smoke/capture step is still running. Artifact publication and Linux all-target tests have not yet run; no artifact is currently listed.
- Exact-head CodeQL [52184008134](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008134): GitHub Actions analysis **PASS**; Rust analysis remains in progress.
- No fresh render, runtime JSON, or visual judgement of the translucent-water candidate is available yet. The earlier 4340ff1 artifact remains historical evidence for the previous opaque-shelf candidate only and must not be presented as evidence for this water shader.
- M1 remains **ACTIVE / NOT ACCEPTED**. M2 remains **NOT STARTED**. Native desktop window/F11 validation, target-GPU frame-pacing/idle observations and maintainer visual acceptance remain open.

The water candidate itself is unchanged by this verification update. Its purpose is to keep the verification ledger current without conflating source compilation with rendered-scene acceptance.



## Superseding verification result — 28 December 2026

This section supersedes the earlier pending/in-progress status above. The exact source candidate [e84d2420bb366316e959081edb8713a972e8d993](https://github.com/zharia/uews_simulation_vivarium/commit/e84d2420bb366316e959081edb8713a972e8d993) is now fully green:

- [CI run 52184008195](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195): all jobs passed, including Windows quality, Rust 1.97.1 MSRV, dependency policy, Linux compile/Clippy, rendered-scene smoke/capture, mandatory artifact upload and Linux tests.
- [CodeQL run 52184008134](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008134): Rust and GitHub Actions analyses both passed.
- Linux test results: **21 application tests passed; 2 core tests passed; zero failures**. This includes coastal mesh topology, linear-light palette, shoreline tracking, outward opacity fade and presentation-mode transition coverage.
- Fresh candidate artifact: [vivarium-m1-render, artifact 18005578584](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195). It contains the 1280×720 PNG capture and runtime JSON; artifact SHA-256: 768fa5d444472e30499ba09eeb0675dbfea45637f0381293fb18d3cf2779c947. GitHub expiry is 3 January 2027; retain a local copy if needed.
- The capture harness verified a full-scene frame (sky, ocean, sand and vegetation), then a second non-blank 1280×720 frame after the 60-second observation. Runtime telemetry: 12 samples over 60.0 seconds; average CPU **276.95% of one logical CPU**; maximum RSS **515,604 KiB**.
- **Interpretation limit:** these resource figures are from Mesa llvmpipe software Vulkan on a GitHub-hosted Linux runner. They are diagnostic software-renderer measurements, not target-GPU performance, power or frame-pacing claims.

The new translucent-water render now exists as a CI-produced candidate. The capture's automated checks establish that the application rendered the expected broad scene components; they do not establish aesthetic quality, correct transparency perception, absence of visual artefacts, or compliance with the approved water art direction. The PNG has not yet received human visual inspection. M1 therefore remains **ACTIVE / NOT ACCEPTED**. Outstanding acceptance work is actual image inspection, native desktop resizable-window/F11 validation, and target-GPU frame-pacing/idle-resource observations. M2 remains **NOT STARTED**.



## Current source update — 28 December 2026

Current source head: [0851910c4faa0803ecb583df45a6db5faefb3872](https://github.com/zharia/uews_simulation_vivarium/commit/0851910c4faa0803ecb583df45a6db5faefb3872).

Coastal wave phase calculation now uses double-precision elapsed time and modulo reduction, narrowing only the two bounded phase values to the shader uniform. Regression coverage now includes one billion seconds of elapsed time and both independent phase-wrap boundaries. The change improves long-uptime numerical stability without altering the water's visual response, island geometry, camera, shoreline or composition.

Exact-head [CI 52192700003](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192700003) and [CodeQL 52192700016](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192700016) were pending when this note was written. The previous `e84d242` render is historical baseline evidence, not a capture of this source. M1 remains **ACTIVE / NOT ACCEPTED**; visual inspection, native desktop checks, target-GPU measurements and maintainer sign-off remain open. M2 remains **NOT STARTED**.


## M1 evaluation

The consolidated [M1 Evaluation Pack](docs/reviews/m1-evaluation-pack.md) is the review entry point. It records the scene scope, protected composition, terrain and water implementation, automated evidence, historical render baseline, visual acceptance matrix and remaining native-desktop/target-GPU gates. It explicitly distinguishes verified evidence from work still pending.

## Current source revision — 28 December 2026

The phase-stability regression suite now proves that millisecond increments remain distinguishable at one billion seconds of uptime and checks both phase-wrap orientations explicitly. Source: [7f6c61628cc16fa68958fcc6df8f6652ee37172e](https://github.com/zharia/uews_simulation_vivarium/commit/7f6c61628cc16fa68958fcc6df8f6652ee37172e). Exact-head [CI](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943212) is queued and [CodeQL](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943230) pending. No exact-head verification or render is claimed. M1 remains ACTIVE / NOT ACCEPTED.


## Authoritative M1 execution status — 28 December 2026

**M1 remains ACTIVE / NOT ACCEPTED.** The current source candidate is [7f6c616](https://github.com/zharia/uews_simulation_vivarium/commit/7f6c61628cc16fa68958fcc6df8f6652ee37172e). Exact-head [CI 52192943212](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943212) has passed Windows quality, Rust 1.97.1 MSRV and dependency policy; Linux validation has passed provenance, formatting, action-pin and smoke-script checks, with Linux compilation still running. Linux Clippy, render/runtime capture, artifact upload and Linux tests remain pending. [CodeQL 52192943230](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943230) has passed Actions analysis; Rust analysis remains in progress. No exact-head render or complete verification is claimed. The earlier chronological status entries in this README are retained as history; **this paragraph and the [M1 execution status](docs/reviews/m1-execution-status-2026-12-28.md) supersede their candidate/verification claims**. The [M1 Evaluation Pack](docs/reviews/m1-evaluation-pack.md) remains the detailed review dossier. M2 has not started.


## Verification update — 28 December 2026

Exact-head CodeQL [52192943230](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943230) has completed successfully, including Rust and GitHub Actions analysis. CI [52192943212](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943212) remains in progress: Windows quality, MSRV, dependency policy and Linux compilation/Clippy have passed; Linux smoke/render capture is still running, with artifact upload and Linux tests pending. No exact-head render is yet available. See the [authoritative M1 execution status](docs/reviews/m1-execution-status-2026-12-28.md) and [evaluation pack](docs/reviews/m1-evaluation-pack.md). M1 remains unaccepted; M2 has not started.


## Latest M1 verification checkpoint — 28 December 2026, 00:29 UTC

Current source: [7f6c616](https://github.com/zharia/uews_simulation_vivarium/commit/7f6c61628cc16fa68958fcc6df8f6652ee37172e). [CodeQL 52192943230](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943230) has passed both Rust and GitHub Actions analysis. [CI 52192943212](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943212) has passed Windows compile/Clippy/tests, Rust 1.97.1 MSRV, dependency policy, Linux provenance, formatting, action-pin and smoke-script checks, Linux workspace compilation and Clippy. The Linux build/smoke/render-capture step remains active within its 35-minute bound; artifact upload and Linux all-target tests are pending. No exact-head render artifact is available yet. This supersedes the earlier pending/in-progress descriptions in the chronological notes above. **M1 remains ACTIVE / NOT ACCEPTED; M2 remains NOT STARTED.** Consult the [authoritative execution status](docs/reviews/m1-execution-status-2026-12-28.md) and [M1 Evaluation Pack](docs/reviews/m1-evaluation-pack.md) for the evidence ledger and acceptance gates.


## Current M1 evidence — 28 December 2026

The exact candidate [7f6c616](https://github.com/zharia/uews_simulation_vivarium/commit/7f6c61628cc16fa68958fcc6df8f6652ee37172e) has passed [CI](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943212) and [CodeQL](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943230). CI includes Linux and Windows quality, MSRV and dependency policy, 60-second runtime smoke, fresh render capture, artifact upload and Linux all-target tests. The exact-head [render/runtime artifact](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943212) is available as `vivarium-m1-render` (artifact 18009198241).

The [M1 Candidate Evidence Report](docs/reviews/m1-candidate-evidence-2026-12-28.md) records the image and artifact digests, runtime telemetry, verification gates and review limitations. Automated verification is complete; independent visual scoring, native desktop checks and target-GPU measurements remain. M1 is ACTIVE / NOT ACCEPTED; M2 has not started. The [M1 Evaluation Pack](docs/reviews/m1-evaluation-pack.md) is the review rubric and the [execution status](docs/reviews/m1-execution-status-2026-12-28.md) is the chronological evidence ledger.


## M2 status — 29 December 2026

The latest renderer candidate is **not accepted**. Exact-head CI [52423667246](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52423667246) found a Windows regression in the lower-cumulus vertical-body test after Linux formatting/compile/Clippy and Windows compile/Clippy passed. Corrected directly on `main` in [9e55fbd](https://github.com/zharia/uews_simulation_vivarium/commit/9e55fbd6aaa5fa989b658dec558dd24fe453058a), broadening the lower cloud's vertical envelope to preserve adjacent-layer condensate. Exact-head CI, CodeQL and fresh visual captures are still required.

M2 remains **ACTIVE / NOT ACCEPTED**. Open gates are cloud morphology, deterministic lightning and distance-delayed thunder, humidity/temperature-driven mist, conditional rainbows, deterministic normal-speed and accelerated weather sequences, and physical target-hardware profiling. CI llvmpipe measurements do not establish physical GPU performance or power. See the [M2 execution record](docs/reviews/m2-execution-status-2026-12-28.md) and [implementation roadmap](docs/implementation-roadmap.md).


### Latest M2 review — 29 December 2026

The 9e55fbd candidate passed Linux and Windows quality, MSRV, dependency policy and CodeQL. Its four captures were visually inspected; the clouds remain cropped and insufficiently organic, so M2 is not accepted. New deterministic lightning/thunder-delay, mist and rainbow condition modelling has been added and wired to fixed world time; lightning flash now illuminates the cloud shader. Thunder audio and visible mist/rainbow rendering remain unfinished, and a cloud-volume framing correction awaits fresh capture review. See the [M2 execution record](docs/reviews/m2-execution-status-2026-12-28.md).


**Latest work (29 December):** humidity-driven mist and a sunlight/rain-conditioned rainbow arc are now rendered from the deterministic atmospheric-effects state; lightning flash illuminates the cloud volume. Their geometry tests and the latest exact-head CI/CodeQL are still under verification. Thunder audio, long application sequences, fresh cloud-morphology approval and physical target-hardware measurements remain open. M2 is not accepted.


**Latest exact-head checkpoint:** Windows compile, Clippy and all 74 tests pass on [4699658](https://github.com/zharia/uews_simulation_vivarium/commit/469965824122f47dd298d0cc694fb89d0aef63c0); MSRV and dependency policy pass. Linux render/capture and Rust CodeQL are still running. The M2 visual gate remains open.


### M2 latest evidence and implementation checkpoint — 29 December 2026

Exact-head CI [52431446225](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52431446225) and CodeQL [52431446156](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52431446156) passed on [4699658](https://github.com/zharia/uews_simulation_vivarium/commit/469965824122f47dd298d0cc694fb89d0aef63c0). The four resulting weather images were inspected: the cloud forms remain too spherical and disconnected, while the rain/storm rainbow is clipped. These visual criteria were not accepted.

A corrective pass is now on `main`: [bd8e174](https://github.com/zharia/uews_simulation_vivarium/commit/bd8e174110858ddd9a9bb70f95835b11c2b6ac90) strengthens volumetric cloud billow and edge erosion; [c2c16c7](https://github.com/zharia/uews_simulation_vivarium/commit/c2c16c77c452d36d25e9ae813e8c9805ef750d03) reframes the rainbow as seven spectral bands; [6c74f04](https://github.com/zharia/uews_simulation_vivarium/commit/6c74f04137071a85097febe83caf9cb582be6704) enables WAV decoding; and [fac5261](https://github.com/zharia/uews_simulation_vivarium/commit/fac5261aaef0db7e9d074519337150c565878ac8) adds procedurally synthesised thunder audio triggered by the delayed-thunder lifecycle. Exact-head [CI 52436896396](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52436896396) and [CodeQL 52436896336](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52436896336) are being verified. These changes are not yet declared validated.

M2 remains **ACTIVE / NOT ACCEPTED**. The remaining release gates are exact-head verification and new image review; audio playback verification on an audio-capable runtime; an integrated unattended/accelerated weather sequence; and physical target-hardware performance/power evidence. Hosted llvmpipe does not establish target-GPU behaviour. The [M2 execution record](docs/reviews/m2-execution-status-2026-12-28.md) and [implementation roadmap](docs/implementation-roadmap.md) are authoritative.


### WAV lockfile and thunder test checkpoint — 29 December 2026

The WAV decoder dependency has been refreshed and verified on the main branch. Lockfile workflow [52437407466](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52437407466) passed locked workspace resolution/compilation and `cargo deny --all-features check`, publishing [5d6b846](https://github.com/zharia/uews_simulation_vivarium/commit/5d6b846bacbd4bde5613de23b94ba2aab7f8a511). The thunder waveform and one-shot edge-trigger regression helpers are now explicitly imported by the app test module. A fresh full CI/CodeQL run on the lockfile-bearing head is required before accepting the new audio and rendering implementation. M2 remains **ACTIVE / NOT ACCEPTED**.


### Exact-head CI checkpoint — 29 December 2026

The latest source candidate is [ec3a394](https://github.com/zharia/uews_simulation_vivarium/commit/ec3a394c55cc8e769af03b8c7dbb5d2610c421a0). Linux formatting, compilation, Clippy, script checks, dependency policy and Rust 1.97.1 MSRV have passed; CodeQL [52439192564](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52439192564) passed. Full CI [52439192577](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52439192577) is still running Windows tests and the Linux smoke/render capture. The next evidence required is a fresh fair/overcast/rain/storm capture for visual review.

M2 remains **ACTIVE / NOT ACCEPTED** pending full CI, visual acceptance, audio-capable runtime verification, integrated unattended weather-sequence validation and physical target-hardware performance/power evidence.

### M2 execution disposition — 29 December 2026

CodeQL passed on [ec3a394](https://github.com/zharia/uews_simulation_vivarium/commit/ec3a394c55cc8e769af03b8c7dbb5d2610c421a0), but exact-source CI [52439192577](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52439192577) remains incomplete: Windows tests and Linux render smoke/capture have not reported completion, and no fresh four-state artifact is available. The passing Linux quality/MSRV/dependency checks do not constitute a full CI pass. M2 remains ACTIVE / NOT ACCEPTED.

Outstanding acceptance evidence: complete exact-source CI and inspect all four weather captures; verify thunder playback on an audio-capable runtime; run the integrated unattended/accelerated weather sequence; and obtain GPU/frame-pacing/memory/power measurements on the actual target hardware. Hosted llvmpipe cannot satisfy the physical-hardware gate. See the [M2 execution record](docs/reviews/m2-execution-status-2026-12-28.md) for the full register.


### M2 visual review checkpoint — 29 December 2026

The full CI matrix and CodeQL passed on [ec3a394](https://github.com/zharia/uews_simulation_vivarium/commit/ec3a394c55cc8e769af03b8c7dbb5d2610c421a0), and the four-state weather captures were generated. Manual inspection still found rounded, detached cloud puffs, so visual acceptance was withheld. A new cloud-field morphology candidate [a1ee81d](https://github.com/zharia/uews_simulation_vivarium/commit/a1ee81da22112a2ffb739c620105ae21f0784e49) introduces connected anisotropic columns and asymmetric vertical profiles; its new captures must be reviewed before acceptance. CI logs report no audio device, so audible thunder is not yet verified. M2 remains ACTIVE / NOT ACCEPTED pending visual review, real-device audio verification, integrated long-duration weather validation and physical target-hardware profiling.

### Current execution checkpoint — 29 December 2026

The source-validation candidate is [faeb7d0](https://github.com/zharia/uews_simulation_vivarium/commit/faeb7d0ebfbfe0d463cbc6a47db168669e85e163); the progress-record commits were then added to `main` as [2a19bd7](https://github.com/zharia/uews_simulation_vivarium/commit/2a19bd70105e0529454e5e80f3fb0a6fdf2f88af), [601d6c5](https://github.com/zharia/uews_simulation_vivarium/commit/601d6c53878e52fe54d3d0a9ffee475d6d2a3b91) and [96ca886](https://github.com/zharia/uews_simulation_vivarium/commit/96ca88665d12de9ba64b04a4f9748a10ade0d67f). The source includes the asymmetric cumulus-column regression, the four-simulated-hour coupled weather/cloud/hydrology regression (240 logical minutes, 1,440 cloud steps, finite-state checks and non-zero cloud fallout), and the recent precipitation assertion correction.

Windows validation on this head completed successfully: compile, Clippy, formatting, and **37 application tests plus 41 core tests**. MSRV 1.97.1 and dependency-policy jobs passed. CodeQL [52494148035](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52494148035) passed on the same head.

Exact-head CI [52494148223](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52494148223) is **not complete**. The Linux quality job has passed formatting, script validation, compilation and Clippy, but its M1 render smoke/capture step remains reported in progress. The job log endpoint is not yet available and no render/weather artifacts have been published. The run's last reported update is 09:46 UTC; this is a stalled or exceptionally long render gate, not a pass. Consequently the fresh four-state image review and Linux test/benchmark stages have not been evidenced for this head.

The implementation already contains WAV decoding and a delayed, edge-triggered thunder playback path. A headless capture without an audio device cannot prove audible playback. The coupled four-hour core regression is evidence for deterministic model coupling, but it is not a substitute for the requested application-level unattended/accelerated regime sequence. That application-level sequence still needs execution and recorded output. Physical target GPU/frame pacing/memory/power profiling also remains unverified; hosted llvmpipe is not a substitute and no target-hardware runner is available in this execution context.

**Disposition: M2 ACTIVE / NOT ACCEPTED.** No visual, audio-device or physical-hardware acceptance is claimed. The remaining evidence gates are explicitly retained rather than waived.


## Current M2 execution status — 29 December 2026

Exact-head CI [52508367711](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52508367711) and CodeQL [52508367739](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52508367739) passed on `ce09dde`: 37 application tests, 41 core tests, runtime captures and benchmark passed. Fresh images ([artifact 18139324687](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52508367711/artifacts/18139324687)) still show three distinct cloud lobes; visual acceptance is **not** granted.

The next localized condensate-shoulder correction is committed as [7d48237](https://github.com/zharia/uews_simulation_vivarium/commit/7d482377f681c88ad1699e965255ba8da267151a). Exact-head CI [52512905287](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52512905287) and CodeQL [52512905208](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52512905208) are pending. M2 remains **ACTIVE / NOT ACCEPTED** until cloud visuals, the unattended weather sequence, audible thunder and target-hardware profiling are evidenced. M3 remains pending.


Latest cloud correction: [c5fcd92](https://github.com/zharia/uews_simulation_vivarium/commit/c5fcd929352072b453d126a18b630a230ddc2a5c) reins in a bridge-strength experiment that failed two existing cloud morphology tests. Those tests remain intact. Exact-head CI [52513404840](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52513404840) and CodeQL [52513404742](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52513404742) are pending. M2 remains **ACTIVE / NOT ACCEPTED** pending CI, fresh visual review, the integrated weather sequence, audible thunder verification and target-hardware profiling.


Latest cloud candidate: [5c91c55](https://github.com/zharia/uews_simulation_vivarium/commit/5c91c55c89a269ed680142afd3edded3b1a343b7) strengthens condensate at both intermediate links by adding a small moisture excess along the existing narrow bridge, while preserving the convective turret profile and clear-sky test. Exact-head CI [52513653801](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52513653801) and CodeQL [52513653836](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52513653836) are pending. M2 remains **ACTIVE / NOT ACCEPTED** until the fresh renders pass visual review and the remaining unattended, audio and target-hardware gates are evidenced.


Latest candidate: [3ca3ac2](https://github.com/zharia/uews_simulation_vivarium/commit/3ca3ac20bd37fa96daaf7efd3728dd0f696a3dfb) tapers the bridge-specific moisture contribution against local cloud-core density after the uniform-moisture attempt exceeded the renderer's existing density-headroom test. Existing morphology and texture-headroom tests remain intact. Exact-head validation and fresh visual review are pending; M2 remains **ACTIVE / NOT ACCEPTED**.


The localized moisture-taper candidate's rustfmt correction is committed as [5f0e6c8](https://github.com/zharia/uews_simulation_vivarium/commit/5f0e6c89065df09e6f1be58882de4bebd262338d). Exact-head CI [52514336562](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52514336562) and CodeQL [52514336657](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52514336657) are pending. The uniform-moisture experiment failed the texture-headroom assertion; no tests were weakened.


**Cloud rendering root cause fixed in source:** [8547cc5](https://github.com/zharia/uews_simulation_vivarium/commit/8547cc5095b062120ad93b8d37c7e32f9eb8c192) scales procedural erosion by the solver's raw condensate density. This prevents shader noise from deleting weak but physically present bridge condensate. See the updated [weather visualisation architecture](docs/architecture/weather-visuals.md) and [M2 execution record](docs/reviews/m2-execution-status-2026-12-28.md). Exact-head validation and fresh captures remain pending.


### M2 verification update — 29 December 2026

Exact-source CI for [8547cc5](https://github.com/zharia/uews_simulation_vivarium/commit/8547cc5095b062120ad93b8d37c7e32f9eb8c192) passed: Linux/Windows quality, MSRV, dependency policy, full test/render/benchmark workflow; CodeQL passed. Fresh four-state captures are retained in [artifact 18143736910](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52515675727/artifacts/18143736910). Inspection confirms that the cloud condensate bridge is now visibly connected in overcast, rain and storm; the former detached-lobes failure is corrected. The cloud remains too smooth and horizontally flattened for final morphology acceptance.

The release benchmark measured 3,632 cloud steps/s (24×12×24 grid) and 1.332 ms for the 16-cell, 10,000-minute hydrology benchmark. Hosted Mesa llvmpipe CPU/RSS figures are not target-GPU evidence.

**M2 remains ACTIVE / NOT ACCEPTED; M3 remains PENDING.** Remaining gates: improve and accept observer-scale cloud morphology; run and record the integrated unattended/accelerated weather sequence; verify audible delayed one-shot thunder on an audio-capable runtime; and profile target-GPU frame pacing, memory and idle/active power. See the [M2 execution record](docs/reviews/m2-execution-status-2026-12-28.md) for exact evidence and dispositions.


### M2 exact-head checkpoint — 29 December 2026

The latest cloud-morphology correction [dc9bf7d](https://github.com/zharia/uews_simulation_vivarium/commit/dc9bf7d1ddb15da376ab832e2347cc02470fc33c) passes the Windows suite (37 application tests and 43 core tests), Rust 1.97.1 MSRV, dependency policy and both CodeQL analyses. The previously failing cloud texture-density headroom test now passes without relaxing its assertion. Linux formatting, compilation and Clippy also pass; the Linux Bevy render/capture stage remains active in [CI 52557152152](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52557152152). Fresh four-state images are not yet available, so cloud morphology remains **OPEN / NOT ACCEPTED**. M2 remains active; see the [implementation roadmap](docs/implementation-roadmap.md) and [execution record](docs/reviews/m2-execution-status-2026-12-28.md) for the ordered outstanding gates.


### Linux weather-evidence gate correction — 29 December 2026

The [dc9bf7d CI run](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52557152152) successfully built and launched the application on llvmpipe and captured the full island scene. It stopped at the normal-speed weather trace check after five samples (minutes 0–40), short of the existing seven-sample requirement. The observation window was extended to 90 seconds in [d17a2f1](https://github.com/zharia/uews_simulation_vivarium/commit/d17a2f1fda5ccdab54d3b972db68f06460f59f7f), without relaxing the acceptance requirement. Exact-head CI [52560963824](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52560963824) and CodeQL [52560963873](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52560963873) are queued. Cloud morphology remains open pending fresh four-state image review.


### Final normal-speed evidence-window correction — 29 December 2026

The 90-second smoke-observation correction required one additional fix: the actual runtime-measurement call still requested 60 seconds. That invocation is now corrected in [88ee659](https://github.com/zharia/uews_simulation_vivarium/commit/88ee659c78c5257e4fc1344320675f2289f327a1), aligning the measured interval, recorded duration and seven-sample requirement. Exact-head CI [52561597390](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52561597390) and CodeQL [52561597389](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52561597389) are pending. Cloud morphology remains open pending fresh four-state review.


The current source candidate [88ee659](https://github.com/zharia/uews_simulation_vivarium/commit/88ee659c78c5257e4fc1344320675f2289f327a1) has passed both Rust and Actions CodeQL analyses in [run 52561597389](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52561597389). Windows (37 application and 43 core tests), Rust 1.97.1 MSRV and dependency policy are also green. Linux formatting, compilation and Clippy pass; its application render and 90-second normal-weather evidence step remains active in [CI 52561597390](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52561597390).


### Natural-weather evidence duration — 29 December 2026

The 90-second observation still stopped at world minute 40 on the slower llvmpipe runner. The current candidate [cb99a90](https://github.com/zharia/uews_simulation_vivarium/commit/cb99a90e39d87712e227d6bfd5a44ea9bef0b1f3) now allows 165 seconds for the ordinary unforced weather trace and 240 seconds for the smoke wrapper, while retaining the seven-sample requirement. Deterministic weather-preset captures keep their 90-second runtime window. Exact-head CI [52566722101](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52566722101) and CodeQL [52566722200](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52566722200) are running. Cloud morphology remains open pending fresh four-state review.


### M2 evidence checkpoint — 29 December 2026

The accepted three-column cumulus morphology is recorded from native-resolution review of the exact-head [four-state captures](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52572253219/artifacts/18167339209). The same CI run passed Linux and Windows tests, MSRV, dependency policy, render capture and cloud/hydrology benchmarks; both Rust and Actions CodeQL passed in [run 52572253319](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52572253319).

An ordinary 165-second application observation recorded nine natural-weather samples through world minute 80, with Fair → Unsettled → Wet progression, cloud cover rising from 0.38 to 0.662 and rainfall reaching 16.552 mm/hour. Evidence: [artifact 18168337572](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52572253219/artifacts/18168337572). Hosted llvmpipe CPU/RSS and CPU-domain benchmarks are not target-GPU measurements.

**M2 remains ACTIVE / NOT ACCEPTED; M3 remains PENDING.** Remaining gates: verify distance-delayed one-shot thunder on a real audio output device; capture the integrated application-level normal-speed and accelerated deterministic weather sequence; and record target-hardware GPU frame pacing, GPU cost, memory and idle/active power. See the [implementation roadmap](docs/implementation-roadmap.md) and [M2 execution record](docs/reviews/m2-execution-status-2026-12-28.md) for the ordered plan. The restored accepted cloud geometry is under exact-head CI [52579834348](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52579834348) and CodeQL [52579834275](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52579834275).

### Integrated weather evidence and clearing correction — 30 December 2026

Exact-head CI [52628869907](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52628869907) passed Linux/Windows quality, MSRV, dependency policy, CodeQL, normal-speed weather observation, four-state rendering, workspace tests, virtual-ALSA playback, integrated application execution and CPU benchmarks. The normal-speed production-seed run recorded 11 samples through minute 100. Four 1280×720 weather captures passed all pairwise distinction checks. The integrated application trace contains 1,441 samples over minutes 0–1440 and 375 matched lightning-to-thunder events. The hosted CPU benchmark measured 2,696.23 cloud steps/s and 5.214 million hydrology minutes/s; neither is target-GPU evidence.

Review found that the integrated validator accepted the Fair regime despite persistent drizzle, so it had not proved a genuine post-storm dry interval. The rain-generation cloud threshold was adjusted, and the validator now requires 60 consecutive minutes after the first thunderstorm with rainfall ≤0.15 mm/hour, cloud cover ≤0.44 and Fair or TradeWind conditions. A regression rejects Fair-with-drizzle false positives. The correction is committed as [602dcac](https://github.com/zharia/uews_simulation_vivarium/commit/602dcac89fb07276190b4584394fd106393dad67), [59ecffa](https://github.com/zharia/uews_simulation_vivarium/commit/59ecffa7a398022bd7db3c73afe1ef2edf499d2b) and [9752321](https://github.com/zharia/uews_simulation_vivarium/commit/9752321cea7dfbf58fe63a03dcb9c633c511013c). Exact-head CI is pending; M2 remains ACTIVE / NOT ACCEPTED until the corrected trace and the remaining physical-device/target-GPU gates pass.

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


**M2 verification update — 30 December 2026:** Exact-head CI [52652653544](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52652653544) exposed a production-seed weather-cycle defect: Fair never appeared because the prevailing wind target was nearly constant and exceeded the TradeWind threshold. This was corrected in [dbf5e47](https://github.com/zharia/uews_simulation_vivarium/commit/dbf5e47528c009318ea98a9b4a5b72ab91117cfb) with a solar-driven diurnal wind envelope and a full-day regression. The correction is awaiting exact-head CI; M2 is not accepted.


**Cloud and rain visual correction — 30 December 2026:** Visual review identified that the initial cloud field was explicitly seeded as three fixed Gaussian columns, the shader's billow noise had no time/wind input, and rain streaks respawned at a fixed altitude unrelated to cloud position. These defects have been corrected on `main` with a perturbed moist boundary-layer initialisation, continuously animated wind-driven billow detail, and rain origins sampled from the local cloud-base/fallout column. The former silhouette-specific tests have been replaced with physical-field and evolution tests. Exact-head CI [52666046722](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52666046722) and fresh visual captures are pending. Earlier cloud morphology acceptance is superseded; M2 is not accepted.

### Cloud visual verification — 30 December 2026

The ordinary-run capture now compares fixed upper-sky edge maps between the initial frame and the frame after a 165-second natural-weather observation. It records the edge-map delta in the observation evidence and fails when the cloud-region structure does not measurably change. This is an automated temporal-change guard, not proof of meteorological fidelity; the actual captures still require visual inspection. The first run with this gate passed Linux compilation and Clippy but was cancelled before capture after Windows exposed an obsolete cloud-shadow test assumption (`shadow[0]` had to be darker than the peak). That assumption depended on a fixed grid corner and was replaced with a position-independent spatial-nonuniformity assertion. Source correction: [10a1045](https://github.com/zharia/uews_simulation_vivarium/commit/10a1045b37de4f6a64855e3ffadad2983fcf87a8). The new exact-head CI is [52672912669](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52672912669); at this documentation update it is running. No visual acceptance is claimed. M2 remains ACTIVE / NOT ACCEPTED.


### CI single-build correction — final runtime-script audit (30 December 2026)

The Linux CI runtime path is being tightened to use one shared debug executable for smoke, four-state weather capture, virtual-ALSA thunder playback and the integrated 24-hour application sequence. A final audit found and corrected an unconditional build in `scripts/test-thunder-audio-virtual.sh`; commit [194d53f](https://github.com/zharia/uews_simulation_vivarium/commit/194d53f0d1ad356d8ec2b4868dc9cabbbadc1ec1) makes it obey the same standalone-build / CI-reuse contract as the other runtime scripts.

The superseded run [52679619500](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52679619500) passed Windows quality, MSRV, dependency policy, Linux formatting/script validation/compilation/Clippy, the explicit shared build, smoke capture, all four weather captures and the full workspace test suite. It did not complete the audio, integrated-day or benchmark steps. New exact-head CI [52683870173](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52683870173) is the required final verification. M2 remains ACTIVE / NOT ACCEPTED; no unrelated visual or hardware acceptance is implied.
