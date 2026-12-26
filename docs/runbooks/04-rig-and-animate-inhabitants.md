# RB-04 — Rig and animate inhabitants

## Purpose and gate

Produce a small, polished articulated asset with BoneDry while keeping Vivarium's behavioural model authoritative. M5 authorises the first inhabitant rig-to-Bevy proof. M4 may use this runbook only for the narrowly conditional articulated-vegetation experiment after shader and kinematic approaches fail a named visual requirement.

## Preconditions

- Source geometry is final enough to rig.
- Static mesh conditioning, if needed, has already been completed and reviewed.
- Exact BoneDry revision is checked out from the toolchain lock.
- Chosen species and intended actions are defined by the active task.

## Procedure

1. Read the pinned BoneDry specification and relevant examples:
   ```sh
   bonedry spec
   bonedry --help
   ```
2. Define a species-appropriate skeleton. Do not assume a stock biped or quadruped matches a bird or other island inhabitant.
3. Create a version-controlled BoneDry-Pipe recipe beside the asset source recipe or in the designated articulated recipe directory. Record rig proportions, joints, skinning method, units, axis, clip names, frame timing, loop policy and root-motion policy.
4. Evaluate in strict mode and export an animation preview. Confirm exact output flags with `bonedry eval --help`:
   ```sh
   bonedry eval -e '/* BoneDry-Pipe recipe goes here */' --strict --out preview.png
   ```
   The placeholder is intentionally not a runnable species recipe. Never commit an invented generic rig as production content.
5. Run strict lint. Resolve loop closure, quaternion flips, foot/limb sliding, skin collapse, excessive jerk and other applicable warnings. Preserve lint report and preview.
6. Export animated glTF 2.0/GLB using the pinned CLI's documented output form. Do not use Hullyeah on the skinned result unless a separate preservation test proves all animation data survives.
7. Independently inspect the GLB and import it in the actual Vivarium Bevy version. Verify skeleton hierarchy, joint indices, inverse bind matrices, vertex weights, animation channels, clip names, interpolation, coordinate basis, units, scale and loop boundaries.
8. Verify playback in the running application. Vivarium's domain model selects the clip and owns location, activity, needs and ecological state.

## Acceptance

Accept only after strict lint, independent GLB inspection, actual Bevy import/playback, visual review at intended distance and complete provenance. A BoneDry preview alone is insufficient.

## Exclusions

- No BoneDry runtime dependency or per-frame solver in Vivarium.
- No generic character framework, large animation library or player-controlled actions.
- No cloth/hair or secondary-chain simulation unless a specific visible requirement justifies it.
