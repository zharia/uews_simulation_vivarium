# Procedural asset production and provenance

**Status:** Accepted production direction  
**Scope:** Offline developer workflow for the tropical-island environment  
**Product rationale:** Improve ecological coherence and visual craft without adding runtime services, editor functionality or general-purpose simulation capabilities.

## Decision in brief

Vivarium will maintain a reproducible, offline asset-production pipeline. Procedural source recipes and their parameters are the editable source of truth; validated, optimised GLB files are the runtime deliverables; a machine-readable `.asset.json` sidecar records provenance and technical metadata.

[GeoMeshy](https://github.com/LucasLuchetta/GeoMeshy) remains the first tool to evaluate for the initial shoreline-geometry task. [Sculta](https://github.com/wrong-nebula/sculta) is an additional candidate for procedural geometry where its B-rep/CSG and export capabilities provide a concrete advantage. Neither is a Cargo dependency or part of the shipped application; pin and validate the exact version before production use.\n\n[BoneDry](https://github.com/wrong-nebula/bonedry) is the preferred candidate for offline rigging, skin binding, IK, procedural animation authoring, animation linting and animated GLB export. It complements geometry tools rather than replacing them. Invoke its native CLI as a production tool; do not link its crates into Vivarium or ship its CLI, WASM, MCP or browser tooling. Its MIT licence is declared by the upstream repository, but the pinned revision and all input-asset rights still require review. The exact workflow is specified in [Character Rigging and Animation](character-rigging-and-animation.md).\n\n[Hullyeah](https://github.com/wrong-nebula/hullyeah) may be used as an optional mesh-conditioning stage when repair, retopology, UV work or LOD generation is actually required. Do not force every asset through every tool.

[NeDO-Web-Sim](https://github.com/scottstts/NeDO-Web-Sim) is a research reference for GPU deformable-body techniques. It is a JavaScript/TypeScript and WGSL WebGPU project, not a direct dependency for this Rust/Bevy desktop application. Do not add its browser runtime or a second renderer. Consider porting an isolated algorithm only when a visible requirement cannot be met more cheaply with Bevy animation, shader deformation or a bounded kinematic model.

## Pipeline

```text
Procedural recipe (.geo / .rhai) + seed + parameters
                    |
                    v
          GeoMeshy (offline generation)
                    |
                    v
       Candidate mesh / GLB + preview renders
                    |
                    v
    Validation: geometry, scale, bounds, normals,
      materials, topology, visual review, licence
                    |
                    v
       Optimisation: mesh simplification, LOD,
       texture/material budgets, collision proxy
                    |
                    v
      Runtime asset (.glb) + .asset.json sidecar
                    |
                    v
             Bevy asset loading
                    |
                    v
       Vivarium world presentation and behaviour
```

The pipeline is a production process, not a new user-facing application. Generation, rigging, animation baking and expensive validation happen offline. Runtime loading must not invoke GeoMeshy, Sculta, Hullyeah, BoneDry, NeDO, external services or recipe interpreters. Bevy owns runtime playback; Vivarium owns behaviour and ecological state.

## Asset families to build first

Start with a small coherent family rather than a large catalogue:

1. **Geology:** shoreline boulders, weathered rock clusters, cliff sections and tide-pool rims.
2. **Vegetation structure:** palm/trunk variants, roots, fallen timber and branches. Foliage appearance and wind response may use Bevy materials and lightweight animation rather than physically deforming every leaf.
3. **Coastal ecology:** coral forms, reef outcrops and underwater rocks, with scale and placement appropriate to the island.
4. **Habitat details:** nests, driftwood, root tangles and sheltered hollows where they materially improve the sense of an inhabited place.

Use parameterised families with explicit ranges and deterministic seeds. Variation should be restrained and ecologically coherent: dimensions, curvature, branching density, weathering, clustering and orientation should remain plausible for the same species or material family.

## Repository layout

- `assets/procedural/recipes/`: reviewable source recipes, including GeoMeshy `.geo` and `.rhai` files where applicable.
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

Tool licensing and output licensing are separate questions. GeoMeshy's MIT licence does **not** automatically grant rights to redistribute source assets, textures, models or other inputs used to generate a mesh. Likewise, a generator's licence does not replace a review of the generated output's source material and any applicable terms. Record the actual rights basis for each deliverable; reject ambiguous assets.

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

## BoneDry: offline rigging and animation\n\nBoneDry is the preferred candidate for the M4/M5 rigging tasks defined in [Character Rigging and Animation](character-rigging-and-animation.md). Its upstream documentation describes native/WASM execution, skin binding, IK, procedural motion, XPBD cloth/hair, strict animation lint and glTF 2.0 export. These are upstream capability claims, not yet verified Vivarium integration.\n\nUse it selectively: rig an inhabitant when a skeleton and reusable clips improve the scene; evaluate articulated vegetation only if shader-first motion is insufficient. Prefer baked GLB clips played by Bevy. Do not run a general BoneDry solver for every creature each frame. Validate skeleton attributes, animation channels, coordinate conventions, loop behaviour and actual Bevy playback before accepting an asset. Record exact version, recipe, licence, hashes and independent validation in the sidecar.\n\n## NeDO-Web-Sim: narrow research use

NeDO-Web-Sim demonstrates GPU-oriented deformable and rigid-body techniques, but its real-time path depends on WebGPU and its CPU reference path is intended for testing and very small meshes, not production real-time simulation. Its renderer integrations are JavaScript/Three.js-oriented.

For Vivarium, the useful research topics are limited to selected deformation algorithms, collision acceleration and GPU execution patterns. If a concrete need emerges—such as a close-up flexible frond or a hanging vine—first compare:

1. shader-driven vertex motion;
2. a small deterministic Bevy animation or kinematic model;
3. a narrowly ported WGSL compute technique.

Choose the least expensive approach that produces a perceptible improvement. Do not introduce a general-purpose deformable-body engine, arbitrary rigid-body physics or a second application runtime. Any copied or ported source must be reviewed for its exact upstream licence, attribution and notice requirements and documented in the relevant code.

## Operational boundary

- Offline asset generation is allowed; runtime network access is not required.
- GeoMeshy and NeDO are not runtime dependencies.
- Do not create an asset editor, content marketplace, user-authored scenario system or generic asset platform.
- The asset pipeline exists solely to produce and maintain high-quality, reproducible assets for Vivarium's authored environments.
