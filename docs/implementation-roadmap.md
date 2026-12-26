# Vivarium implementation roadmap

**Status:** Binding implementation order  
**Authority:** This document is the single source of truth for implementation sequence and milestone status.  
**Product boundary:** [Project Mandate](../PROJECT_MANDATE.md)  
**Agent execution rules:** [Agent Execution Protocol](development/agent-execution-protocol.md)

## North star

Deliver one beautiful, convincing, low-overhead tropical-island ambient world that continues to unfold without observer input.

Build the experience as a sequence of small, integrated, demonstrable vertical increments. Do not build a generic engine, framework, editor, physics simulator, asset platform or research project.

**Simulation methodology:** [Simulation Methods and Practices Register](design/simulation-methods-and-practices.md) is the canonical reference for the model's composition, adopted methods, validation and verification practices, process scheduling, ecological feedback and conditional techniques. It distinguishes accepted policy from implemented capability and does not change milestone order or authorise early implementation.

**Visual identity:** [Visual Style Guide](style/visual-style-guide.md) is the canonical art direction and rendering standard, including stylised naturalism, material-aware cel-shading, palette, composition, animation and visual acceptance. It defines design intent but does not authorise work ahead of the active milestone.

**Selective technique transfer:** [Hyperdimensional Boids transfer guidance](design/selective-transfer-hyperdimensional-boids.md) records the methods that may be applied at the milestone where they are directly useful. It does not change milestone order or authorise early implementation.

## Rules of execution

1. Work on **only the first incomplete milestone** below. Do not start later milestones early.
2. Within that milestone, perform only its **next unchecked task**, in the listed order.
3. Complete the task end-to-end: implementation, tests or visual verification, documentation, and a coherent commit to `main`.
4. Update this roadmap immediately after each meaningful task. Record evidence, not optimism.
5. Do not create branches or pull requests. This is an absolute rule unless the maintainer explicitly authorises a specific branch for a specific task.
6. Do not add dependencies, crates, services, tools, abstractions or workflows unless the active task cannot reasonably be completed without them.
7. Do not perform speculative research. Research only the specific question blocking the active task; time-box it and record the decision.
8. Do not implement optional enhancements, adjacent ideas, future-proofing or "while we're here" changes. Put genuinely useful out-of-scope ideas in the deferred list and return to the active task.
9. A failed check is a task to resolve, not permission to change direction. Fix the cause with the smallest in-scope change.
10. If blocked by a missing maintainer decision, unavailable external permission, licensing uncertainty or an actual scope conflict, stop at that precise blocker. Do not invent a substitute project.
11. Never mark a milestone complete because its documentation exists. Completion requires the stated working deliverable and evidence.
12. Keep the application runnable throughout. Do not leave `main` with knowingly broken code or an unbuildable intermediate state.

## Milestone status

Only one milestone may be **ACTIVE** at a time. Statuses are `DONE`, `ACTIVE`, `PENDING`, or `BLOCKED`.

| ID | Milestone | Status | Completion evidence |
|---|---|---|---|
| M0 | Establish a verified, reproducible baseline | ACTIVE | Lockfile and workspace checks are reproducible; current app launches; CI results recorded |
| M1 | First rendered tropical-island vertical slice | PENDING | App displays a coherent island, ocean, sky, lighting and fixed observer camera |
| M2 | Environmental time, weather and wind | PENDING | Daylight, clouds/weather, sea response and wind evolve coherently without user input |
| M3 | Reproducible asset production and first accepted asset family | PENDING | GeoMeshy recipe produces reviewed GLB assets; provenance validates; assets render in app |
| M4 | Vegetation and environmental motion | PENDING | Vegetation responds convincingly to shared wind; shader/kinematic baseline profiled |
| M5 | First autonomous inhabitants | PENDING | A small set of inhabitants performs credible bounded behaviours in response to world conditions |
| M6 | Continuity and unattended operation | PENDING | World continuity survives restart; screensaver lifecycle, pause/resume and display handling work |
| M7 | Visual, audio and performance completion | PENDING | Coherent polished ambient experience; sustained/idle performance and power behaviour measured |

## M0 — Establish a verified, reproducible baseline

**Objective:** Prove the existing workspace can be built, tested and launched before adding world features.

Tasks, in order:

