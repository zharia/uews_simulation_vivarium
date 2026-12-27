# Architecture

## Architectural intent

Vivarium is a focused desktop ambient-world application and screensaver. Its architecture exists to support a persistent, autonomous environment whose inhabitants and environmental systems evolve independently of the observer.

The [Project Mandate](../../PROJECT_MANDATE.md) is the binding product boundary. Architecture must serve that product; it must not become a general-purpose game engine, physics framework, sandbox or scientific simulation platform.

The architecture should support a small family of applications only where distinct tools materially help develop, validate or operate the ambient-world experience. Multiple applications are a repository organisation capability, not an invitation to broaden the product.

## Dependency direction

```text
apps/*
  Bevy composition, platform integration, ambient experience
  depends on shared crates
       |
crates/*
  domain model and bounded simulation capabilities
  must not depend on application code
```

Keep domain logic independent of Bevy wherever practical. Bevy-facing adapters belong in application or integration crates, not in the domain core. Avoid creating abstractions before a concrete, in-scope use case justifies them.

## Offline asset-production toolchain

The preferred offline production chain is **RootCause** for procedural world/nature assets, **Hullyeah** for conditional static-mesh conditioning, **BoneDry** for articulated rigging and baked animation, and **Jolteon** for optional render diagnostics. Goal Planner is an optional future orchestrator, not a required dependency. All tools remain external native utilities and are not shipped in the runtime. M1 uses the pinned RootCause CLI in CI to generate a deterministic tropical-moist heightfield and provenance record; the Bevy application consumes the committed normalized R16 asset. No RootCause crate, CLI, MCP server or WASM package is a Vivarium runtime dependency. Bevy is the final interchange and visual gate, and Vivarium remains authoritative for weather, ecology and behaviour. See the [toolchain register](../toolchain/README.md), [toolchain lock](../toolchain/toolchain-lock.toml), [procedural asset pipeline](../design/procedural-asset-pipeline.md), [runbooks](../runbooks/README.md), [ADR-0003](decisions/0003-offline-rigging-and-animation.md) and [ADR-0004](decisions/0004-offline-world-asset-toolchain.md).

## Planned application boundaries

- `apps/vivarium`: primary ambient autonomous-world application and screensaver host.
- Developer-only utilities may be added when they directly support the creation, profiling or validation of Vivarium. They must remain subordinate tooling, not user-facing product expansion.

Do not create a general-purpose editor, game launcher, simulation workbench or content-authoring suite.

## Planned shared-crate boundaries

Create a crate only when a capability has a stable responsibility and is reused or independently testable. Candidate boundaries include:

- `vivarium-core`: engine-independent identities, simulation time and domain types.
- Simulation runtime: bounded scheduling, deterministic stepping, persistence and orchestration.
- World/environment model: island geography, climate, weather and ecological processes.
- Bevy integration: ECS components, systems, rendering and asset adapters.
- Platform integration: screensaver lifecycle, display discovery, power and input handling.

These are candidate boundaries, not a mandate to create empty crates now. Each must have a concrete purpose within the Project Mandate.

## Asset production boundary

Procedural asset generation is an offline production workflow, not a runtime subsystem. RootCause produces candidate world assets and GLB deliverables; Hullyeah may condition static meshes; BoneDry may author articulated assets; Bevy owns runtime loading and presentation. Accepted assets carry per-asset provenance sidecars and are validated before inclusion. See the [procedural asset pipeline](../design/procedural-asset-pipeline.md), [toolchain register](../toolchain/README.md), [runbooks](../runbooks/README.md), [ADR-0001](decisions/0001-procedural-assets-and-provenance.md) and [ADR-0004](decisions/0004-offline-world-asset-toolchain.md).

## Deformation and presentation boundary

