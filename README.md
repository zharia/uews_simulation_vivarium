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

**M1 — First rendered tropical-island vertical slice: ACTIVE / NOT ACCEPTED.** The M1 base landform now comes from the pinned RootCause CLI, not a hand-authored terrain generator or a runtime procedural dependency.

The recipe `assets/recipes/m1-tropical-island.rcp` evaluates the [`wrong-nebula/rootcause`](https://github.com/wrong-nebula/rootcause) engine's `01_tropical_moist` biome at seed 42. The generation workflow verifies byte-identical R16 output across repeated runs and commits the normalized 129×129 heightfield plus provenance to `assets/generated/rootcause/m1/`. The Bevy application embeds this static source field and applies its own irregular island outline, coastal shelf, beach, ocean and material transitions. No RootCause crate or executable is present in the app's Cargo graph or startup path. The island footprint has now been reduced to approximately 11 × 8 m (rather than 24 × 17 m), retaining a small offshore landform and substantially more surrounding ocean in the fixed observer composition. Its horizontal footprint is reduced and the vertical scale is rebalanced to 1.0 with a −0.59 m translation, preserving the −1.12 m ocean datum while moderating world-space slopes. A regression test bounds the island's maximum diameter to 12 m and 5% of the ocean plane width.

The CLI export proof succeeded at pinned RootCause revision `3c993c50bb1ac86576d937660b1fc7a65131b9a1`. It produced a 84,976-vertex, 121,648-triangle tropical-moist terrain tile with 65.54 m source relief, 40.16° maximum slope and 1,420 generated ecological instances. The six-view lookdev and terrain diagnostics are retained in [artifact 17982248492](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52126566595/artifacts/17982248492). That tile is a source field, not the finished island.

Application integration is committed on `main`; the RootCause library was removed from `apps/vivarium/Cargo.toml` and the lockfile was reconciled. The current source includes a bilinear R16 sampler and regression tests for asset dimensions, normalisation, provenance and island-scale relief. The current compact-footprint candidate reduces vertical relief and offsets the landform to preserve the ocean datum. The first fresh Bevy application capture is now available from [CI run 52132919314](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52132919314) ([render artifact](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52132919314/artifacts/17985922646)). Linux build, runtime smoke/capture and all-target tests passed, as did Windows compilation, Clippy and all-target tests, Rust 1.97.1 MSRV, dependency policy and CodeQL. The maintainer has explicitly approved the `2d67ead` render's compact miniature-world composition, soft relief, sandy rim, green upland and expansive blue negative space. The earlier internal rejection of that composition is superseded and retained only as review history. A closer-camera experiment was rejected without changing the approved composition: it reduced observer distance by one third (a 1.5× projected scale increase) and therefore compromised the intended miniature-world balance. The original camera values have been restored in `53dc4317f19ec4c53e141809c22a0d03f53d2b38`; exact-head CI and CodeQL are running. M1 remains ACTIVE while the remaining material/scene acceptance items are evaluated; M2 has not started. The current terrain-material candidate (`cd17d207349e79ea42fedf930305f7b20a6f5c68`) retains six tonal groups, softens transitions with smoothstep interpolation and reduces the blend to 0.30. Its replacement exact-head CI [52152018697](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52152018697) has passed Linux workspace compilation and Clippy, Windows compilation/Clippy/tests, MSRV and dependency policy; the Linux Bevy application build is in progress. Replacement CodeQL [52157730273](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52157730273) completed successfully for both Rust and Actions analysis. CI [52157730263](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52157730263) has passed Linux compilation and Clippy, Windows compilation/Clippy/tests, MSRV and dependency policy; its Linux Bevy build/smoke/capture step remains in progress, with artifact upload and Linux all-target tests still pending. The workflow API has not exposed updated job logs or a rendered artifact, so the 0.30 candidate remains unreviewed. M1 is not accepted. The prior candidate run 52149710053 was cancelled before capture. The preceding six-band / 0.38 render is the latest inspected material baseline ([artifact 17989419881](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52144441788/artifacts/17989419881)). See the [M1 visual-review dossier](docs/reviews/m1-visual-review.md) for the acceptance rubric and current evidence.
## Simulation methods and composition

The [Simulation Methods and Practices Register](docs/design/simulation-methods-and-practices.md) is the canonical guide to how Vivarium's world model is composed and which established simulation methods have been adopted, planned, conditionally accepted or rejected. It covers pattern-oriented modelling, ODD model descriptions, verification and validation, deterministic and seeded processes, fixed-step and multirate scheduling, spatial heterogeneity, ecological feedback, bounded organism behaviour, succession, disturbance and performance-conscious verification. It explicitly distinguishes accepted design policy from implemented and verified capability; consult the roadmap for the active implementation sequence.

## Dynamic weather and environmental systems

Weather is a first-class part of Vivarium's living world, not a cosmetic sky preset. Its design covers evolving atmospheric conditions, spatially localised tropical phenomena, shared wind, clouds, showers, thunderstorms, fog, seasonal tendencies and persistent consequences for rainfall, soil moisture, runoff, ocean conditions, vegetation and inhabitants. The [Weather and Environmental Systems Specification](docs/design/weather-and-environmental-systems.md) is the canonical design authority. These are design goals, not claims of completed runtime implementation; the roadmap governs delivery.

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

Vivarium remains in M1: the first rendered tropical-island vertical slice. The compact continuous coastal mesh, pinned RootCause-backed upland source, ocean, atmosphere and fixed observer are implemented. The maintainer-approved miniature-world composition remains the visual reference: restrained island scale, soft relief, pale sandy rim, green upland and expansive blue negative space.

**Current application candidate:** six-band terrain shader with smoothstep-softened transitions and 0.30 blend (`cd17d207349e79ea42fedf930305f7b20a6f5c68`), with window/fullscreen operation and a sustained-render acceptance harness. The fresh candidate render from [CI 52157730263](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52157730263) ([artifact 17995483979](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52157730263/artifacts/17995483979)) has now been inspected against the approved six-band / 0.38 baseline ([artifact 17989419881](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52144441788/artifacts/17989419881)). The candidate softens the conspicuous dark tonal discontinuity on the upland while retaining the approved compact island, sandy rim, broad blue negative space and fixed camera. Linux build, render smoke, 60-second observation, second-frame verification and all-target tests passed; the Linux app tests passed 16/16 and core tests 2/2. Windows compilation, Clippy and tests, Rust 1.97.1 MSRV, dependency policy and CodeQL also passed. The software-rendered llvmpipe observation reported 274.05% CPU relative to one logical CPU and maximum RSS 511,292 KiB; these are not target-GPU performance measurements. The successful artifact contains the PNG but omitted the runtime JSON despite the smoke script generating it. This publication defect is being corrected: `af542fb` writes telemetry to the ignored workspace target directory and validates it; `d7f34a1` verifies and uploads that path. Replacement CI [52160419747](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52160419747) rendered successfully but exposed a host/container workspace-path mismatch in the evidence verification step; its Linux tests were consequently skipped. The JSON was generated and validated inside the container, but the upload still contained only the PNG. Workflow commit `3f1b6d0` corrects verification to use the container's `$GITHUB_WORKSPACE` and the artifact path relative to the workspace; the next exact-head run must verify two-file publication and complete Linux tests. M1 remains ACTIVE / NOT ACCEPTED pending corrected artifact verification, maintainer desktop review, real window/fullscreen checks and target-hardware performance evidence. M2 has not started.

The [M1 Visual Review Dossier](docs/reviews/m1-visual-review.md) records the inspected render, maintainer-approved visual direction, camera comparison, evidence and acceptance rubric. The [Implementation Roadmap](docs/implementation-roadmap.md) remains authoritative for milestone order.

## License

Unless a file or asset states otherwise, project source is licensed under [Apache License 2.0](LICENSE).

**Review correction (2026-12-27):** an earlier directional-light Euler-angle diagnosis was incorrect and has been withdrawn. The implementation uses an explicit downward sunlight-travel vector and tests the transformed local -Z direction. The fresh 2d67ead render confirms a lit, coherent scene and has been explicitly approved by the maintainer as visually gorgeous. The earlier negative composition assessment is retained as internal reviewer feedback, not the acceptance decision. The closer-camera experiment was rejected and the approved framing restored. The first active-shader render was technically successful but too posterised; its six-band / 0.38-blend refinement is under exact-head review.



## Current M1 execution audit

The current exact-head verification and material-source assessment are recorded in the [M1 execution audit](docs/reviews/m1-execution-audit-2026-12-27.md). It distinguishes completed cross-platform/source checks from the still-pending Linux rendered capture, Linux tests, native desktop validation and target-hardware performance evidence. The prior six-band / 0.38 image remains a baseline; it is not the unrendered six-band / 0.30 candidate.


**Latest M1 verification note (27 December 2026):** the 0.30 smoothstep candidate has a fresh 1280×720 render and visual comparison. CI [52157730263](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52157730263) passed all gates; the artifact's missing telemetry file was subsequently corrected. CI [52162648803](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52162648803) proved that both PNG and runtime JSON are now produced and uploaded ([two-file artifact](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52162648803/artifacts/17997613682)), but failed at a redundant host-shell path check before Linux tests. Workflow commit `5389673` removes that invalid check and makes two-file artifact upload mandatory (`if-no-files-found: error`). A fresh run is required to close the automated gate. M1 remains ACTIVE / NOT ACCEPTED; real-desktop window/F11 behaviour, target-GPU performance and final visual acceptance remain open.
