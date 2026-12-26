# Selective transfer from Hyperdimensional Boids

**Status:** Accepted implementation guidance  
**Upstream reference:** [zharia/UEWS_experiments_hyperdimensional_boids](https://github.com/zharia/UEWS_experiments_hyperdimensional_boids)  
**Boundary:** Transfer methods only when a concrete Vivarium milestone needs them. Do not import the upstream architecture, runtime or technology stack.

**Methodology index:** The [Simulation Methods and Practices Register](simulation-methods-and-practices.md) is the canonical cross-project reference for these techniques, their status, verification and milestone mapping. This document retains the narrower source-specific transfer rationale.

## Decision

Hyperdimensional Boids is a useful sibling-project reference for ecological simulation methods. Vivarium remains a native Rust/Bevy application with an engine-independent authoritative world model. There is no wholesale port, shared runtime, browser layer, TypeScript/Three.js dependency or new milestone.

The governing flow is:

`authoritative world state → ecological processes → presentation projection`

A declared ecological relationship is not implemented merely because it appears in a type, ontology, configuration or document. It must have an executable causal path, observable effect and test.

## Techniques to transfer

| Technique | Vivarium application | When to apply | Guardrail |
|---|---|---|---|
| Deterministic, seeded simulation | Explicit seeds and controlled fixed-step inputs for reproducible tests and world events | M0 baseline patterns; M5 behaviour tests; M6 continuity | Do not force every visual/render process to be deterministic if it adds cost without value |
| Spatially partitioned neighbour queries | Grid/spatial hash for local perception, nearby food, flocking or avoidance | M5, only after a real inhabitant creates repeated neighbourhood queries | Start with direct iteration for small populations; profile before adding an index; keep query results equivalent to a simple reference implementation |
| Separated agent responsibilities | Distinguish physical state, perception, drives/constraints, behaviour choice and locomotion | M5, when implementing the first inhabitant | Use small domain types/functions, not a generic agent framework or plugin architecture |
| Shared environmental fields | One compact wind/environment signal consumed by multiple relevant systems | M2 wind; M4 vegetation; M5 inhabitants | Shared state should represent a real common environmental influence, not become a universal field bus |
| Explicit resource/energy accounting | Account for relevant costs and gains such as foraging, rest, movement and food availability | M5, only for behaviours whose credibility depends on resource constraints | Model only the minimum quantities needed for visible causal behaviour; no game-like meters or elaborate metabolism |
| Spatial ecological event signals | Localised food discovery, disturbance, alarm or other events that nearby organisms can perceive | M5, when a concrete interaction requires it | Events need bounded lifetime/range and a consumer; avoid a general messaging platform |
| Fixed-step simulation with render interpolation | Keep ecological progression independent of render frame rate | M0 verification patterns; later simulation milestones | Bound catch-up work and idle update frequency; rendering remains a projection |
| Runtime-to-design traceability | For each declared behaviour or relationship, identify the system that executes it and a test that proves its effect | M5 and subsequent ecological increments | Prefer a small behaviour/causality table and tests over a large ontology |

## Application by existing milestone

- **M0 — Baseline:** use deterministic build/test inputs and explicit verification evidence where already supported. Do not add simulation features to M0.
- **M1 — Island scene:** no direct adoption is needed.
- **M2 — Environmental systems:** represent wind as a shared, compact environmental input; let the ocean, vegetation and later inhabitants respond to the same world signal where appropriate.
- **M3 — Assets:** borrow no runtime architecture. Preserve deterministic asset recipes and provenance already specified by the asset pipeline.
- **M4 — Vegetation:** consume the M2 wind signal; keep deformation presentation-only and use the existing motion tiers.
- **M5 — Inhabitants:** apply the responsibility separation, local perception, bounded steering, relevant resource accounting and spatial events only as required by the first inhabitant. Begin with the simplest implementation; add spatial indexing only when measured scale warrants it.
- **M6 — Continuity:** persist authoritative ecological state and the minimal deterministic state needed for coherent resumption; do not persist render-only deformation.
- **M7 — Completion:** profile the actual workload and verify behaviour over unattended runs.

This guidance does not authorise starting a later milestone early or changing the roadmap's sequence.

## Explicitly rejected

Do not adopt the upstream project's specialised 4D/periodic temporal coordinate, aquarium-specific hydrodynamics, reef/lava systems, browser runtime, Three.js integration, WebGPU architecture, broad cognitive ontology, generic relationship/memory framework, procedural audio stack or research-specific visualisation machinery.

These are not necessary to deliver Vivarium's tropical-island ambient experience. Reconsider only if a future, concrete requirement demonstrates direct benefit and the maintainer approves a roadmap change.

## Acceptance test for every transferred technique

Before implementation, answer all five:

1. Which active roadmap task requires it?
2. What observable ambient-world quality or correctness does it improve?
3. What is the smallest native Rust/Bevy implementation?
4. What is its CPU, GPU, memory, power and maintenance cost?
5. What test or measurement would show that it works and is worth retaining?

If there is no specific task, observable benefit or verification method, defer it. A technique is retained only when the measured benefit exceeds its complexity and runtime cost.

## Upstream lessons worth retaining

The most important process lesson is to audit the distance between declared design and executable behaviour. A documented ecological edge, signal, need or capability must be traced through its producer, state transition, consumer and observable consequence. Tests should exercise that chain, not merely confirm that the relevant data structure exists.

Upstream code is a reference, not automatically reusable code. If any source is ever copied or adapted, pin an immutable revision, inspect the exact files and their licences, retain required notices, document local changes and record provenance. Prefer independent implementation of a well-understood technique when that is simpler and cleaner.
