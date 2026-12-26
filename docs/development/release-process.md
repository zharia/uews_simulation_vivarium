# Release process

## Versioning

Vivarium uses Semantic Versioning for the application and workspace:

- **MAJOR**: incompatible persisted-world format or user-facing configuration changes.
- **MINOR**: backward-compatible ambient-world capabilities or environment additions.
- **PATCH**: fixes, performance improvements and compatible refinements.

The workspace version in the root `Cargo.toml` is the canonical source version. Keep application and library package versions aligned unless an ADR records a deliberate reason to diverge.

## Changelog

Maintain `CHANGELOG.md` using the Keep a Changelog structure. During development, add user-visible changes under `Unreleased`. Before a release, move those entries into a versioned section and record the release date.

Do not list internal commits unless they materially affect users, operators or contributors.

## Release authorisation

Only the maintainer may authorise and create a version tag. Use an annotated tag named `vX.Y.Z` pointing at the intended commit on `main`.

Creating a tag is a deliberate release action. No workflow or agent may create tags, branches or releases automatically.

The release workflow runs only after a maintainer-created `v*` tag is pushed. It builds platform binaries and attaches archives to a GitHub Release. It does not modify source, push commits, create tags or create branches.

## Pre-release checks

Run:

```sh
./scripts/verify.sh
cargo package --workspace --locked --no-verify
```

Review:
- CI results for Linux, Windows and macOS.
- CodeQL and dependency audit findings.
- Changelog completeness.
- Asset provenance and redistribution permissions.
- Persistence compatibility and migration notes, if persisted formats exist.
- Application startup and shutdown on supported platforms.

## Packaging

The release workflow produces platform-specific archives:
- Linux x86_64: `.tar.gz`
- Windows x86_64: `.zip`
- macOS: `.tar.gz`

Archives contain the application executable. When runtime assets are introduced, the packaging manifest must be updated to include only the required, licensed assets and configuration defaults.

## Rollback

Do not rewrite or move a published version tag. Publish a corrective patch release. If a release is withdrawn, mark the GitHub Release as withdrawn and document the reason in the changelog.
