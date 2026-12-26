# RB-06 — Accept and integrate assets

## Purpose

Define the single gate from a generated candidate to an accepted Bevy runtime asset.

## Required evidence

- Reproducible source recipe and SHA-256 digest.
- Exact immutable revision for each production tool used.
- Explicit seed, units and complete non-default parameters.
- Source/input identity, hashes, licences, attribution and redistribution rights.
- Processing history in order, including manual edits.
- Final artifact SHA-256 digest and technical metadata.
- RootCause/Hullyeah/BoneDry/Jolteon diagnostic evidence as applicable.
- Independent format inspection and actual Bevy import; animation playback for articulated assets.
- Visual review at intended scale and composition.
- Relevant memory, geometry-size and performance observations.

## Procedure

1. Keep candidates in a temporary working directory until technical and rights review passes.
2. Select only final deliverables. Do not copy transient caches, debug dumps or unused intermediates into the runtime tree.
3. Copy the accepted GLB and sibling `.asset.json` into `assets/runtime/<family>/`.
4. Ensure the sidecar conforms to [the asset metadata schema](../../assets/schemas/asset-metadata.schema.json). Identify generator and downstream tools, revisions, recipes, seeds, parameters, source inputs, licences, modifications, artifact path/hash, dimensions, bounds, materials, LOD and animation capabilities as applicable.
5. Add a row to [the asset manifest](../../assets/ASSET_MANIFEST.md) with source, creator, exact licence, attribution, redistribution basis and review date.
6. Run the validator:
   ```sh
   python scripts/validate-assets.py
   ```
7. Run relevant Vivarium checks and inspect the actual application. For animated assets, prove Bevy playback.
8. Commit source recipe, accepted asset, sidecar and manifest update together only when redistribution rights and provenance are complete.

## Rejection and rollback

Reject a candidate if rights are unclear, the recipe cannot reproduce it, hashes mismatch, the mesh damages the visual style, the Bevy importer fails, or the asset causes disproportionate runtime cost. Remove only the unaccepted candidate; do not overwrite an existing accepted asset. If a later change alters an accepted artifact, regenerate its sidecar and re-run the complete acceptance gate.