- [ ] Inspect the current `main` tree and confirm workspace/app/core structure. Do not redesign it.
- [ ] Generate and commit the workspace `Cargo.lock` using the existing documented workflow. Do not create a branch.
- [ ] Run formatting, workspace check, Clippy and tests using the repository verification script; resolve only failures that prevent this baseline.
- [ ] Launch the current Bevy application on the available development host and record the actual result. If the app currently has no visible window/scene, record that accurately.
- [ ] Confirm CI for the resulting commit and record workflow links/status.
- [ ] Update this milestone with the exact commit, commands and observed results.

**Exit gate:** a reproducible locked build and passing local quality checks, plus an observed application launch result. Do not begin M1 until the exit gate is met. Do not add new features in M0.

## M1 — First rendered tropical-island vertical slice

**Objective:** Replace the empty application experience with a single, visually coherent island scene. This is the first visible product increment.

Tasks, in order:

- [ ] Establish a fixed, calm observer camera and a clear composition. No free-fly camera or editor controls.
- [ ] Render a simple island landform and shoreline, using the smallest practical geometry approach.
- [ ] Render ocean and a convincing sky/background.
- [ ] Add a single coherent daylight setup, horizon, fog/atmospheric depth and restrained colour grading if supported by the current renderer path.
- [ ] Ensure sensible window/fullscreen behaviour and a stable frame loop.
- [ ] Capture and review screenshots at the intended display aspect ratio.
- [ ] Verify the scene is visually coherent at a glance and remains stable when left running.
- [ ] Update documentation and mark M1 complete only after the running application demonstrates the scene.

**Do not add:** fauna, complex vegetation, dynamic weather, procedural asset tooling integration, a user camera, controls beyond essential operation, or a general terrain framework.

## M2 — Environmental time, weather and wind

**Objective:** Make the environment visibly evolve without observer intervention.

Tasks, in order:

- [ ] Add a world clock with logical time separated from render frame time.
- [ ] Implement a gradual day/night lighting cycle with bounded update frequency.
- [ ] Implement a small, coherent weather state model with gradual transitions (clear, overcast, rain/storm only if visually supported).
- [ ] Implement one shared, low-cost wind field/signal consumed by ocean surface and later vegetation.
- [ ] Add restrained cloud and ocean response using rendering techniques appropriate to the current scene.
- [ ] Ensure weather actually changes during unattended observation; verify with an accelerated deterministic test and a normal-speed visual run.
- [ ] Measure idle and active CPU/GPU cost; avoid continuous unnecessary updates.
- [ ] Document state, timing and visual verification.

**Do not add:** meteorological realism, fluid simulation, a general climate engine, external weather services or arbitrary weather editors.

## M3 — Reproducible asset production and first accepted asset family

**Objective:** Prove one complete offline asset pipeline and integrate a small coherent asset family.

Tasks, in order:

- [ ] Confirm GeoMeshy installation and exact pinned version/commit using its upstream instructions. Do not vendor it or add it to Cargo.
- [ ] Create one small, reviewable procedural recipe for a shoreline rock/boulder family.
- [ ] Generate candidate assets with fixed seeds and explicit parameters.
- [ ] Inspect outputs from useful views; check scale, orientation, normals, topology, material slots and bounds.
- [ ] Optimise only as required for the actual Bevy scene; avoid speculative LOD systems.
- [ ] Add per-asset provenance sidecars and validate all hashes/licensing/paths.
- [ ] Import the accepted GLB assets into the running island scene and verify materials and scale.
- [ ] Record exact generator revision, recipe, parameters, output hashes, licence review and screenshots.
- [ ] Only after the first family passes, decide whether a second family is necessary for the current scene.

**Do not add:** a generic asset manager, asset editor, large catalogue, online asset service or an automated agent asset marketplace. GeoMeshy is an offline production tool only.

## M4 — Vegetation and environmental motion

**Objective:** Make the island feel alive through coherent vegetation and wind response.

Tasks, in order:

- [ ] Produce and accept a small vegetation family using the M3 pipeline: one recognisable palm form and a restrained set of ground/coastal plants.
- [ ] Place assets coherently in the island scene; avoid random scatter that ignores habitat and composition.
- [ ] Implement shader-only wind response for representative fronds/leaves, driven by the shared M2 wind signal.
- [ ] Profile and visually inspect close, medium and distant views.
- [ ] Add a bounded kinematic alternative only if a named visual deficiency remains.
- [ ] Compare shader and kinematic approaches under the same scene and wind input.
- [ ] Record CPU/GPU/frame-time and idle-cost measurements.

