# Procedural asset production and provenance

**Status:** Accepted production direction  
**Scope:** Offline developer workflow for the tropical-island environment  
**Product rationale:** Improve ecological coherence and visual craft without adding runtime services, editor functionality or general-purpose simulation capabilities.

## Decision in brief

Vivarium uses a reproducible, offline production toolchain with complementary geometry producers. **RootCause is the preferred natural-world generator**; **Sculta is the designated hard-surface, parametric and CSG geometry producer**; **Hullyeah** is the conditional static-mesh conditioner; **BoneDry** is the specialist rigging and animation authoring tool; **Jolteon** is an optional offline render/diagnostic tool. The production deliverable is a validated GLB (or a deliberately selected supported interchange format) with a complete `.asset.json` provenance sidecar.

The CLI/MCP/WASM production-tool surfaces are separate native developer utilities, not shipped application components or runtime services. **M1 exception:** the Bevy application uses the pinned `rootcause-terrain` Rust library API for its base island geomorphology; it does not invoke RootCause's CLI, MCP server or WASM package at runtime. The M1 library call is a bounded, deterministic terrain source, while M3's recipe-driven GLB production remains an offline workflow. The pipeline is a chain of specialist responsibilities, not a requirement to pass every asset through every tool. Bevy is the final compatibility gate; Vivarium owns ecological, weather and behavioural truth.

