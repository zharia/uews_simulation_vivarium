# ADR-0002: Bounded deformable motion for environmental detail

- **Status:** Accepted — staged evaluation; no runtime implementation authorised by this decision alone
- **Date:** 2026-12-26
- **Decision owners:** Vivarium maintainers

## Context

Vivarium's tropical-island presentation benefits from vegetation and other organic details responding naturally to wind, gravity and contact. Candidate examples include palm fronds, broad leaves, hanging vines and flexible kelp. Their motion can improve visual craft and environmental atmosphere, both explicit goals of the Project Mandate.

NeDO-Web-Sim demonstrates GPU-oriented deformable-body techniques, but is implemented in JavaScript/TypeScript and WGSL with WebGPU and Three.js integration. It is not a direct Rust/Bevy dependency. A wholesale integration would introduce a second runtime and a general-purpose physical simulation subsystem, contrary to Vivarium's scope and operational constraints.

Many target motions are adequately represented by vertex shaders, skeletal animation or small deterministic kinematic models. A deformable solver is justified only for a visible case where these simpler techniques are materially insufficient.

## Decision

1. Keep NeDO-Web-Sim as an upstream research reference; do not add it as a runtime dependency, vendor its JavaScript runtime, or introduce Three.js/browser infrastructure.
2. Use a tiered motion strategy, selecting the least expensive technique that meets the visual requirement:
   - static geometry and material/shader animation for distant or low-salience foliage;
   - deterministic, bounded kinematic or skeletal animation for articulated plants and hanging elements;
   - a narrowly scoped WGSL compute technique inspired by relevant NeDO algorithms only for close-up elements where deformation and interaction visibly warrant it.
3. Keep ecological state and authoritative world behaviour in Vivarium's existing simulation model. GPU deformation is presentation state; it must not become the authority for plant health, growth, ecological interaction or persistence.
4. Do not implement general-purpose rigid-body dynamics, arbitrary soft-body authoring, a physics workbench, or a universal deformable-body framework.
5. Evaluate a small, representative vegetation prototype against shader-only and kinematic baselines before adopting a compute solver.
6. Preserve a capability fallback: unsupported compute features or unsuitable hardware must use the simpler presentation path without preventing the world from running.
7. Use fixed or bounded simulation steps, stable timestep handling, explicit work limits and sleep/culling for inactive or distant elements. Do not dispatch compute work for every asset every frame by default.
8. Record exact upstream source revision, licence, notices, copied/ported algorithms, local modifications and validation results for any adopted code. Do not infer algorithm licensing solely from the repository's headline licence; review files and dependencies individually.

## Evaluation gates

The prototype must report, for each implementation path:

- visual quality at intended close, medium and distant viewing scales;
- frame time and GPU compute time where measurable;
- CPU submission overhead;
- GPU memory and dispatch cost;
- behaviour when elements leave and re-enter view;
- deterministic repeatability where required;
- fallback correctness on hardware without the required GPU capability;
- idle and sustained power implications.

Compare equivalent scenes, camera paths, element counts and wind inputs. Keep the shader-only baseline as the control. A more complex path is accepted only when the improvement is visible in the actual ambient experience and its measured cost is proportionate.

The first experiment is deliberately small: a few representative palm fronds or broad leaves under a bounded wind field. It is not a commitment to deform every plant or to ship a general physics solver.

## Alternatives considered

- **Shader-only vertex motion:** preferred default; low CPU overhead and usually sufficient for distant foliage, but limited for strong bending, constraints and contact.
- **Deterministic kinematic or skeletal animation:** suitable for articulated, low-degree-of-freedom motion; simpler to reason about and profile than a general solver.
- **NeDO-Web-Sim wholesale integration:** rejected due to language/runtime mismatch, additional renderer architecture and unnecessary generality.
- **A general-purpose in-house soft-body engine:** rejected as outside product scope and unjustified before a concrete visual requirement.
- **No deformable motion at all:** remains acceptable for assets where static geometry and shader response already look convincing.

## Consequences

- Vivarium can selectively investigate higher-fidelity organic motion without coupling its runtime to NeDO-Web-Sim.
- Simpler motion techniques remain the default and fallback.
- Any compute implementation must demonstrate value through controlled visual and performance comparison.
- GPU deformation remains subordinate to world simulation and cannot affect authoritative ecological state.
- The evaluation has a defined stop condition: if shader or kinematic motion is sufficiently convincing, no deformable solver is added.

## References

- [NeDO-Web-Sim](https://github.com/scottstts/NeDO-Web-Sim) — research reference; inspect the exact upstream revision and file-level licence notices before porting.
- [Project Mandate](../../../PROJECT_MANDATE.md)
- [Deformable motion evaluation](../../design/deformable-motion.md)
- [ADR-0001: Offline procedural assets and verifiable provenance](0001-procedural-assets-and-provenance.md)
