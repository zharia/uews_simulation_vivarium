# RB-05 — Review assets

## Purpose

Standardise technical and visual review before acceptance.

## Diagnostic sequence

1. Review the RootCause/Hullyeah/BoneDry output manifest and diagnostics.
2. Use RootCause look-development previews to inspect geometry, world composition and biome distribution.
3. Use Jolteon for optional reproducible stills or path-traced material/geometry inspection:
   ```sh
   jolteon render candidate.glb --mode fast --res 1024x1024 --out candidate-fast.png
   jolteon render candidate.glb --mode pt --spp 32 --res 1024x1024 --out candidate-reference.png
   ```
   Confirm exact flags with `jolteon render --help` for the pinned revision. CPU rendering is the portable baseline; use GPU backends only when supported and reproducible.
4. Inspect the same asset in the actual Vivarium Bevy application. This is mandatory for accepted runtime assets.
5. Review close, medium and distant scales. Environment assets must be reviewed in the complete island composition and relevant lighting/weather conditions. Articulated assets must be reviewed through actual clips and transitions.
6. Check the [Visual Style Guide](../style/visual-style-guide.md): silhouette, shape hierarchy, refined cel-shading, material-specific treatment, atmospheric integration and restrained motion.

## Diagnostic interpretation

- RootCause and Jolteon images are diagnostic references, not final art approval.
- Jolteon's path-traced PBR image will not reproduce Vivarium's stylised rendering treatment.
- Clean mesh lint cannot establish ecological plausibility.
- A successful GLB parse does not establish correct Bevy material, axis, animation or runtime behaviour.
- An attractive asset may still fail licensing, provenance, memory or performance requirements.

## Evidence

Keep concise evidence: tool versions, source/output hashes, diagnostics, representative screenshots, Bevy import/playback result, reviewer and disposition. Keep previews outside the runtime asset directory unless a small reference image is intentionally part of the documentation.
