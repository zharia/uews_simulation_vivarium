# Vivarium runbooks

Runbooks are the operational source of truth for repeatable development and asset-production workflows. They specify prerequisites, inputs, exact commands, expected outputs, verification, failure handling, provenance and the conditions under which a workflow may change.

## Runbook catalogue

| ID | Runbook | When to use |
|---|---|---|
| RB-01 | [Prepare the offline toolchain](01-toolchain-setup.md) | First workstation setup or rebuilding the pinned tools |
| RB-02 | [Generate natural-world assets](02-generate-natural-world-assets.md) | RootCause recipes, terrain, geology, coastal assets and vegetation candidates |
| RB-03 | [Condition static meshes](03-condition-static-meshes.md) | A static mesh has a demonstrated repair, topology, UV, LOD or size issue |
| RB-04 | [Rig and animate inhabitants](04-rig-and-animate-inhabitants.md) | Producing an articulated inhabitant or a specifically justified flexible asset |
| RB-05 | [Review assets](05-review-assets.md) | Offline diagnostics and final visual review |
| RB-06 | [Accept and integrate assets](06-accept-and-integrate-assets.md) | Moving a candidate into the runtime asset tree |
| RB-07 | [Upgrade the toolchain](07-upgrade-toolchain.md) | Reviewing and changing a pinned upstream tool revision |
| RB-08 | [Produce hard-surface geometry](08-produce-hard-surface-geometry.md) | Sculta parametric, polyhedral, CSG and designed-geometry assets |
| RB-09 | [Verify delayed thunder audio](09-verify-thunder-audio.md) | A real audio-device check of distance-delayed, one-shot thunder playback |

## Standard workflow

1. Confirm the active roadmap milestone authorises the work. The existence of a runbook does not permit skipping M0–M7.
2. Read the relevant design specification and this runbook before running a tool.
3. Confirm the immutable tool revision from [the toolchain lock](../toolchain/toolchain-lock.toml).
4. Use a clean, per-task working directory outside the runtime asset tree.
5. Preserve the source recipe, exact parameters, seeds, inputs and tool output manifest.
6. Inspect tool diagnostics; do not treat a successful exit code as visual or ecological acceptance.
7. Validate interchange in the actual Bevy version.
8. Complete the asset sidecar and rights review before placing any deliverable in `assets/runtime/`.
9. Record the evidence and update the relevant runbook if the process itself changed.

## Runbook lifecycle

A runbook is versioned project documentation, not an informal suggestion. Each runbook must contain purpose and scope, prerequisites and pinned tool references, required inputs and expected outputs, ordered procedure with reproducible commands, verification and acceptance criteria, failure/recovery instructions, provenance and evidence requirements, and explicit exclusions/stop conditions.

When a workflow changes, update the runbook, the toolchain lock (if a revision changes), the relevant design specification, and the changelog in the same commit. Keep command examples executable and tested against the pinned revision. If a command has not yet been executed, mark it as an unverified procedure rather than reporting it as proven.

## Global safety rules

- Never generate directly into `assets/runtime/`; use a temporary candidate directory.
- Never overwrite an accepted asset without an explicit review and provenance update.
- Never run an unpinned upstream `main` build for a production asset.
- Never assume an upstream tool licence clears its input assets or outputs.
- Keep geometry producers distinct: RootCause for natural-world generation; Sculta for designed hard-surface/parametric geometry; Hullyeah for conditional static-mesh conditioning. One tool's adoption state must not erase another tool's designated responsibility.
- Sculta is GPL-3.0-or-later and remains an optional offline producer. Review redistribution of Sculta itself and the provenance/licences of inputs and outputs; do not infer automatic GPL relicensing of independently generated assets merely from separate-tool execution.
- Never process a skinned/animated asset with static mesh conditioning unless a dedicated round-trip test proves preservation.
- Never use RootCause weather or sky exports as the authoritative Vivarium M2 runtime weather system.
- Never add external tools, MCP servers, WASM packages or the Goal Planner to the shipped application.
