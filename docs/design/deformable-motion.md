# Bounded deformable motion

**Status:** Evaluation specification  
**Scope:** Presentation of selected organic environmental details in the tropical-island world  
**Product rationale:** Improve visual craft and environmental atmosphere without making Vivarium a general-purpose physics simulator.

## Principle

Use the least expensive motion model that looks convincing at the intended viewing distance. The purpose is not to reproduce material mechanics in general; it is to make the island's vegetation and other flexible details respond believably to their environment.

The authoritative world model remains CPU-side Vivarium state. Deformation is a rendering/presentation concern and must not determine ecological state, plant growth, health, persistence or agent decisions.

## Motion tiers

| Tier | Technique | Appropriate use |
|---|---|---|
| 0 | Static mesh, material response | Distant canopy, rocks, low-salience details |
| 1 | Vertex shader deformation | Wind ripple, subtle frond sway, small leaf motion |
| 2 | Bounded kinematic or skeletal animation | Trunk lean, articulated fronds, hanging vines |
| 3 | Narrow WGSL compute deformation | Close-up flexible elements where visible bending, constraints or contact defeat simpler methods |

Tier 3 is exceptional. It is not a default for all vegetation and does not imply a general deformable-body subsystem.

## Where NeDO may help

[NeDO-Web-Sim](https://github.com/scottstts/NeDO-Web-Sim) is a source of research ideas for GPU deformable simulation, collision acceleration and batched compute execution. Its JavaScript/WebGPU and Three.js integration is not a direct fit for the Rust/Bevy application.

If evaluation justifies a port, implement only the smallest relevant algorithm in the existing Bevy/wgpu rendering architecture. Do not embed the browser runtime, introduce Three.js, or make the upstream project a runtime dependency. Treat any port as locally maintained code with explicit upstream revision, file-level licence review, notices and provenance.

## First experiment: wind-responsive fronds

Use a small cluster of representative palm fronds or broad leaves, with fixed geometry and equivalent wind inputs across three variants:

1. **Control — shader-only:** inexpensive analytic deformation driven by world wind parameters and stable per-instance phase/seed.
2. **Kinematic:** a small deterministic chain or skeletal approximation with bounded angular displacement and spring-like response.
3. **Compute candidate:** only if the first two fail a documented visual requirement, evaluate a narrow WGSL compute implementation for the selected deformation behaviour.

Keep the test visually representative: the same camera distances, lighting, wind direction/speed changes, element count and asset geometry. Compare at close, medium and distant scales. The experiment should include calm, steady wind, gusts and wind direction changes, without turning into a general environmental physics benchmark.

### Required measurements

- Frame time (including high-percentile frame time), GPU compute time where available, and CPU submission cost.
- GPU memory, dispatch count and work per visible element.
- Visual stability: no obvious popping, jitter, discontinuities or implausible self-intersection.
- Response quality after gust onset and wind direction changes.
- Behaviour when culled, sleeping and made visible again.
- Idle cost and sustained power impact.
- Deterministic reproducibility for a fixed seed and input sequence where required.

Use the same scene and workload for each variant. Record hardware, driver, renderer backend, resolution, element count, test duration and build configuration with results. Do not compare measurements from dissimilar workloads.

## Runtime constraints

- No per-frame CPU readback of deformed vertex data.
- Do not dispatch work for off-screen, distant or sleeping elements unless a measured benefit justifies it.
- Use bounded update rates and fixed or otherwise controlled simulation steps; render interpolation may smooth presentation.
- Wind input should be a compact shared environmental signal, not a separate expensive simulation for every plant.
- Prefer instance batching and shared parameters.
- Keep the Tier 0–2 path available as a fallback if compute or required GPU capabilities are unavailable.
- A fallback must preserve the visual scene and never prevent the application from starting.
- Deformation must not change collision, ecological or persisted world state unless a separate, explicitly justified world-model requirement is accepted.

## Acceptance and stop conditions

A compute-based implementation is accepted only if all of the following hold:

1. A named visual deficiency in Tier 1 or Tier 2 is demonstrated with repeatable examples.
2. The compute variant produces a clear improvement at intended viewing distances.
3. Performance and power costs are measured on representative hardware and remain proportionate to the benefit.
4. The fallback works and does not introduce a second runtime or mandatory hardware requirement.
5. The code is narrowly scoped, tested and documented with upstream provenance and licence notices.

If shader or kinematic animation is already convincing, stop: do not add the solver. More physical complexity is not an objective.

## Relationship to procedural assets

GeoMeshy remains an offline mesh-production tool. It can produce coherent vegetation geometry and asset variants; it does not provide the runtime motion system. A generated asset may declare supported animation/deformation expectations in its provenance and technical metadata, but the runtime decides which motion tier to use.

See the [procedural asset pipeline](procedural-asset-pipeline.md), [asset metadata schema](../../assets/schemas/asset-metadata.schema.json) and [ADR-0002](../architecture/decisions/0002-bounded-deformable-motion.md).

## Provenance for a future port

For any source or algorithm ported from NeDO or another upstream project, record:

- upstream repository and immutable commit/release;
- exact files or algorithmic components used;
- file-level licence and copyright notices;
- local modifications and rationale;
- applicable dependencies and their licences;
- validation and benchmark evidence.

A project-level licence label is not a substitute for reviewing source files, bundled dependencies, assets and third-party notices.