- [RootCause](https://github.com/wrong-nebula/rootcause) generates terrain, coastal landforms, geology, biome vegetation, water features and reproducible world assets. Its current catalogue includes tropical-moist, tropical-dry, mangrove and coastal-headland biomes, and tropical plant forms. This makes it the preferred generator to prove against the island brief, **not a turnkey guarantee that its output already matches the complete Vivarium island**.
- [Sculta](https://github.com/wrong-nebula/sculta) produces designed hard-surface, parametric, polyhedral and CSG geometry: constructed props, architectural elements, fixtures, engineered structures and constrained assemblies. It complements RootCause rather than replacing it. Sculta is optional per asset, not excluded from the toolchain or superseded. Its GPL-3.0-or-later licence requires review of tool distribution, code incorporation and input/output rights for the intended deliverable; separate offline execution does not automatically relicense independently generated assets.
- [Hullyeah](https://github.com/wrong-nebula/hullyeah) inspects and conditionally repairs, decimates, UV-packs, bakes maps and creates LOD/collision outputs for **static** meshes. Use only operations justified by a measured or observed defect.
- [BoneDry](https://github.com/wrong-nebula/bonedry) authors articulated rigs, skinning, IK and baked animation. It complements geometry production; it does not own inhabitant behaviour or runtime ecological state.
- [Jolteon](https://github.com/wrong-nebula/jolteon) renders offline diagnostic previews and path-traced references. It is not the final renderer or an oracle for Bevy compatibility.
- [Goal Planner](https://github.com/wrong-nebula/planner) is an optional cross-tool DAG/cache orchestrator. It is not required for the initial pipeline; evaluate it only after direct CLI workflows are proven and repeated rebuilds justify orchestration.

Sculta is a retained, designated producer in the toolchain, but it is not a compulsory stage in every asset workflow. Use it when the asset calls for designed hard-surface, parametric, polyhedral or CSG geometry; do not force it into RootCause-led natural-world generation. Review GPL-3.0-or-later obligations for distributing Sculta itself or incorporating its code, and review the actual rights of recipe inputs and outputs. Do not assume that separate offline execution automatically relicenses independently generated outputs. GeoMeshy is superseded as the preferred natural-world generator; do not begin new GeoMeshy recipes.

The reviewed immutable revisions, licence declarations and adoption states are recorded in the [toolchain register](../toolchain/README.md) and [toolchain lock](../toolchain/toolchain-lock.toml). These are review pins, not evidence that a tool has already been built or integrated successfully. Follow the [runbooks](../runbooks/README.md) for every production operation.

[NeDO-Web-Sim](https://github.com/scottstts/NeDO-Web-Sim) remains research-only. It is not a replacement for the tiered Bevy shader/kinematic motion strategy and is not part of this asset-production chain.

## M1 RootCause terrain-library use

The active M1 island landform uses the pinned `rootcause-terrain` crate directly. It calls `generate_uplift_ridge` and `erode_analytical` with explicit grid dimensions, cell size, uplift envelope, ridge azimuth, seed, erosion duration and stage count. This replaces the previous hand-authored upland field and the unsuitable alpine `EmeraldCrags` preset.

This is deliberately narrower than the M3 offline production pipeline: RootCause supplies the deterministic geomorphology field; Vivarium supplies the island outline, coastal shelf, beach/material transition, Bevy mesh and presentation. The runtime does not start an external process or include the RootCause CLI/MCP/WASM surface. The library computation currently runs once during scene startup and must remain within the M1 startup/performance budget. M3 still evaluates reproducible offline recipes, GLB interchange, asset provenance and acceptance.

## Pipeline

```text
RootCause world recipe + fixed seed       Sculta geometry recipe + parameters
                 |                                           |
                 v                                           v
 Terrain / geology / water / biome flora          Designed / parametric geometry
                 |                                           |
                 +-------------------+-----------------------+
                                     |
                                     v
                         Candidate assets + manifest
                                     |
             static mesh only, if needed
                         v
             Hullyeah inspect / condition
                         |
             articulated asset, if needed
                         v
             BoneDry rig / skin / clips
                         |
                         v
       Jolteon diagnostic preview (optional)
                         |
                         v
    Independent format checks + actual Bevy import
                         |
                         v
      Accepted runtime asset + .asset.json
                         |
                         v
           Vivarium scene and domain model
```

The branches are conditional. Static rocks do not need BoneDry; a skinned inhabitant must not be blindly passed through static-mesh remeshing; a clean RootCause or Sculta GLB need not be conditioned. Sculta geometry can enter the candidate-asset path directly, or pass through Hullyeah only when a demonstrated static-mesh issue warrants it. Generation, rigging, baking and expensive diagnostics happen offline. Runtime loading must not invoke RootCause, Sculta, Hullyeah, BoneDry, Jolteon, Goal Planner, external services or recipe interpreters. Bevy owns presentation and clip playback; Vivarium owns behaviour, weather and ecological state.

## Asset families to build first

Start with a small coherent family rather than a large catalogue:

1. **Geology:** shoreline boulders, weathered rock clusters, cliff sections and tide-pool rims.
2. **Vegetation structure:** palm/trunk variants, roots, fallen timber and branches. Foliage appearance and wind response may use Bevy materials and lightweight animation rather than physically deforming every leaf.
3. **Coastal ecology:** coral forms, reef outcrops and underwater rocks, with scale and placement appropriate to the island.
4. **Habitat details:** nests, driftwood, root tangles and sheltered hollows where they materially improve the sense of an inhabited place.

Use parameterised families with explicit ranges and deterministic seeds. Variation should be restrained and ecologically coherent: dimensions, curvature, branching density, weathering, clustering and orientation should remain plausible for the same species or material family.

## Repository layout

- `assets/procedural/recipes/`: reviewable source recipes, including RootCause `.rcp` recipes and permitted source inputs.
- `assets/procedural/inputs/`: permitted source meshes, textures or other recipe inputs.
- `assets/runtime/<family>/`: accepted runtime deliverables and their sibling `.asset.json` records.

Do not add temporary previews or unreviewed candidates to the runtime tree. See the [procedural source directory](../../assets/procedural/README.md) and [runtime asset directory](../../assets/runtime/README.md).

## Recipe and reproducibility rules

- Keep human-reviewable source recipes in the repository when their licence permits.
- Record the exact generator name, version and immutable release/commit reference.
- Record every seed and every non-default generation parameter needed to reproduce the output.
- Record hashes for the recipe and final artifact. If source meshes or textures are inputs, record their identity, source and hash too.
- Never treat a random seed as a substitute for recording the generator version and inputs.
- Do not commit temporary previews, intermediate meshes or large source files unless they are useful, redistributable project inputs.
- If a generated result is manually edited, record the editing tool/version and the nature of the modification. The resulting artifact hash remains authoritative.
- A recipe that cannot be reproduced is not considered a reproducible procedural asset.

## Provenance sidecar

Every accepted runtime asset must have a sibling `<asset-name>.asset.json` file conforming to [the asset metadata schema](../../assets/schemas/asset-metadata.schema.json). The sidecar is the authoritative per-asset record. The [asset manifest](../../assets/ASSET_MANIFEST.md) is the human-readable index and policy.

Required provenance includes:

- Stable asset ID, description and intended ecological/category tags.
- Artifact path, format and SHA-256 digest.
- Creator and source; exact licence and required attribution; redistribution permission.
- Generator/tool name, version and immutable source reference.
- Recipe path and digest, seed and complete parameter set.
- Input assets and their provenance where applicable.
- Modifications made after generation.
- Technical metadata: units, dimensions, origin, bounds, materials, LODs and animation capabilities.

Tool licensing, input licensing and output licensing are separate questions. RootCause's MIT licence and its bundled CC0 texture declarations do not automatically clear third-party inputs, separately sourced textures, or every generated output. Review the exact pinned revision, each input and its rights basis; preserve notices and attribution; reject ambiguous assets. Hullyeah, BoneDry and Jolteon are separately licensed tools and their notices must be retained where required. The toolchain register records the reviewed upstream licence declarations; the asset sidecar records the actual rights basis for each deliverable.

## Validation and acceptance

Run:

```sh
python scripts/validate-assets.py
```

The validator checks every `.asset.json` sidecar for required provenance and technical fields, ensures referenced files remain inside the repository, verifies that artifact and recipe files exist, and checks their SHA-256 hashes. It does not claim to validate mesh topology or legal rights automatically; those remain explicit review gates.

Before an asset is accepted, review:

- Visual quality from multiple useful views and at the intended in-world scale.
- Silhouette, normals, topology, material slots and UV/texture requirements.
- Bounds, origin/pivot and orientation conventions.
- LOD transitions and an appropriate collision representation, if needed.
- Draw-call, vertex, texture-memory and overdraw implications.
- Whether the asset improves the ambient island rather than making it look like a game level.
- Provenance, licence compatibility, attribution and redistribution rights.

Do not add an asset to the runtime collection until both technical and provenance review are complete. Keep rejected candidates outside the runtime asset tree.

## BoneDry: offline rigging and animation

BoneDry is the preferred candidate for the M4/M5 rigging tasks defined in [Character Rigging and Animation](character-rigging-and-animation.md). Its upstream documentation describes native/WASM execution, skin binding, IK, procedural motion, XPBD cloth/hair, strict animation lint and glTF 2.0 export. These are upstream capability claims, not yet verified Vivarium integration.

Use it selectively: rig an inhabitant when a skeleton and reusable clips improve the scene; evaluate articulated vegetation only if shader-first motion is insufficient. Prefer baked GLB clips played by Bevy. Do not run a general BoneDry solver for every creature each frame. Validate skeleton attributes, animation channels, coordinate conventions, loop behaviour and actual Bevy playback before accepting an asset. Record exact version, recipe, licence, hashes and independent validation in the sidecar.

## NeDO-Web-Sim: narrow research use

NeDO-Web-Sim demonstrates GPU-oriented deformable and rigid-body techniques, but its real-time path depends on WebGPU and its CPU reference path is intended for testing and very small meshes, not production real-time simulation. Its renderer integrations are JavaScript/Three.js-oriented.

For Vivarium, the useful research topics are limited to selected deformation algorithms, collision acceleration and GPU execution patterns. If a concrete need emerges—such as a close-up flexible frond or a hanging vine—first compare:

1. shader-driven vertex motion;
2. a small deterministic Bevy animation or kinematic model;
3. a narrowly ported WGSL compute technique.

Choose the least expensive approach that produces a perceptible improvement. Do not introduce a general-purpose deformable-body engine, arbitrary rigid-body physics or a second application runtime. Any copied or ported source must be reviewed for its exact upstream licence, attribution and notice requirements and documented in the relevant code.

## RootCause: preferred world and nature generator

RootCause is the preferred generator for the authored tropical-island asset workflow. Its current upstream source describes deterministic seeded terrain, erosion, drainage, geology, coastal forms, vegetation, biome scatter, water and export bundles. Its biome model includes tropical-moist, tropical-dry, mangrove and coastal-headland categories; its flora catalogue includes banana, tropical palm, mangrove-stilt and tropical-broadleaf forms. These capabilities make it a strong fit, but not a substitute for Vivarium's ecological design or acceptance review.

The first compatibility proof must establish:
- a coherent island landform, shoreline, coastal shelf and ocean-facing composition;
- a credible freshwater drainage feature where required;
- suitable tropical plant forms and species diversity, rather than merely a biome label;
- scale, units, axis, origin, normals, material slots, mesh hierarchy and GLB importer compatibility;
- deterministic reproduction from the same pinned generator revision, recipe, seed and inputs;
- a result that can be restyled to the Vivarium Illustrated Naturalism standard.

RootCause's own sky, cloud, weather and target-engine shader outputs may be used as reference or offline look-development material. They do not replace the Vivarium M2 weather model, shared wind signal, Bevy materials or final Bevy rendering. Do not import an engine-specific RootCause sky shader into Bevy without a separately justified compatibility implementation.

See [Runbook 02 — Generate natural-world assets](../runbooks/02-generate-natural-world-assets.md).

## Hullyeah: conditional static-mesh conditioning

Hullyeah is a downstream quality tool, not a mandatory stage. Inspect a RootCause or authored static mesh first. Apply only operations required to fix a demonstrated issue: repair, normal correction, decimation, UV packing, map baking, LOD generation or collision decomposition. Preserve silhouette, material identity, foliage shape and useful mesh-part names. Do not voxel-remesh delicate leaves, thin roots or water surfaces merely to satisfy a generic watertightness target.

Do not send BoneDry-skinned or animated assets through a static-mesh conditioning pipeline unless a dedicated round-trip test proves that skeletons, weights, animation channels and node identity survive. The default is to condition static geometry before rigging.

See [Runbook 03 — Condition static meshes](../runbooks/03-condition-static-meshes.md).

## Jolteon: offline visual diagnostics

Jolteon is useful for reproducible stills, contact sheets and optional path-traced material/geometry inspection. Its output is diagnostic evidence only. It cannot certify the Bevy importer, Vivarium cel-shading, runtime animation, frame pacing or idle power. Every accepted asset still requires inspection in the running Vivarium application at its intended scale and viewing distance.

See [Runbook 05 — Review assets](../runbooks/05-review-assets.md).

## Workflow orchestration

Use the direct native CLI runbooks first. Goal Planner may later coordinate a multi-stage DAG with typed handoffs and content-hash caching. It remains optional because the first asset family does not yet justify another orchestration layer. Never make the planner, MCP, WASM, Node or Python gateway a runtime dependency.

See the [toolchain register](../toolchain/README.md).

## Operational boundary

- Offline asset generation is allowed; runtime network access is not required.
- RootCause, Hullyeah, BoneDry, Jolteon and Goal Planner are not runtime dependencies.
- Do not create an asset editor, content marketplace, user-authored scenario system or generic asset platform.
- The asset pipeline exists solely to produce and maintain high-quality, reproducible assets for Vivarium's authored environments.
