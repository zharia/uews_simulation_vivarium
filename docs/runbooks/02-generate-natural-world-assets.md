# RB-02 — Generate natural-world assets

## Purpose and gate

Use RootCause to create reproducible candidate assets for the tropical-island environment. **M1 exception:** the dedicated pinned recipe `assets/recipes/m1-tropical-island.rcp` and its CI workflow are authorised to generate the base tropical-moist R16 heightfield and review bundle. This does not authorise broader asset production. The general RB-02 workflow remains executable only when M3 or a later authorised asset task is active.

## M1 constrained terrain-source path

The M1 island uses the dedicated recipe `assets/recipes/m1-tropical-island.rcp`, evaluated by the workflow `.github/workflows/rootcause-m1.yml` at the exact RootCause revision recorded in the toolchain lock. The workflow builds the native CLI, evaluates the tropical-moist biome at seed 42, exports a GLB, normalized 129×129 R16 heightfield, EXR, PBR maps, diagnostics, six-view lookdev and manifest, then repeats the evaluation and byte-compares the R16 output.

The workflow uploads the complete review bundle and commits only the runtime source heightfield plus its provenance sidecar to `assets/generated/rootcause/m1/`. The application embeds that R16 field; it does not link the RootCause crate or launch the CLI. Vivarium remains responsible for the island coastline, shelf, beach, ocean and Bevy presentation. The exported biome tile is not accepted as the finished island. The CI asset validator additionally checks the immutable generator revision, recipe SHA-256, 129×129 R16 byte length and committed heightfield SHA-256 against the provenance JSON.

## Inputs

- A reviewed RootCause checkout matching [the toolchain lock](../toolchain/toolchain-lock.toml).
- A version-controlled RootCause-Pipe `.rcp` recipe under `assets/procedural/recipes/`.
- A fixed seed, explicit metre units and all non-default parameters.
- A candidate output directory outside `assets/runtime/`.

## Procedure

1. Confirm the binary and exact revision:
   ```sh
   rootcause --version
   git -C "$HOME/src/vivarium-tools/rootcause" rev-parse HEAD
   ```
2. Read the pinned DSL and inspect the relevant catalogue:
   ```sh
   rootcause spec
   rootcause inspect --help
   rootcause inspect --detail ecology
   rootcause inspect --detail terrain
   ```
   Verify the actual species and biome names in the pinned revision. The reviewed upstream includes tropical-moist, tropical-dry, mangrove and coastal-headland categories and tropical plant forms, but do not assume every desired island species is represented.
3. Create a focused `.rcp` recipe. Begin with the island landform/coastal geology requirement. Declare `units("m")`, a fixed `seed(...)`, and explicit parameters. Add only the terrain, water, rocks or flora needed for the current task.
4. Evaluate the recipe to a candidate directory. Confirm exact flags with `rootcause eval --help` for the pinned build:
   ```sh
   OUT="$PWD/.work/rootcause-candidate"
   mkdir -p "$OUT"
   rootcause eval assets/procedural/recipes/island/coastal-base.rcp \
     --out glb,world_bundle,manifest,lookdev6_png \
     --out-dir "$OUT"
   ```
5. Preserve the generated manifest and previews with candidate evidence. Do not copy transient caches or large generated intermediates into the repository.
6. Re-run the exact recipe with the same revision, seed and inputs. Compare exported artifact hashes. If hashes differ, identify nondeterminism before acceptance.
7. Inspect geometry and materials using RootCause diagnostics and, where useful, Jolteon. Record scale, units, orientation, origin, bounds, mesh hierarchy, normals, materials, vertex/triangle counts and file size.
8. Check the candidate against the Vivarium visual style and ecological brief. RootCause's own physical sky, PBR look or target-engine shaders are not the final Vivarium art direction.

## Tropical-island acceptance checks

- Landform reads as one coherent island rather than a generic terrain sample.
- Shoreline, shelf, beach, rock and ocean-facing forms make geographic sense together.
- Freshwater drainage is present only where terrain and brief justify it.
- Plant species, silhouettes, proportions and clustering suit a tropical island; a biome label alone is not evidence.
- Asset scale, orientation and origin are consistent and explicit.
- Exported GLB imports in the current Bevy application without missing primitives, materials, node hierarchy or invalid bounds.
- The result remains compatible with Illustrated Naturalism after Bevy-side material treatment.

## Stop conditions

Stop and record a blocker if the pinned tool cannot represent the required landform/species, if GLB interchange is defective, or if provenance/licensing is unclear. Do not silently replace the generator, add Sculta, or broaden the asset catalogue. A narrowly scoped missing species may be addressed by a separately approved authored source after documenting the gap.
