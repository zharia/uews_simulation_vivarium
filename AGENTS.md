# Instructions for coding agents

Before inspecting, planning or changing this repository, read [PROJECT_MANDATE.md](PROJECT_MANDATE.md) in full.

The mandate is binding. Vivarium is an ambient autonomous-world desktop application / screensaver, not a game, general-purpose physics simulator, sandbox, editor, research platform or online world. Do not expand the product beyond that boundary.

Also follow:
- [Branching policy](docs/development/branching-policy.md)
- [Product design guide](docs/design/product-design-guide.md)
- [Visual style guide](docs/style/visual-style-guide.md)
- [Architecture](docs/architecture/README.md)
- [Development standards](docs/development/standards.md)
- [Procedural asset pipeline](docs/design/procedural-asset-pipeline.md)
- [Release process](docs/development/release-process.md)

## Absolute branch rule

**Never create a branch automatically. Ever.** No agent, script, workflow, bot, dependency updater or other automation may create a branch, whether for convenience, isolation, a pull request, a release or a dependency update.

Use the existing `main` branch directly unless the maintainer explicitly authorises a specific named branch for a specific task. Do not infer authorisation. Do not create pull requests unless explicitly requested. Do not install or enable automation that opens pull requests or creates branches.

The only branch creation authority is an explicit instruction from the maintainer. If work cannot proceed on `main` and no such instruction exists, stop and ask.

## Scope and implementation

For every substantial feature, identify the in-scope ambient-world quality it improves, assess idle resource cost, and prefer the smallest adequate implementation. If a request conflicts with the mandate or materially broadens scope, stop and ask the maintainer before proceeding.

Update documentation with meaningful implementation changes. Do not claim tests or validation passed unless they were actually run and their results were observed. Never commit secrets, generated build output or assets without provenance and redistribution rights.
