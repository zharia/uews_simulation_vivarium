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

**M1 — First rendered tropical-island vertical slice: ACTIVE / NOT ACCEPTED.** The exact-head render from source `702ebee5d1c4d29c90510786cadf3ad355124ad4` was inspected at 1280×720 and rejected: exposure and broad material separation were satisfactory, but the interior still read as a smooth dome, the beach was visually uniform, and the terrain lacked convincing landform structure.

The 256 × 64 sculpted-relief candidate in source `d38cb078a6de30363a3c0b269cc3b941b34914eb` was validated in exact-head run `52044187798` (head `4eedb4832b1228c92dd52999ba66c78f29f029be`). Its 1280×720 render, artifact [17950391498](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52044187798/artifacts/17950391498), was inspected and rejected: the interior still reads as a radial mound, the beach is nearly uniform, and a hard shadow patch and angular shoreline inset detract from the composition.

Source review found that the base height profile and its regression test explicitly preserved the dome. Commit `565f63dd3a608f638ede06088a31f305703eabea` replaces it with a broad, low upland platform and continuous beach ramp, updates the terrain invariant, and strengthens bounded sand variation. The exact-head render was then rejected because the capture contained only a uniform tan frame: the smoke check had mistaken pixel variance for a complete scene. Commit `12659044c15b5a8574070634c4893b6de8f6342b` now requires visible sky, ocean, sand and vegetation before accepting a capture. This is a new candidate awaiting exact-head validation, not an accepted visual result.

- Rejected earlier baseline: [run 52039546076](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52039546076), artifact [17948382949](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52039546076/artifacts/17948382949), source `702ebee`.
- Rejected sculpted-relief render: [run 52044187798](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52044187798), artifact [17950391498](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52044187798/artifacts/17950391498).
- Rejected platform candidate CI: [run 52046358995](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52046358995), passed; its render artifact [17951271245](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52046358995/artifacts/17951271245) was rejected as an incomplete scene capture.
- Fresh capture-gate CI: [run 52048514026](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52048514026), queued.
- The workflow publishes the image immediately after smoke capture and before the unchanged all-target test suite; the test gate remains mandatory.

The [M1 visual review dossier](docs/reviews/m1-visual-review.md) records rejected evidence, candidate changes and acceptance criteria. The [implementation roadmap](docs/implementation-roadmap.md) governs milestone order. M2 has not started.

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

These are external developer tools, not Vivarium runtime dependencies. Bevy remains the final asset-import and presentation gate; Vivarium owns weather, ecology and behaviour. RootCause's tropical/mangrove/coastal catalogue is promising but must pass an island-specific compatibility proof. Sculta complements RootCause rather than competing with it: RootCause generates natural environments; Sculta produces designed hard-surface and parametric geometry. Sculta is optional per asset, not excluded or superseded. Its upstream GPL-3.0-or-later licence requires a separate tool-distribution and asset-rights review; it does not justify erasing its distinct capability. GeoMeshy is superseded as the preferred natural-world generator.

See the [procedural asset pipeline](docs/design/procedural-asset-pipeline.md), [toolchain register](docs/toolchain/README.md), [pinned toolchain revisions](docs/toolchain/toolchain-lock.toml), [runbooks](docs/runbooks/README.md), [asset metadata schema](assets/schemas/asset-metadata.schema.json) and [asset provenance register](assets/ASSET_MANIFEST.md). Validate records locally with:

```sh
python scripts/validate-assets.py
```

No generated production assets or completed Bevy tool integrations are claimed yet. The pipeline, reviewed pins and acceptance contracts are documented; actual compatibility remains milestone-gated.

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

Vivarium remains in M1: the first rendered tropical-island vertical slice. The deterministic coastal heightfield, conforming vegetated upland, ocean, atmosphere and fixed observer are implemented. The first exact-head render has been inspected and rejected for insufficiently sculpted terrain. A second terrain-art-direction pass is now in CI.

**Current application candidate:** `5e621c57e6770ba9be2a787c147e6a8bbfd257f4`, with the stricter scene-capture gate in `12659044c15b5a8574070634c4893b6de8f6342b`. The preceding exact-head candidate `4eedb483` passed CI and CodeQL, but its 1280×720 render [artifact 17950391498](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52044187798/artifacts/17950391498) was rejected after visual inspection. The new candidate removes the enforced radial dome, establishes a broad upland platform, preserves the beach-to-waterline ramp, and strengthens bounded sand variation. The previous render artifact [17951271245](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52046358995/artifacts/17951271245) was rejected as an incomplete scene frame. The capture script now requires sky, ocean, sand and vegetation pixels. Exact-head CI [52048514026](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52048514026) passed, and its image [artifact 17952346149](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52048514026/artifacts/17952346149) was inspected: the scene layers are present, but hard directional shadows overwhelm the upland. Commit `5e621c57e6770ba9be2a787c147e6a8bbfd257f4` disables cast shadows for the M1 composition. Its exact-head CI [52050787274](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52050787274) is running; the next render remains the acceptance gate. M1 remains ACTIVE / NOT ACCEPTED; M2 has not started.

The [M1 Visual Review Dossier](docs/reviews/m1-visual-review.md) records the experiments, evidence and acceptance rubric. The [Implementation Roadmap](docs/implementation-roadmap.md) remains authoritative for milestone order.

## License

Unless a file or asset states otherwise, project source is licensed under [Apache License 2.0](LICENSE).

**Review correction (2026-12-27):** an earlier directional-light Euler-angle diagnosis was incorrect and has been withdrawn. The current implementation uses an explicit downward sunlight-travel vector and tests the transformed local -Z direction. This removes ambiguity but does not establish the cause of the earlier dark render. A fresh lit capture from the current source remains mandatory; M1 is NOT ACCEPTED.

