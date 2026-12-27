# ADR-0004: Complementary offline asset-production toolchain

- **Status:** Accepted production direction; M1 RootCause CLI-to-R16 source integration proven; final island visual acceptance and broader M3 asset-family proof pending
- **Date:** 2026-12-26
- **Decision owners:** Vivarium maintainers

## Context

Vivarium needs a coherent tropical-island environment and a small number of articulated inhabitants. A single heavyweight authoring application is not necessary if a small set of headless tools provides distinct, interoperable production stages. The toolchain must remain subordinate to the ambient-world product, avoid runtime cost and preserve exact asset provenance.

Review of the current upstream repositories found complementary responsibilities: RootCause for procedural nature/world construction; Sculta for hard-surface, parametric and CSG geometry production; Hullyeah for conditional static mesh conditioning; BoneDry for rigging and animation; Jolteon for offline render diagnostics; and Goal Planner for optional cross-tool orchestration. RootCause's catalogue includes tropical, mangrove and coastal biomes and relevant tropical flora. The M1 CLI-to-normalized-R16-to-Bevy-mesh source path is now implemented with a committed 129×129 asset and provenance. The finished island composition has not yet passed current-head visual acceptance; broader M3 GLB/asset-family compatibility remains unproven.

Sculta provides capable hard-surface, parametric, polyhedral and CAD/CSG operations. Its current repository declares GPL-3.0-or-later, requiring a separate licence/distribution review. That consideration does not erase its distinct geometry role, and the absence of a hard-surface requirement in the first natural environment does not make it redundant. GeoMeshy is no longer the preferred natural-world generator.

## Decision

1. Adopt RootCause as the preferred offline procedural world/nature generator. M1 proves the CLI-to-R16 source-data path; M3 must still prove the broader tropical/coastal asset family and GLB-to-Bevy path.
2. Adopt Hullyeah as a conditional offline conditioner for static meshes only. It is not a mandatory stage and must not be applied to skinned/animated assets without a proven preservation path.
3. Retain BoneDry as the preferred offline rigging/skin/animation producer, with M4/M5 gates and actual Bevy playback validation.
4. Adopt Jolteon as an optional offline diagnostic renderer. Its output is not final visual approval or a Bevy compatibility test.
5. Defer Goal Planner as an optional orchestration layer until direct CLI workflows are proven and repeated multi-tool rebuilds justify its additional moving parts.
6. Retain Sculta as the designated optional hard-surface and procedural-geometry producer. Use it for concrete designed/parametric geometry tasks; it is not a mandatory stage in natural-world generation. Review GPL-3.0-or-later distribution obligations and all input/output rights for each applicable deliverable. Sculta is not superseded by RootCause or Hullyeah.
7. Keep all tools outside the Vivarium Cargo workspace and shipped runtime. Use native CLI builds from immutable source revisions. MCP is optional authoring convenience only.
8. Keep Bevy as the final importer and renderer. Keep Vivarium authoritative for world time, weather, ecological state and behaviour.
9. Require source recipes, exact tool revisions, deterministic seeds/parameters, input rights, output hashes and a sibling `.asset.json` sidecar for every accepted runtime asset.
10. Maintain runbooks as the standard operating procedures. Workflow changes must update the runbook, toolchain lock, relevant design/architecture documentation and changelog together.

## Alternatives considered

- **GeoMeshy-first:** superseded because RootCause more directly covers terrain, geology, coastal, water and biome-flora requirements of the initial environment.
- **Sculta as the primary natural-world generator:** rejected for this purpose; its CAD/B-rep strengths do not replace RootCause's organic terrain/biome generation. This does not reject Sculta for its intended hard-surface/parametric geometry role.
- **Hullyeah on every asset:** rejected; unnecessary remeshing or decimation can damage natural silhouettes, foliage and material structure.
- **BoneDry as a runtime solver:** rejected; Vivarium needs a small set of authored clips, not a general-purpose rigging/physics runtime.
- **Jolteon as final renderer:** rejected; Bevy owns the actual product rendering and cel-shading identity.
- **Goal Planner as mandatory orchestration:** rejected for now; direct CLI runbooks are simpler until a repeated DAG workload exists.
- **One monolithic content tool:** rejected; distinct offline tools provide narrower responsibilities without expanding the shipped application.

## Consequences

- M3's first natural-world asset-generation compatibility proof is RootCause-led, not GeoMeshy-led. Sculta remains available for a separate designed-geometry task when authorised; it is not forced into the natural asset path.
- M4 can use RootCause's tropical plant families but must still validate species suitability and the Vivarium visual style.
- M5 uses BoneDry for the first inhabitant's rig-to-Bevy proof.
- Sculta produces designed geometry; Hullyeah conditionally conditions existing static meshes. These roles are distinct. Hullyeah must preserve the intended form and is not a substitute geometry authoring tool.
- Jolteon can improve repeatable visual inspection but cannot replace Bevy review.
- The repository has a pinned toolchain register and operational runbooks. RootCause's pinned CLI has been built and its deterministic M1 R16 output has been integrated into the Bevy scene source. Final visual acceptance and the wider M3 asset pipeline remain gated on fresh evidence.
- No external tool binary, Cargo dependency, MCP server, WASM runtime or workflow orchestrator is added to the Vivarium application.

## References

- [RootCause](https://github.com/wrong-nebula/rootcause)
- [Sculta](https://github.com/wrong-nebula/sculta)
- [Hullyeah](https://github.com/wrong-nebula/hullyeah)
- [BoneDry](https://github.com/wrong-nebula/bonedry)
- [Jolteon](https://github.com/wrong-nebula/jolteon)
- [Goal Planner](https://github.com/wrong-nebula/planner)
- [Procedural Asset Production and Provenance](../../design/procedural-asset-pipeline.md)
- [Toolchain Register](../../toolchain/README.md)
- [Runbooks](../../runbooks/README.md)
- [Project Mandate](../../../PROJECT_MANDATE.md)
