# RB-01 — Prepare the offline toolchain

## Purpose

Install reproducible native CLI builds for the offline asset-production tools without adding them to Vivarium's Cargo workspace or shipped application.

## Prerequisites

- Git and the Rust toolchain required by each pinned upstream project.
- A working Vivarium development environment.
- The immutable revisions in [toolchain-lock.toml](../toolchain/toolchain-lock.toml).
- A dedicated checkout directory outside the Vivarium repository.

## Checkout and build

The following checks out the exact reviewed revisions. It does not install a floating latest release. Sculta is an optional, separately licensed geometry producer; its GPL-3.0-or-later status is recorded in the toolchain lock and requires the rights review in RB-08/RB-06 when relevant.

```sh
mkdir -p "$HOME/src/vivarium-tools"
cd "$HOME/src/vivarium-tools"

git clone https://github.com/wrong-nebula/rootcause.git
git -C rootcause checkout 3c993c50bb1ac86576d937660b1fc7a65131b9a1
cargo build --release --manifest-path rootcause/Cargo.toml -p rootcause-cli

git clone https://github.com/wrong-nebula/sculta.git
git -C sculta checkout 6b63c235f32a2a57ebeb0b914f04cd6b4e669208
cargo build --locked --release --manifest-path sculta/Cargo.toml -p sculta-cli

git clone https://github.com/wrong-nebula/hullyeah.git
git -C hullyeah checkout 8f1f97c746dcc5f4b2a5a5c859e2705a7d86d4ec
cargo build --release --manifest-path hullyeah/Cargo.toml -p hullyeah-cli

git clone https://github.com/wrong-nebula/bonedry.git
git -C bonedry checkout d9e347466d24891163e0ead9c23fe6a5d262b4a3
cargo build --release --manifest-path bonedry/Cargo.toml -p bonedry-cli

git clone https://github.com/wrong-nebula/jolteon.git
git -C jolteon checkout 69f0825a118a519257e09b38261cd80d39f4ec34
cargo build --release --manifest-path jolteon/Cargo.toml -p jolteon-cli --bin jolteon
```

If a build fails, preserve the complete error output and tool revision. Do not silently switch to an unpinned release or change Vivarium's dependencies to work around an upstream build issue.

## Add binaries to the current shell

```sh
export PATH="$HOME/src/vivarium-tools/rootcause/target/release:$HOME/src/vivarium-tools/sculta/target/release:$HOME/src/vivarium-tools/hullyeah/target/release:$HOME/src/vivarium-tools/bonedry/target/release:$HOME/src/vivarium-tools/jolteon/target/release:$PATH"
```

Verify the expected binaries resolve to these checkouts:

```sh
command -v rootcause
command -v sculta
command -v hullyeah
command -v bonedry
command -v jolteon
rootcause --help
sculta --help
hullyeah --help
bonedry --help
jolteon --help
```

Record OS, architecture, Rust version, checkout paths, tool revisions and build results in task evidence. Do not commit tool binaries or target directories.

## MCP

Native CLI is the standard interface for runbooks. MCP may be enabled as a local authoring convenience when an agent workflow materially benefits from it, but it must use the same pinned native binary. Do not make MCP configuration a prerequisite for ordinary asset generation, and never ship an MCP server with Vivarium.

## Recovery

- Confirm the checkout SHA with `git rev-parse HEAD`.
- Rebuild only the affected CLI using the commands above.
- Keep each upstream repository's build artifacts isolated from Vivarium.
- If the pinned revision no longer builds on the supported host, record the exact failure and use RB-07 to review a new revision; do not change the pin ad hoc.
