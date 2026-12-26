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
docs/development/              Workflow, security and release policies
docs/style/                    Visual art direction
scripts/                       Reproducible local development commands
.github/workflows/             CI, CodeQL, lockfile and release automation
AGENTS.md                      Mandatory agent instructions
PROJECT_MANDATE.md             Binding product boundary
```

Applications live under `apps/`; reusable libraries live under `crates/`. Domain logic should remain independent of Bevy wherever practical. Additional applications or crates require a concrete, in-scope purpose.

## Visual identity

Vivarium's visual identity is **refined stylised naturalism**: an illustrated tropical world with sculpted organic forms, material-aware cel-shading, painterly colour, atmospheric depth and restrained continuous animation. The [Visual Style Guide](docs/style/visual-style-guide.md) is the canonical design and rendering standard. It defines the palette, tonal treatment, material-specific shading, composition, lighting, animation language, asset review and visual acceptance criteria. The implementation roadmap determines when these standards are applied; the current M0 baseline task remains unchanged.

## Simulation methods and composition

The [Simulation Methods and Practices Register](docs/design/simulation-methods-and-practices.md) is the canonical guide to how Vivarium's world model is composed and which established simulation methods have been adopted, planned, conditionally accepted or rejected. It covers pattern-oriented modelling, ODD model descriptions, verification and validation, deterministic and seeded processes, fixed-step and multirate scheduling, spatial heterogeneity, ecological feedback, bounded organism behaviour, succession, disturbance and performance-conscious verification. It explicitly distinguishes accepted design policy from implemented and verified capability; consult the roadmap for the active implementation sequence.

## Dynamic weather and environmental systems

Weather is a first-class part of Vivarium's living world, not a cosmetic sky preset. Its design covers evolving atmospheric conditions, spatially localised tropical phenomena, shared wind, clouds, showers, thunderstorms, fog, seasonal tendencies and persistent consequences for rainfall, soil moisture, runoff, ocean conditions, vegetation and inhabitants. The [Weather and Environmental Systems Specification](docs/design/weather-and-environmental-systems.md) is the canonical design authority. These are design goals, not claims of completed runtime implementation; the roadmap governs delivery.

## Procedural assets and provenance

Vivarium uses an offline, reproducible asset-production pipeline. GeoMeshy is the preferred procedural mesh-generation tool to evaluate; it is not a runtime dependency. Accepted assets carry a machine-readable `.asset.json` provenance sidecar, including source recipe, generator version, seed, parameters, licence and SHA-256 hashes.

See the [procedural asset pipeline](docs/design/procedural-asset-pipeline.md), [asset metadata schema](assets/schemas/asset-metadata.schema.json) and [asset provenance register](assets/ASSET_MANIFEST.md). Validate records locally with:

```sh
python scripts/validate-assets.py
```

For articulated assets, [BoneDry](https://github.com/wrong-nebula/bonedry) is the preferred candidate for offline rigging, skinning, IK, procedural animation authoring and animated GLB export. Bevy plays accepted clips; Vivarium retains authority over behaviour. BoneDry is not a Cargo or runtime dependency, and its integration remains gated on a pinned build, independent GLB validation and an actual Bevy playback test. The [Character Rigging and Animation specification](docs/design/character-rigging-and-animation.md) defines the workflow.

No generated production assets are claimed to exist yet; the pipeline and acceptance contract are established first.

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
sudo apt-get install libasound2-dev libudev-dev pkg-config libx11-dev libxi-dev libxkbcommon-dev libwayland-dev
```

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

- Linux, Windows and macOS quality matrix.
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
| [Weather and Environmental Systems](docs/design/weather-and-environmental-systems.md) | Atmospheric model, weather phenomena, environmental consequences, hydrology and validation |
| [Architecture](docs/architecture/README.md) | System boundaries and architectural invariants |
| [Development Standards](docs/development/standards.md) | Rust, Bevy, testing, performance and asset standards |
| [Repository Settings](docs/development/repository-settings.md) | GitHub administration and security checklist |
| [Release Process](docs/development/release-process.md) | Versioning, changelog and packaging |
| [Asset Manifest](assets/ASSET_MANIFEST.md) | Asset ownership, licensing and provenance |
| [Procedural Asset Pipeline](docs/design/procedural-asset-pipeline.md) | Offline generation, validation, optimisation and provenance |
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

Vivarium is in its foundation stage. The repository establishes a multi-application Rust workspace, a Bevy desktop application entry point, an engine-independent core library, product and visual design constraints, agent instructions, CI and security/release workflows.

The tropical island, autonomous inhabitants, environmental systems, persistence and finished presentation remain design goals—not completed features. They will be developed incrementally within the mandate.

## License

Unless a file or asset states otherwise, project source is licensed under [Apache License 2.0](LICENSE).
