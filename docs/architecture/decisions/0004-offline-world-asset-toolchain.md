# ADR-0004: RootCause-led offline world-asset toolchain

- **Status:** Accepted production direction; integration proof pending
- **Date:** 2026-12-26
- **Decision owners:** Vivarium maintainers

## Context

Vivarium needs a coherent tropical-island environment and a small number of articulated inhabitants. A single heavyweight authoring application is not necessary if a small set of headless tools provides distinct, interoperable production stages. The toolchain must remain subordinate to the ambient-world product, avoid runtime cost and preserve exact asset provenance.

Review of the current upstream repositories found complementary responsibilities: RootCause for procedural nature/world construction; Hullyeah for conditional static mesh conditioning; BoneDry for rigging and animation; Jolteon for offline render diagnostics; and Goal Planner for optional cross-tool orchestration. RootCause's catalogue includes tropical, mangrove and coastal biomes and relevant tropical flora, but the actual island-to-Bevy compatibility path remains unproven.

Sculta provides capable geometry/CAD operations, but its current repository declares GPL-3.0 and its hard-surface focus is not required for the initial natural environment. GeoMeshy is no longer the preferred generator.

## Decision

1. Adopt RootCause as the preferred offline procedural world/nature generator, subject to an M3 tropical-island and Bevy compatibility proof.
2. Adopt Hullyeah as a conditional offline conditioner for static meshes only. It is not a mandatory stage and must not be applied to skinned/animated assets without a proven preservation path.
3. Retain BoneDry as the preferred offline rigging/skin/animation producer, with M4/M5 gates and actual Bevy playback validation.
4. Adopt Jolteon as an optional offline diagnostic renderer. Its output is not final visual approval or a Bevy compatibility test.
5. Defer Goal Planner as an optional orchestration layer until direct CLI workflows are proven and repeated multi-tool rebuilds justify its additional moving parts.
6. Exclude Sculta from the default toolchain; reconsider only for a concrete hard-surface requirement after a separate licence/distribution review.
7. Keep all tools outside the Vivarium Cargo workspace and shipped runtime. Use native CLI builds from immutable source revisions. MCP is optional authoring convenience only.
8. Keep Bevy as the final importer and renderer. Keep Vivarium authoritative for world time, weather, ecological state and behaviour.
9. Require source recipes, exact tool revisions, deterministic seeds/parameters, input rights, output hashes and a sibling `.asset.json` sidecar for every accepted runtime asset.
10. Maintain runbooks as the standard operating procedures. Workflow changes must update the runbook, toolchain lock, relevant design/architecture documentation and changelog together.

## Alternatives considered

- **GeoMeshy-first:** superseded because RootCause more directly covers terrain, geology, coastal, water and biome-flora requirements of the initial environment.
- **Sculta as the primary natural-world generator:** rejected for this purpose; its CAD/B-rep strengths are not a better fit for organic island world construction, and its current GPL-3.0 licence adds a separate distribution review.
- **Hullyeah on every asset:** rejected; unnecessary remeshing or decimation can damage natural silhouettes, foliage and material structure.
- **BoneDry as a runtime solver:** rejected; Vivarium needs a small set of authored clips, not a general-purpose rigging/physics runtime.
- **Jolteon as final renderer:** rejected; Bevy owns the actual product rendering and cel-shading identity.
- **Goal Planner as mandatory orchestration:** rejected for now; direct CLI runbooks are simpler until a repeated DAG workload exists.
- **One monolithic content tool:** rejected; distinct offline tools provide narrower responsibilities without expanding the shipped application.

## Consequences

- M3's first asset-generation compatibility proof is RootCause-led, not GeoMeshy-led.
- M4 can use RootCause's tropical plant families but must still validate species suitability and the Vivarium visual style.
- M5 uses BoneDry for the first inhabitant's rig-to-Bevy proof.
- Hullyeah is conditional and must preserve the intended natural form.
- Jolteon can improve repeatable visual inspection but cannot replace Bevy review.
- The repository gains a pinned toolchain register and operational runbooks. The pins are review baselines; successful local builds and Bevy integration remain unverified until evidence is recorded.
- No external tool binary, Cargo dependency, MCP server, WASM runtime or workflow orchestrator is added to the Vivarium application.

## References

- [RootCause](https://github.com/wrong-nebula/rootcause)
- [Hullyeah](https://github.com/wrong-nebula/hullyeah)
- [BoneDry](https://github.com/wrong-nebula/bonedry)
- [Jolteon](https://github.com/wrong-nebula/jolteon)
- [Goal Planner](https://github.com/wrong-nebula/planner)
- [Procedural Asset Production and Provenance](../../design/procedural-asset-pipeline.md)
- [Toolchain Register](../../toolchain/README.md)
- [Runbooks](../../runbooks/README.md)
- [Project Mandate](../../../PROJECT_MANDATE.md)
