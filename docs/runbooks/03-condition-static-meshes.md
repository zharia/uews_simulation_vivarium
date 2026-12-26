# RB-03 — Condition static meshes

## Purpose

Use Hullyeah only when an existing static candidate mesh has a demonstrated defect or runtime cost that conditioning can improve. Hullyeah is a conditioner, not a designed-geometry producer; use Sculta under RB-08 when the task is to create parametric or hard-surface geometry.

## Preconditions

- The asset is static: no skeleton, skin weights, morph animation or baked animation channels.
- Source GLB, recipe, generator revision and source hash are recorded.
- The active roadmap task authorises the operation.
- Hullyeah revision matches the toolchain lock.
- The candidate's geometry producer and provenance are recorded. Sculta-produced geometry is not required to pass through Hullyeah unless a separate, demonstrated conditioning need exists.

Do not use this runbook as a mandatory stage for every RootCause export.

## Procedure

1. Inspect the original:
   ```sh
   hullyeah inspect --json candidate.glb
   ```
2. State the defect and intended measurable improvement: broken normals, excessive triangles, poor UVs, missing LODs, unsuitable collision geometry, or another specific issue.
3. Read the pinned language and command help:
   ```sh
   hullyeah spec
   hullyeah eval --help
   ```
4. Export to a separate output path. Use strict mode and request only the outputs required for Vivarium. A generic repair/decimation/UV sequence is:
   ```sh
   hullyeah eval --strict --out conditioned.glb \
     -e '| weld(eps=1e-4) | fix_normals() | decimate(tris=1500) | uv_pack()' \
     candidate.glb
   ```
   This is a starting pattern, not a universal recipe. Do not weld, decimate, remesh or bake without checking the effect on the actual natural form.
5. Compare original and conditioned output: silhouette, dimensions, bounds, normals, material slots, UVs, maps, triangle count and file size.
6. Reject results that damage silhouette, leaf/frond detail, thin roots, coastline contours, material identity or required node names.
7. Keep the original and conditioned output until final review is complete.

## Acceptance

Conditioning is accepted only when the named defect is resolved and the output is no worse in all relevant visual/technical dimensions. Record exact pipe, Hullyeah revision, input/output hashes, diagnostics and measured delta in provenance.

## Exclusions

- Do not apply static mesh conditioning to BoneDry output by default.
- Do not force watertightness on foliage, water, thin sheets or intentionally open surfaces when the operation damages the intended shape.
- Do not add collision hulls unless an actual runtime interaction or culling requirement needs them.
- Do not introduce automated batch processing until a real asset set and measured need exist.
