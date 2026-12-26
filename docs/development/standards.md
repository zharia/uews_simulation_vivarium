# Development standards

These standards apply to every application and library in the workspace.

## Rust and Cargo

- Use the workspace edition, MSRV, version, licence and repository metadata.
- Keep shared dependency declarations at workspace level.
- Commit `Cargo.lock` because this workspace contains applications.
- Prefer small, cohesive crates with explicit public APIs.
- Avoid wildcard dependency versions and unreviewed Git dependencies.
- Document non-obvious invariants and public APIs.
- Do not use `unsafe` without a documented safety argument and focused review.
- Use checked or saturating arithmetic where overflow would violate an invariant.

## Code quality

Before integrating a change, run:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
cargo check --workspace --all-targets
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

## Assets and licensing

Every imported asset must have a provenance record including source URL, creator, licence, attribution requirements, modifications and local path. Do not commit assets whose redistribution rights are unclear. Prefer documented, reproducible asset-processing steps.

## Dependencies and security

- Review dependency purpose, maintenance, licence and feature footprint before adding it.
- Run `cargo deny check` when the tool is installed and resolve actionable advisories.
- Never commit credentials, tokens, private keys, local environment files or personal data.
- Treat downloaded assets and external content as untrusted inputs.
- Review automated dependency updates rather than merging them blindly.

## Performance

- Establish a baseline before optimisation.
- Profile CPU, GPU, memory, frame pacing and energy use separately.
- Avoid high-frequency polling when event-driven or lower-frequency work is sufficient.
- Provide quality tiers and graceful fallbacks for differing hardware.
- Preserve a low-overhead idle mode suitable for an ambient application.

## Documentation

Update relevant READMEs, architecture notes, asset records and operational documentation when behaviour or structure changes. Record major architectural choices as ADRs.
