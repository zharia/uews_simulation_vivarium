# ADR-0003: Offline rigging and animation with BoneDry

- **Status:** Accepted
- **Date:** 2026-12-26
- **Decision owners:** Vivarium maintainers

## Context

Vivarium needs a reproducible way to create articulated inhabitants and, selectively, flexible organic assets. The runtime is Rust/Bevy, and the product requires a small, visually coherent set of animations rather than a general character-authoring application.

A GUI-first modelling package is not inherently required for every production step. BoneDry provides a pure-Rust headless workflow for rigging, skin binding, inverse kinematics, procedural motion authoring, animation lint and glTF 2.0 export. Its declarative recipes are suitable for version-controlled, repeatable asset production.

## Decision

Adopt [BoneDry](https://github.com/wrong-nebula/bonedry) as Vivarium's preferred **offline rigging and animation production tool**, subject to milestone-gated validation.

- Invoke the native CLI as a developer production tool.
- Export approved articulated assets and baked animation through glTF 2.0/GLB.
- Validate exports independently and in the actual Bevy version before acceptance.
- Keep animation authoring separate from Vivarium's authoritative behaviour and ecological model.
- Let Bevy play accepted clips; Vivarium decides which behaviour/clip is active.
- Do not add BoneDry as a Cargo dependency or ship its CLI, WASM, MCP server or browser tooling.
- Prefer baked clips and simple Bevy animation over per-frame BoneDry simulation.
- Use cloth, hair, secondary chains and live IK only when a concrete visual requirement justifies their cost.

## Alternatives considered

1. **Blender as mandatory authoring centre:** rejected as a mandatory dependency. It remains an optional interoperability or manual art-direction tool if a future asset genuinely needs capabilities unavailable in the selected pipeline.
2. **Implement custom rigging and animation tools inside Vivarium:** rejected; this would duplicate specialist production functionality and expand the application.
3. **Use BoneDry as a runtime dependency:** rejected; the ambient-world application needs playback, not a general rigging/physics authoring engine.
4. **Use only static meshes and shaders:** retained for assets that do not benefit from articulation; insufficient as the sole path for credible animal locomotion and selected actions.

## Consequences

- Rigging and animation recipes become versioned production inputs with provenance and hashes.
- Each accepted animated asset must record its pinned BoneDry revision, rig profile, clip metadata, export settings, source-asset rights, validator result and Bevy visual review.
- The first production adoption must prove skeleton/skin attributes, animation channels, coordinate conventions, loop behaviour and actual playback in Bevy.
- M4 may evaluate one articulated vegetation asset only if simpler motion fails a documented requirement.
- M5 evaluates the first inhabitant's complete rig-to-Bevy path.
- Upstream feature claims and benchmarks are not treated as Vivarium verification. Pin an immutable revision and recheck its licence and dependencies before production use.

## References

- [Character Rigging and Animation specification](../../design/character-rigging-and-animation.md)
- [Procedural Asset Production and Provenance](../../design/procedural-asset-pipeline.md)
- [Bounded Deformable Motion](../../design/deformable-motion.md)
