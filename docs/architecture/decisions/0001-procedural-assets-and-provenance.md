# ADR-0001: Offline procedural assets and verifiable provenance

- **Status:** Superseded by [ADR-0004](0004-offline-world-asset-toolchain.md)
- **Date:** 2026-12-26
- **Decision owners:** Vivarium maintainers

**Historical note:** This record established the provenance contract and the initial GeoMeshy evaluation direction. The preferred generator and specialist-tool composition were subsequently revised after review of RootCause, Hullyeah, BoneDry and Jolteon. The provenance requirements remain in force.

## Context

The initial tropical-island environment needs coherent families of natural forms rather than a collection of unrelated stock meshes. Procedural generation can provide controlled variation and reproducible iteration, but generated binaries without source recipes, input records and rights information are difficult to maintain or safely redistribute.

GeoMeshy is a Rust-based offline procedural modelling toolkit with declarative geometry and scripting workflows, deterministic generation and GLB export. NeDO-Web-Sim explores GPU deformable simulation, but its JavaScript/WebGPU integration does not match Vivarium's Rust/Bevy desktop runtime.

The Project Mandate requires a focused ambient-world experience, bounded models, low idle resource use and no speculative general-purpose frameworks.

## Decision

1. Adopt an offline procedural asset-production workflow, initially evaluating GeoMeshy as the preferred mesh-generation tool.
2. Keep GeoMeshy external to the Rust workspace and shipped runtime. Do not vendor it or add a runtime Cargo dependency.
3. Treat source recipes, pinned generator versions, seeds and parameters as reproducibility inputs.
4. Require a per-asset `.asset.json` sidecar conforming to the repository schema. Record artifact and recipe SHA-256 digests, source/input provenance, licensing, modifications and technical metadata.
5. Maintain `assets/ASSET_MANIFEST.md` as the human-readable register; sidecars are the authoritative per-asset records.
6. Validate sidecars and artifact/recipe hashes in local verification and CI.
7. Retain NeDO-Web-Sim as a research reference only. Consider isolated algorithm ports only for demonstrated visual requirements after comparing cheaper shader and kinematic alternatives.

## Alternatives considered

- **Hand-authored or sourced assets only:** viable for individual hero assets, but less effective for coherent, parameterised families and reproducible natural variation.
- **GeoMeshy as a runtime dependency:** rejected because asset generation is an offline production concern and would unnecessarily couple the application to a content tool.
- **A new in-house general-purpose asset framework:** rejected as premature scope expansion.
- **NeDO-Web-Sim integrated wholesale:** rejected because it introduces a second language/runtime and renderer architecture, while its physical simulation capability is not itself an ambient-world requirement.
- **Untracked generated binaries:** rejected because they obscure provenance, reproducibility and redistribution rights.

## Consequences

- The repository gains a repeatable path from procedural recipe to validated Bevy asset.
- Asset acceptance now requires technical and provenance review.
- The schema and validator add a small maintenance responsibility, but avoid introducing a runtime dependency.
- Generated output rights must be assessed independently from the generator's own licence.
- The first implementation establishes the pipeline and validation contract; it does not claim that any production meshes have already been generated or accepted.

## References

- [GeoMeshy](https://github.com/LucasLuchetta/GeoMeshy) — MIT-licensed procedural mesh toolkit; verify the exact release and all input/output rights when used.
- [NeDO-Web-Sim](https://github.com/scottstts/NeDO-Web-Sim) — Apache-2.0 project; research reference for WebGPU deformable simulation.
- [Procedural asset production and provenance](../../design/procedural-asset-pipeline.md)
- [Asset metadata schema](../../../assets/schemas/asset-metadata.schema.json)
- [Project Mandate](../../../PROJECT_MANDATE.md)
