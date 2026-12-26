# Architecture

## Architectural intent

Vivarium is a family of applications built on shared simulation capabilities. The architecture must support multiple world experiences without coupling the world model to a particular executable, renderer, windowing system or presentation style.

## Dependency direction

```text
apps/*
  Bevy composition, platform integration, user experience
  depends on shared crates
       |
crates/*
  domain model and simulation capabilities
  must not depend on application code
```

Keep domain logic independent of Bevy wherever practical. Bevy-facing adapters belong in application or integration crates, not in the domain core. Avoid creating abstractions before a concrete use case justifies them.

## Planned application boundaries

- `apps/vivarium`: primary ambient autonomous-world application and screensaver host.
- Future applications may include a world editor, asset/scene tooling, diagnostics or a dedicated simulation harness. Add them only when they have a distinct executable purpose.

## Planned shared-crate boundaries

Create a crate when a capability has a stable responsibility and is reused or independently testable. Candidate boundaries include:

- `vivarium-core`: engine-independent identities, simulation time and domain types.
- Simulation runtime: scheduling, deterministic stepping, persistence and orchestration.
- World/environment model: geography, climate, weather and ecological processes.
- Bevy integration: ECS components, systems, rendering and asset adapters.
- Platform integration: screensaver lifecycle, display discovery, power and input handling.

These are candidate boundaries, not a mandate to create empty crates now.

## Core invariants

1. Simulation progression is independent of render frame rate.
2. Wall-clock time and logical simulation time are distinct.
3. Persisted state has an explicit schema version and migration policy.
4. Randomness is controllable through explicit seeds where reproducibility matters.
5. Rendering is a projection of world state; it is not the authoritative world model.
6. Expensive simulation work is scheduled at appropriate timescales.
7. Applications can be built and tested independently while sharing workspace dependencies.

## Architecture decisions

Record consequential decisions as numbered records in `decisions/`. Include context, decision, alternatives, consequences and status. Supersede decisions rather than silently rewriting historical rationale.
