# Contributing

Thank you for contributing to Vivarium.

## Read before working

1. Read [AGENTS.md](AGENTS.md) and the binding [Project Mandate](PROJECT_MANDATE.md).
2. Read the [product design guide](docs/design/product-design-guide.md) and [visual style guide](docs/style/visual-style-guide.md) for experience or presentation work.
3. Read the [architecture overview](docs/architecture/README.md) and [development standards](docs/development/standards.md).
4. Check existing code and open work to avoid duplicating or contradicting current direction.

Vivarium is an ambient autonomous-world application and screensaver. It is not a game, general-purpose physics simulator, sandbox or simulation platform. Do not propose or implement features that cross the mandate boundary. If a request appears to conflict with it, ask the maintainer before proceeding.

## Development workflow

Work directly on the authorised branch for the task. Do not create branches or pull requests without maintainer direction.

Keep changes scoped and explain the in-scope product outcome. For material architectural choices, add or update an ADR.

Use conventional commit messages where practical: `feat`, `fix`, `docs`, `refactor`, `test`, `build` and `ci`, followed by a scope and imperative summary.

## Required checks

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
cargo check --workspace --all-targets
```

Changes must not introduce secrets, unexplained unsafe code, unlicensed assets or unrelated generated files.

## Commit hygiene

- Keep commits coherent and descriptive.
- Include source, tests and documentation together when they form one change.
- Do not commit build output, machine-specific configuration or credentials.
- Preserve existing licence and attribution notices.
