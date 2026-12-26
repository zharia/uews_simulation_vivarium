# Development standards

These standards apply to every application and library in the workspace. They are subordinate to the [Project Mandate](../../PROJECT_MANDATE.md), which defines what may be built.

## Scope gate

Before implementation, read the Project Mandate and the relevant product and visual guides. Every substantial change must improve a defined quality of the ambient-world experience, such as autonomous life, ecological coherence, temporal continuity, atmosphere, quiet discovery, visual craft or unobtrusive operation.

Reject game mechanics, general-purpose physics, player-directed world manipulation, speculative frameworks and unrelated platform features. If scope is ambiguous or conflicts with the mandate, ask the maintainer before proceeding.

## Rust and Cargo

- Use the workspace edition, MSRV, version, licence and repository metadata.
- Keep shared dependency declarations at workspace level.
- Commit `Cargo.lock`; it is mandatory for this application workspace.
- Generate lockfile updates deliberately and review the dependency diff.
- Cargo resolver policy prefers dependency releases compatible with the declared Rust version.
- Prefer small, cohesive crates with explicit public APIs.
- Avoid wildcard dependency versions and unreviewed Git dependencies.
- Document non-obvious invariants and public APIs.
- Do not use `unsafe` without a documented safety argument and focused review.
- Use checked or saturating arithmetic where overflow would violate an invariant.

## Code quality

Run `bash scripts/verify.sh` on Linux/macOS or `scripts/verify.ps1` on Windows. The suite covers formatting, compilation, Clippy, tests, cargo-deny and action pin validation.

Individual commands:

```sh
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace --all-targets
cargo deny check
```

Tests should cover behaviour and invariants, not merely implementation lines. Prefer deterministic tests; avoid wall-clock sleeps and GPU requirements in unit tests. Keep renderer/device integration tests separately identifiable.

## Bevy practices

- Keep Bevy systems small and focused.
- Use ECS components for entity state and resources for world-level state.
- Separate simulation schedules from presentation schedules.
- Do not make simulation correctness depend on frame delta or render cadence.
- Use fixed or explicitly controlled simulation steps for deterministic processes.
- Avoid unnecessary per-frame queries, allocations and asset churn.
- Gate platform-specific integrations behind target-specific modules or features.
- Do not introduce game-engine abstractions or general-purpose physics capabilities beyond the bounded needs of the world.

## Assets and licensing

Every imported asset must have a provenance record in [ASSET_MANIFEST.md](../../assets/ASSET_MANIFEST.md), including source URL, creator, licence, attribution requirements, modifications and local path. Do not commit assets whose redistribution rights are unclear. Prefer documented, reproducible asset-processing steps.

## Procedural assets

Follow the [procedural asset pipeline](../design/procedural-asset-pipeline.md). Every accepted runtime asset requires a schema-conforming `.asset.json` sidecar, reproducible recipe provenance, explicit redistribution approval and matching artifact/recipe hashes. Run `python scripts/validate-assets.py` locally. Never infer output rights from the generator's licence.

GeoMeshy is an offline authoring tool, not a runtime dependency. NeDO-Web-Sim is a research reference, not a browser runtime or physics-engine dependency. Any isolated algorithm port requires a demonstrated visual need, a cheaper-alternative comparison and source-level licence review.

## Dependencies and security

- Review dependency purpose, maintenance, licence and feature footprint before adding it.
- Run `cargo deny check` and resolve actionable advisories.
- Pin external GitHub Actions to full 40-character commit SHAs. CI enforces this.
- Never commit credentials, tokens, private keys, local environment files or personal data.
- Treat downloaded assets and external content as untrusted inputs.
- Review dependency alerts manually; do not enable automatic dependency-update PRs or bots that create branches.
- Reject dependencies that add broad capabilities without a concrete, in-scope requirement.

## Performance

- Establish a baseline before optimisation.
- Profile CPU, GPU, memory, frame pacing and energy use separately.
- Avoid high-frequency polling when event-driven or lower-frequency work is sufficient.
- Provide quality tiers and graceful fallbacks for differing hardware.
- Preserve a low-overhead idle mode suitable for an ambient application.
- Do not trade sustained efficiency for effects whose cost is disproportionate to their contribution to the experience.

## Documentation and releases

Update relevant READMEs, architecture notes, asset records and operational documentation when behaviour or structure changes. Record major architectural choices as ADRs. Substantial feature documentation must state the product rationale and performance implications.

Follow the [release process](release-process.md), maintain `CHANGELOG.md`, and use maintainer-created annotated version tags. No workflow may create branches or tags.
