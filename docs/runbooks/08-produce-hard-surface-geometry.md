# RB-08 — Produce hard-surface geometry

## Purpose

Use Sculta as Vivarium's designated offline producer for designed, hard-surface, parametric and polyhedral geometry. Sculta complements RootCause; it does not replace natural-world generation, static-mesh conditioning or rigging.

## Appropriate uses

- Constructed props, fixtures, architectural elements and engineered structures.
- Parametric parts and assemblies whose dimensions or relationships must be explicit.
- CSG/boolean construction, bevels, shells, extrusions, sweeps, lofts and patterned features.
- Geometry with spatial/kinematic assertions or clearance constraints.
- Conversion of supported CAD/mesh formats to GLB where a reproducible conversion is required.

Do not use Sculta as a substitute for RootCause terrain, erosion, biome flora or natural-world generation. Do not use it as a substitute for Hullyeah's mesh-conditioning workflow or BoneDry's rigging/animation workflow.

## Preconditions

- The active roadmap milestone authorises the asset work.
- Sculta is checked out at the exact revision in [toolchain-lock.toml](../toolchain/toolchain-lock.toml).
- The source recipe, units, parameters, constraints, inputs and seed (if used) are recorded.
- The intended GLB/CAD interchange and Bevy import requirements are known.
- GPL-3.0-or-later and all input/output rights have been reviewed for the intended distribution. Separate offline execution does not, by itself, establish the licensing status of every generated output; assess actual code incorporation, distribution and input-asset terms rather than assuming either blanket inheritance or blanket exemption.

## Procedure

1. Create a clean candidate directory outside `assets/runtime/`.
2. Record the Sculta revision:
   ```sh
   git -C "$HOME/src/vivarium-tools/sculta" rev-parse HEAD
   ```
3. Write a declarative `.sculta` recipe with named parts, explicit units and parameters. Prefer semantic selectors and explicit assertions over fragile vertex-index assumptions.
4. Evaluate strictly, run the built-in critique, and export a GLB plus a diagnostic preview:
   ```sh
   sculta eval --strict --critique --scene --out candidate.glb --render candidate.png design.sculta
   ```
   **Keep `--scene` for every multi-part recipe.** Without it, Sculta exports/renders only the last-modified part by default; with it, all named parts are exported/rendered together. It does not boolean-merge the parts. For a deliberately single-part recipe, `--scene` is harmless and may remain in the standard command. Use `sculta spec`, `sculta help eval` and `sculta inspect candidate.glb` for the pinned revision's exact syntax and diagnostics. For supported existing formats, use `sculta convert` and record all unit/axis conversion options.
5. Check the exported scene for dimensions, units, orientation, part/node names, hierarchy, transforms, material slots, bounds, topology and expected assembly clearances.
6. Reject failed strict assertions, approximate/ambiguous booleans, unexpected geometry changes, lost parts or material/hierarchy damage. Keep source and output separate.
7. If inspection reveals a distinct static-mesh defect, Hullyeah may be applied under RB-03. Do not condition automatically merely because Sculta produced the mesh.
8. Validate the GLB independently and import it into the actual Bevy application. A Sculta preview is diagnostic evidence, not proof of Bevy compatibility or final Vivarium art direction.
9. Complete the asset sidecar and acceptance gate under RB-06 before moving the deliverable into the runtime tree.

## Acceptance evidence

Record the recipe and its SHA-256, exact Sculta revision, command and parameters, units, constraints/assertions, input hashes and licences, output hash, Sculta diagnostics, geometry measurements, any downstream transformations, independent format validation, Bevy import result, visual review and rights decision.

## Failure and recovery

- On strict evaluation failure, retain the diagnostics and revise the recipe; do not silently switch to permissive output for acceptance.
- On unit or axis mismatch, correct the explicit conversion and regenerate from the source recipe.
- On failed Bevy import, preserve the candidate and importer diagnostics; do not label the asset accepted based solely on Sculta's own renderer.
- If the pinned revision no longer builds or a newer revision is needed, follow RB-07 and update the lock and runbook together.
