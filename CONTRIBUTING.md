# Contributing

Thank you for contributing to Vivarium.

## Before changing code

1. Read the [architecture overview](docs/architecture/README.md) and [development standards](docs/development/standards.md).
2. Check existing code and open work to avoid duplicating or contradicting current direction.
3. Keep changes scoped and explain the user-visible or architectural outcome.
4. For material architectural choices, add or update an ADR.

## Development workflow

Work directly on the authorised branch for the task. Do not create branches or pull requests without maintainer direction.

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