NeDO-Web-Sim is an upstream research reference, not part of the application architecture or dependency graph. If a concrete close-up visual requirement warrants more than shader or kinematic motion, a small WGSL technique may be evaluated inside the existing Bevy rendering architecture. It must remain a presentation effect: authoritative ecological state, world time and persistence stay in Vivarium's CPU-side world model.

Use the least expensive adequate technique, retain a simpler fallback, and avoid dispatching work for distant or inactive elements. No general-purpose deformable-body or rigid-body engine is planned. See the [bounded deformable-motion specification](../design/deformable-motion.md) and [ADR-0002](decisions/0002-bounded-deformable-motion.md).

## Visual identity and rendering

The [Visual Style Guide](../style/visual-style-guide.md) is the canonical art direction for stylised naturalism, material-aware cel-shading, palette, lighting, animation and visual acceptance. Rendering implementations must follow it while preserving the boundary between presentation and authoritative world state. Apply it only in the active roadmap milestone.

## Simulation methods and model composition

The canonical [Simulation Methods and Practices Register](../design/simulation-methods-and-practices.md) describes the model's layers, adopted methods, validation approach, scheduling and randomness policies, ecological feedback, conditional techniques and milestone mapping. Read it before designing or extending a substantive environmental or ecological model. It distinguishes project policy from implemented capability; the roadmap alone authorises implementation order.

## Weather and environmental systems

The [Weather and Environmental Systems Specification](../design/weather-and-environmental-systems.md) is the canonical design for atmospheric conditions, weather events, spatial variation, shared wind, simplified hydrology, ecological consequences, persistence and validation. Keep authoritative weather/environment state separate from Bevy presentation. Weather is a causal process, not a collection of independent visual effects. Implement only when the M2 roadmap task becomes active.

## Ecological simulation techniques

Use the [selective transfer guidance](../design/selective-transfer-hyperdimensional-boids.md) when implementing the first inhabitants and related environmental systems. Its useful methods include deterministic inputs, bounded local perception, separation of agent responsibilities, shared environmental signals and explicit causal/resource accounting. Apply them only when the active roadmap task needs them; they do not justify a new framework or dependency.

A declared ecological relationship is not sufficient: identify its executable producer, state transition, consumer and observable consequence, then test that causal path. Begin with simple direct queries and introduce spatial indexing only after profiling demonstrates a need.

## Core invariants

1. Simulation progression is independent of render frame rate.
2. Wall-clock time and logical simulation time are distinct.
3. Persisted state has an explicit schema version and migration policy.
4. Randomness is controllable through explicit seeds where reproducibility matters.
5. Rendering is a projection of world state; it is not the authoritative world model.
6. Environmental and behavioural processes run at timescales appropriate to the phenomenon.
7. Models are bounded and purposeful; physical or scientific generality is not a goal.
8. Idle CPU, GPU, memory and power use are first-class design constraints.
9. The primary application can be built and tested independently.

## Implementation sequence

Architecture decisions are subordinate to the [Implementation Roadmap](../implementation-roadmap.md), which defines the only authorised implementation order and current task. Agents must follow the [Agent Execution Protocol](../development/agent-execution-protocol.md). Do not implement later-stage architecture merely because it is described here; build only what the active milestone requires.

## Architecture decisions

Record consequential decisions as numbered records in `decisions/`. Include context, decision, alternatives, consequences and status. Supersede decisions rather than silently rewriting historical rationale.

- [ADR-0001: Offline procedural assets and verifiable provenance](decisions/0001-procedural-assets-and-provenance.md)
- [ADR-0002: Bounded deformable motion](decisions/0002-bounded-deformable-motion.md)
- [ADR-0003: Offline rigging and animation with BoneDry](decisions/0003-offline-rigging-and-animation.md)
- [ADR-0004: RootCause-led offline world-asset toolchain](decisions/0004-offline-world-asset-toolchain.md)

Before accepting an architectural proposal, identify the in-scope product quality it improves and verify that it does not broaden Vivarium beyond the Project Mandate.