**NeDO gate:** NeDO-Web-Sim remains research-only. A narrowly scoped WGSL compute experiment may be opened only if both shader and kinematic approaches fail a documented visual requirement. If either is convincing, stop and do not implement NeDO-derived compute. Any port requires exact source revision, file-level licence review, provenance, a fallback and measured benefit. No browser runtime, Three.js, general deformable-body engine or physics framework.

## M5 — First autonomous inhabitants

**Objective:** Introduce a small number of creatures whose activity arises from their environment rather than scripted player-facing events.

Tasks, in order:

- [ ] Select one visually legible, ecologically appropriate inhabitant for the island.
- [ ] Define its minimal state, needs/constraints and habitat relation in engine-independent domain code.
- [ ] Implement a small set of bounded behaviours (e.g. move, forage, rest, avoid disturbance) with deterministic test inputs. Keep physical state, perception, drives/constraints, behaviour selection and locomotion distinct where this clarifies the executable behaviour; do not create a generic agent framework.
- [ ] Connect behaviour to habitat and environmental conditions already present. Use shared environmental signals and localised ecological events only where a real producer and consumer exist.
- [ ] Present motion and animation in Bevy without exposing debug state in the ordinary experience.
- [ ] Account for only the resource/energy costs needed to make the selected behaviours causally credible; observe a long unattended run and remove obvious repetitive or implausible behaviour.
- [ ] Add a second inhabitant only when the first is stable and the interaction materially improves the scene.

**Do not add:** general-purpose agent frameworks, complex AI middleware, game-like needs meters, player commands, combat, population-management UI or arbitrary species authoring. Start with direct neighbour iteration; add a spatial grid/hash only if measured population/query cost justifies it. For each declared ecological interaction, identify its executable producer-to-consumer path and a test of its observable effect.

## M6 — Continuity and unattended operation

**Objective:** Make the world reliable as a desktop ambient application.

Tasks, in order:

- [ ] Persist only the world state needed to preserve temporal/ecological continuity.
- [ ] Version the persisted schema and test recovery from missing, old or corrupt state.
- [ ] Resume logical time safely after restart; bound catch-up work.
- [ ] Implement pause/resume and essential screensaver/display lifecycle behaviour.
- [ ] Test prolonged unattended operation, shutdown and restart.
- [ ] Verify no network dependency, modal prompt or continuous input is required.

**Do not add:** cloud accounts, multiplayer, online synchronisation, telemetry or player progression.

## M7 — Visual, audio and performance completion

**Objective:** Polish the one environment into a convincing, quiet, low-overhead ambient experience.

Tasks, in order:

- [ ] Review composition, lighting, materials, atmosphere, motion and visual coherence as a whole.
- [ ] Add only environmental audio that materially improves the sense of place; provide mute/volume.
- [ ] Profile startup, sustained frame pacing, idle/active CPU/GPU, memory and power on representative hardware.
- [ ] Fix visible defects and disproportionate costs before adding content.
- [ ] Verify long unattended operation and return-after-absence continuity.
- [ ] Document supported hardware, quality fallbacks and known limitations.
- [ ] Declare the first environment complete only after a maintainer visual review.

## Definition of done for every task

A task is complete only when all applicable conditions hold:

- The requested behaviour exists in the running application or working pipeline.
- The change is limited to the active milestone and its stated acceptance criteria.
- Relevant automated tests/checks pass, or a precise external blocker is recorded.
- Visual work has an observed screenshot/video or a clear manual verification record.
- Documentation and this roadmap reflect the actual implementation.
- The change is committed directly to `main`.
- No speculative dependency, unrelated refactor or deferred feature has slipped in.

## Current task pointer

**Active milestone:** M0 — Establish a verified, reproducible baseline.  
**Next task:** Inspect the current main-branch workspace, generate/commit `Cargo.lock` using the existing script, then run the existing verification suite. Do not begin M1 until M0's exit gate is satisfied.

Update this pointer whenever a task completes. Never leave agents to infer what "continue" means.

## Deferred — not current work

These ideas are explicitly not implementation targets until a milestone requires them:

- NeDO-derived GPU deformation beyond the conditional M4 gate.
- Additional asset families beyond the first proven family.
- Additional islands, biomes or environments.
- General terrain, vegetation, weather, physics, animation or agent frameworks.
- User-facing editors, diagnostics dashboards or authoring tools.
- Cloud, network, multiplayer, telemetry or account systems.
- Any feature whose value is primarily technical novelty rather than the ambient experience.

A deferred item is not a task. Do not start it without an explicit roadmap revision authorised by the maintainer.
