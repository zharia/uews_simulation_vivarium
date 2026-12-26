# RB-07 — Upgrade the production toolchain

## Purpose

Change an upstream tool revision without losing reproducibility or silently changing production output.

## Procedure

1. Identify the specific defect, missing capability, security issue or maintenance reason that requires an upgrade. Do not update merely because upstream `main` moved.
2. Inspect upstream release notes, source changes, declared licence, bundled assets and dependency changes. Recheck all relevant notices.
3. Build the candidate revision in an isolated checkout. Do not change the Vivarium Cargo workspace.
4. Run the tool's own tests where proportionate, then execute the smallest representative Vivarium fixture:
   - RootCause: fixed-seed tropical/coastal recipe and GLB/world manifest export.
   - Hullyeah: known static-mesh fixture with before/after metrics.
   - BoneDry: known rig/clip fixture with strict lint and GLB export.
   - Jolteon: known GLB diagnostic render.
   - Goal Planner, if ever adopted: one typed RootCause → Hullyeah → optional BoneDry → Jolteon graph with receipt/hash verification.
5. Compare output hashes, geometry/animation metadata, previews, memory and timing where relevant. An upstream benchmark is not a Vivarium benchmark.
6. Import representative outputs into the actual Bevy version. Re-run relevant asset and provenance validation.
7. Update the immutable revision in [toolchain-lock.toml](../toolchain/toolchain-lock.toml), toolchain register, affected runbooks and design/architecture decisions in one commit.
8. Record old/new revisions, reason, fixture, commands, results, output deltas and migration steps in the changelog.

## Rollback

Retain the previous revision in commit history and keep known-good source recipes/fixtures. If the candidate fails a compatibility or rights gate, leave the lock unchanged and continue using the prior pin. Do not rewrite history or force-push.
