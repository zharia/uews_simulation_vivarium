# Contributing

Thank you for contributing to Vivarium.

## Read before working

1. Read [AGENTS.md](AGENTS.md) and the binding [Project Mandate](PROJECT_MANDATE.md).
2. Read the [branching policy](docs/development/branching-policy.md).
3. Read the [product design guide](docs/design/product-design-guide.md) and [visual style guide](docs/style/visual-style-guide.md) for experience or presentation work.
4. Read the [architecture overview](docs/architecture/README.md), [development standards](docs/development/standards.md) and [release process](docs/development/release-process.md).

Vivarium is an ambient autonomous-world application and screensaver. It is not a game, general-purpose physics simulator, sandbox or simulation platform. Do not propose or implement features that cross the mandate boundary. If a request appears to conflict with it, ask the maintainer before proceeding.

## Branching

The default and normal working branch is `main`. Work directly on `main`.

**Branches must never be created automatically.** No agent, bot, workflow, script or dependency tool may create a branch or open a pull request. A branch may be created only after the maintainer explicitly authorises its exact name and purpose. See the [branching policy](docs/development/branching-policy.md).

Do not create pull requests unless explicitly requested. Do not enable Dependabot version-update PRs, Renovate PRs or equivalent branch-producing automation.

## Development workflow

Keep changes scoped and explain the in-scope product outcome. For material architectural choices, add or update an ADR. Use coherent commits with conventional prefixes where practical: `feat`, `fix`, `docs`, `refactor`, `test`, `build` and `ci`.

## Required checks

Linux and macOS:

```sh
bash scripts/verify.sh
```

Windows PowerShell:

```powershell
.\scripts\verify.ps1
```

The equivalent individual commands are:

```sh
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace --all-targets
cargo deny check
bash scripts/check-action-pins.sh
```

Changes must not introduce secrets, unexplained unsafe code, unlicensed assets or unrelated generated files.

## Commit hygiene

- Keep commits coherent and descriptive.
- Include source, tests and documentation together when they form one change.
- Do not commit build output, machine-specific configuration or credentials.
- Preserve existing licence and attribution notices.
- Commit `Cargo.lock`; refresh it deliberately with `bash scripts/refresh-lockfile.sh`.
