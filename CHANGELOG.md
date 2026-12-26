# Changelog

All notable changes to Vivarium are documented here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and project releases use [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- Offline procedural asset-production workflow, GeoMeshy evaluation guidance and an accepted tooling/provenance architecture decision.
- Machine-readable per-asset provenance schema and SHA-256 validation utility.
- Explicit NeDO-Web-Sim research-only guidance; no additional runtime or physics-engine dependency.
- Initial multi-application Rust workspace with a Bevy desktop application and engine-independent core crate.
- Binding project mandate, product design guide and visual style guide.
- Agent instructions and strict single-main branching policy.
- Cross-platform CI, dependency auditing, CodeQL scanning and release packaging workflows.
- Asset provenance register and reproducible development scripts.

### Changed
- Repository documentation now defines the autonomous ambient-world product boundary.

### Security
- Dependency and code-scanning workflows added; GitHub repository-level secret protection settings require maintainer verification.
