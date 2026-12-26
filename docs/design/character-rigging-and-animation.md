# Character rigging and animation specification

**Status:** Accepted production direction; toolchain evaluation remains milestone-gated  
**Scope:** Offline creation and validation of articulated inhabitants and selected flexible organic assets for Vivarium  
**Runtime boundary:** Bevy presents approved animation; Vivarium's domain model remains authoritative for behaviour and ecological state.

## 1. Decision

[BoneDry](https://github.com/wrong-nebula/bonedry) is Vivarium's preferred candidate for headless rigging, skinning, inverse kinematics, procedural motion authoring, animation linting and animated GLB production.

Use it as an **offline specialist tool**, invoked through its native CLI for repeatable production. Do not add BoneDry as a Vivarium Cargo dependency or ship its CLI, WASM module, MCP server or browser playground with the application. A native Rust binary is sufficient for the production workflow; MCP is optional authoring convenience, not a product dependency.

BoneDry is not yet an implementation dependency. Before production adoption, pin an immutable release/commit and prove a small end-to-end asset through the actual Vivarium/Bevy importer and renderer. Upstream feature claims and benchmarks are not Vivarium verification.

## 2. Responsibility boundaries

| Concern | Responsible system |
|---|---|
| Geometry and mesh construction | RootCause for natural environment assets; another accepted source only for a justified gap |
| Mesh repair, topology/LOD/UV conditioning | Hullyeah, only when a static input requires it and animation data is not at risk |
| Rig graph, joints, skin binding, IK and authored motion | BoneDry |
| Animation and mesh interchange | glTF 2.0 / GLB |
| Runtime clip playback and blending | Bevy |
| Locomotion intent, activity selection, habitat response and ecological state | Vivarium domain model |
| Wind, rain, wetness and other environmental presentation | Shared Vivarium environment signals, Bevy materials/shaders and bounded animation |

Do not duplicate an upstream tool's responsibility in Vivarium. Do not let an animation clip become the source of truth for an inhabitant's location, needs, health, activity or persistence.

## 3. Production flow

```text
Procedural or authored source mesh
              |
              v
     Mesh inspection / conditioning
              |
              v
       BoneDry rig + skin binding
              |
              v
  BoneDry-Pipe clips / IK / motion / lint
              |
              v
   Strict validation + preview sheets
              |
              v
       Animated GLB export
              |
              v
 Independent GLB validation + provenance
              |
              v
       Bevy import and visual review
              |
              v
 Vivarium behaviour drives selected clips
```

Not every asset traverses every stage. Static environmental assets do not need a rig. A bird may need a skeleton and a small set of clips. A flexible frond may need only a shader; do not rig it merely because BoneDry can.

## 4. Intended uses

### 4.1 Inhabitants

For the first selected inhabitant at M5, evaluate BoneDry for:

- species-appropriate skeleton and joint hierarchy;
- skin binding and deformation quality across the intended range of motion;
- a restrained set of idle, locomotion, landing/take-off or feeding clips as relevant to the chosen species;
- IK only where contact or foot placement materially improves the result;
- smooth transitions, loop seams and root-motion policy;
- strict lint and preview generation before export.

Prefer a small number of polished, reusable clips over a large animation catalogue. Do not assume a stock biped or quadruped rig is anatomically suitable for a bird or other island species; validate the actual skeleton, proportions and motion.

### 4.2 Vegetation and flexible details

M4 remains shader-first for wind-responsive foliage. BoneDry may be evaluated for a close-up articulated plant or secondary chain only if the shader baseline fails a specific visual requirement. Its botanical wind-sway and secondary-chain capabilities are candidates, not a reason to add per-plant simulation.

### 4.3 Cloth, hair and secondary motion

BoneDry includes XPBD cloth/hair and collision features. Treat these as optional offline preview/baking or tightly bounded close-up candidates. They are not a default runtime system. Most Vivarium inhabitants should not incur per-frame cloth/hair simulation, and distant creatures should use simpler clips or reduced motion.

## 5. Animation design rules

- Animation expresses an already selected behaviour; it does not select the behaviour.
- Keep locomotion and action state in Vivarium; map those states to a small set of Bevy animation clips.
- Prefer baked glTF animation for predictable runtime cost and portability.
- Use procedural IK or secondary motion only where the visible benefit justifies its ongoing CPU cost.
- Avoid per-character physics when an authored clip, simple spring or shader is visually sufficient.
- Use deterministic seeds for any procedural variation that must be reproducible.
- Coordinate motion with shared environmental signals rather than independent random oscillators.
- Ensure animation remains graceful at the intended viewing distances and does not draw undue attention.

## 6. Interchange and compatibility gate

Before accepting BoneDry for production, verify the exact pinned build against a representative GLB in the project's actual Bevy version:

1. Confirm glTF 2.0 skeleton hierarchy, joint indices, inverse bind matrices and vertex joint/weight attributes survive export.
2. Confirm animation channels, interpolation, clip names, frame rates and loop boundaries import as expected.
3. Confirm coordinate handedness, up-axis, units, root orientation and scale; document any conversion.
4. Confirm morph-target animation only where actually needed; do not assume all Bevy paths handle every exported feature identically.
5. Check material slots and mesh primitives remain intact through the pipeline.
6. Run the Khronos glTF Validator and inspect importer warnings.
7. Play clips in the running Vivarium scene at close, medium and distant scales.
8. Compare CPU cost and memory for baked clips against any live procedural alternative.

A successful BoneDry export is not accepted until independent validation and actual Bevy playback succeed. Keep a fallback source asset or prior accepted GLB so a tool upgrade cannot strand production assets.

## 7. Quality and performance gates

Review:

- silhouette, anatomy and pose readability;
- joint placement, range of motion and deformation at extreme poses;
- skin collapse, twisting, intersections and foot/ground contact where relevant;
- temporal continuity, loop seams, acceleration and inertial transitions;
- animation readability at the intended camera distance;
- clip count, keyframe density, mesh/skin size and memory;
- CPU cost of any runtime IK, secondary chain or cloth simulation;
- visual consistency with Vivarium's illustrated-naturalism and material-aware cel-shading standard.

Use the least expensive representation that meets the visual requirement. LOD may simplify or omit skeleton updates for distant inhabitants; implement only when a measured or observed need exists.

## 8. Provenance and licensing

For each accepted rigged/animated asset, record in its `.asset.json` sidecar:

- source mesh, source recipe and all upstream inputs;
- BoneDry repository, exact immutable version/commit and licence;
- BoneDry-Pipe recipe path and SHA-256;
- rig/skeleton profile, units and coordinate conventions;
- binding method and material/mesh processing;
- clip names, durations, sample rates and loop/root-motion policy;
- export settings and exporter version;
- final GLB SHA-256, independent validator result and Bevy review evidence;
- manual edits and any other tools used.

The BoneDry repository currently declares MIT licensing. Reconfirm the exact pinned revision's licence and notices, and separately review the source mesh, textures, models and other inputs. Tool licensing does not grant rights to third-party inputs.

## 9. Milestone gates

- **M0:** No rigging integration or feature work.
- **M3:** Geometry pipeline produces and validates the first static asset family; no need to introduce BoneDry for rocks.
- **M4:** If vegetation requires articulated motion beyond shader/kinematic baselines, run one bounded BoneDry evaluation.
- **M5:** Evaluate BoneDry on the first inhabitant and establish one complete rig-to-Bevy animation path before producing additional species.
- **M7:** Review animation quality, runtime cost, LOD and long-duration visual comfort as part of final polish.

## 10. Adoption and stop conditions

Adopt BoneDry for a production asset family only when the pinned version:

- exports valid GLB data compatible with the project's Bevy importer;
- materially reduces authoring friction or improves rig/animation quality;
- passes strict lint and independent format validation;
- produces repeatable outputs from versioned recipes;
- has acceptable maintenance, licence and performance characteristics.

If a simpler Bevy animation, shader or kinematic approach is already convincing, use it. Do not add BoneDry runtime simulation, reinforcement learning, robotics exporters, combat systems, browser tooling or general physics capabilities to Vivarium.


For the operational sequence, use [Runbook 04 — Rig and animate inhabitants](../runbooks/04-rig-and-animate-inhabitants.md). Confirm the BoneDry revision in the [toolchain lock](../toolchain/toolchain-lock.toml) before beginning.
