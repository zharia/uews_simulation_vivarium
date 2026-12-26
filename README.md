# Vivarium

**Life, unfolding.**

Vivarium is a framework for building persistent, autonomous 3D worlds: environments that continue to evolve independently of an observer. The first application is a desktop ambient-world experience, inspired by the spirit of classic autonomous screensavers but built with modern real-time 3D technology.

The repository is a Rust workspace designed to host multiple applications and reusable libraries.

## Repository layout

```text
apps/
  vivarium/              Primary Bevy desktop application
crates/
  vivarium-core/          Engine-independent domain primitives
docs/
  architecture/           System architecture and design decisions
  development/            Engineering and repository standards
.github/
  workflows/              Continuous integration
```

Applications live under `apps/`; reusable libraries live under `crates/`. Keep domain logic independent of Bevy wherever practical. Bevy-facing adapters belong in application or integration crates, not in the domain core.

## Getting started

### Requirements

- Rust stable toolchain (minimum supported Rust version: 1.97.1).
- Native development libraries required by Bevy for your operating system and enabled windowing/audio backends.
- A graphics driver supporting the selected Bevy renderer.

Install Rust using [rustup](https://rustup.rs/). Consult the [Bevy setup guide](https://bevy.org/learn/quick-start/getting-started/setup/) for platform-specific dependencies.

### Build and run

```sh
cargo check --workspace
cargo test --workspace
cargo run -p vivarium
```

For faster iteration, the development profile enables modest optimisation for the application and full optimisation for dependencies.

## Workspace commands

| Purpose | Command |
|---|---|
| Format check | `cargo fmt --all -- --check` |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings` |
| Test | `cargo test --workspace --all-targets` |
| Check | `cargo check --workspace --all-targets` |
| Run desktop app | `cargo run -p vivarium` |
| Audit dependencies | `cargo deny check` |

## Engineering principles

- **World before presentation:** simulation state and rules must not depend on rendering cadence.
- **Determinism where useful:** simulation steps should be testable independently of wall-clock time and frame rate.
- **Modular applications:** each application has a clear purpose and entry point; shared capabilities belong in libraries.
- **Measured performance:** profile before optimising; avoid unnecessary per-frame work and heavyweight background activity.
- **Explicit dependencies:** review dependency changes and keep dependency resolution reproducible.
- **Quality gates:** formatting, linting, tests and security/dependency checks run in CI.
- **Asset provenance:** every non-original asset must have documented source, licence and attribution.

## Documentation

- [Architecture](docs/architecture/README.md)
- [Development standards](docs/development/standards.md)
- [Contributing](CONTRIBUTING.md)
- [Security policy](SECURITY.md)
- [Architecture decision record template](docs/architecture/decisions/0000-template.md)

## Project status

The repository foundation is being established. The first milestone is a reproducible, multi-application Rust workspace and CI baseline. The simulation architecture, world model, rendering pipeline and first environment will be developed as explicit, reviewable increments.

## License

Unless a file or asset states otherwise, project source is licensed under [Apache License 2.0](LICENSE).
