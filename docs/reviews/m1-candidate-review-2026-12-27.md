# Vivarium M1 — Candidate Engineering Review

**Review baseline:** 28 December 2026  
**Verified source:** `e84d2420bb366316e959081edb8713a972e8d993`  
**Milestone:** M1 — rendered tropical-island vertical slice  
**Disposition:** **ACTIVE — NOT ACCEPTED**  
**Evidence:** [CI 52184008195](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195) · [CodeQL 52184008134](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008134) · [artifact 18005578584](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195/artifacts/18005578584)

---

## 1. Executive assessment

The current candidate is a compact, fixed-observer island environment. Its landform is a single continuous heightfield, its irregular shoreline is shared with a graded shallow-water annulus, and the scene is framed by a broad ocean plane and atmospheric sky. The water annulus is translucent and animated by two broad, low-frequency fragment-shader fields. Its mesh is static; no fluid solver or per-frame CPU geometry deformation is used.

The exact source candidate above has passed the repository's automated Linux and Windows quality gates, MSRV check, dependency policy, CodeQL analysis, Linux render smoke test, 60-second observation, artifact publication and all-target tests. Those results establish technical build/render integrity under the tested CI environment. They do not establish aesthetic acceptance or performance on the intended physical GPU.

## 2. Visual and compositional invariants

The approved miniature-world direction remains unchanged:

- Compact irregular island; softly sculpted green interior.
- Warm sandy rim, with no abrupt green-to-water boundary.
- Expansive blue negative space.
- Fixed elevated observer and restrained daylight.
- Naturalistic, low-frequency movement rather than conspicuous repeated animation.

Protected composition parameters:

| Parameter | Value |
|---|---:|
| Camera position | (0, 13, 24) |
| Camera target | (0, 1, 0) |
| Vertical field of view | 60° |
| Island scale | (5.5, 1.0, 4.0) |
| Island translation | (0, −0.59, 0) |
| Ocean datum | −1.12 m world-space |
| Beach shoreline | −0.53 m local-space |
| Ocean plane extent | 240 m |
| Landform tessellation | 256 angular × 64 radial segments |
| Terrain tonal treatment | 6 bands; softened transitions |

These are protected values, not open tuning suggestions. The closer-camera experiment was rejected; do not reopen it as part of water refinement.

## 3. Landform and provenance

The landform is generated from a 129×129, little-endian R16 heightfield (33,282 bytes) produced by the pinned RootCause CLI R16 workflow. Vivarium consumes this generated file as an offline asset. It does not invoke RootCause at application startup and does not include RootCause as a Cargo runtime dependency.

The continuous terrain surface owns both upland and beach colour transitions. This avoids the intersecting overlay surfaces that previously produced hard colour islands. Geometry is generated once at startup.

## 4. Coastal-water construction

The shallow shelf is an annular mesh following the island's irregular coastline:

| Property | Value |
|---|---:|
| Angular segments | 256 |
| Radial intervals | 12 |
| Vertices | 3,328 |
| Quads | 3,072 |
| Triangles | 6,144 |
| Index count | 18,432 × u32 |
| Inner / outer radius | 1.00 / 1.22 × coastline profile |
| Local surface height | −0.526 m |
| Clearance above ocean plane | 0.004 m |
| Generation | Once at startup |

The colour ramp is interpolated in linear light. Alpha decreases monotonically from 0.58 at the shore to 0.30 offshore, allowing the underlying ocean plane to contribute to the visible coastal colour. The shelf and open ocean share roughness 0.32 and metallic 0.08 to reduce a material-response discontinuity at the outer edge.

### Animated wave treatment

Two broad directional sine fields modulate fragment luminance by at most ±3.5%. Their spatial frequencies and velocities are deliberately restrained. CPU-side work is limited to updating one two-component phase uniform; the wave fields are evaluated per fragment. The phase components are wrapped independently to their own (2\pi) periods, avoiding the arbitrary 4,096-second phase reset in the previous implementation.

This remains an illustrative surface treatment, not a physical water model. It does not simulate fluid flow, wave propagation, shore interaction, weather or changing sea state.

### Geometry memory estimate

| Buffer | Raw payload |
|---|---:|
| Positions | 39,936 bytes |
| Normals | 39,936 bytes |
| Colours | 53,248 bytes |
| Indices | 73,728 bytes |
| **Total** | **206,848 bytes (202 KiB)** |

This is raw mesh payload only. It excludes allocator capacity, engine bookkeeping, GPU alignment, staging buffers and driver allocations; it is not a total GPU-memory measurement.

## 5. Automated verification

Exact-head [CI 52184008195](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195) passed:

- Linux formatting, provenance and action-pin checks.
- Linux workspace compilation and Clippy.
- Linux full-scene render smoke/capture, 60-second observation, second-frame verification and clean shutdown.
- Mandatory PNG + runtime JSON artifact publication.
- Linux all-target tests: **21 application + 2 core; zero failures**.
- Windows workspace compilation, Clippy and tests.
- Rust 1.97.1 minimum-supported-version check.
- Dependency policy.

Exact-head [CodeQL 52184008134](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008134) passed both Rust and GitHub Actions analyses.

### Render/runtime evidence

The fresh [vivarium-m1-render artifact 18005578584](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195/artifacts/18005578584) contains a 1280×720 PNG and runtime JSON. SHA-256: `768fa5d444472e30499ba09eeb0675dbfea45637f0381293fb18d3cf2779c947`. GitHub retention expires 3 January 2027.

The capture harness verified sky, ocean, sand and vegetation regions, then verified a second non-blank 1280×720 frame after the observation. Runtime telemetry recorded 12 samples over 60.0 seconds, 276.95% average CPU relative to one logical CPU, and 515,604 KiB maximum RSS.

**Measurement limitation:** this was Mesa llvmpipe software Vulkan on a GitHub-hosted runner. The CPU/RSS values are diagnostic measurements of that software-rendered CI environment. They are not target-GPU performance, power, frame-pacing or idle-resource evidence.

## 6. Regression coverage

The current suite covers, among other items:

- Continuous landform, shoreline datum and compact island footprint.
- RootCause asset dimensions, metadata revision, seed and meaningful relief.
- Terrain normals and bounded terrain/sand colour variation.
- Shallow annulus topology, winding, seam closure, finite attributes and coastline conformity.
- Linear-light shelf palette and shore-to-offshore opacity progression.
- Windowed/borderless-fullscreen state transitions.
- Water phase wrapping (introduced in the next candidate; requires its own exact-head CI before it is considered verified).

Geometry/data tests do not replace visual review or physical-device rendering.

## 7. M1 acceptance register

| Acceptance gate | State | Evidence / closure condition |
|---|---|---|
| Linux and Windows quality | PASS | Exact-head CI above |
| MSRV and dependency policy | PASS | Exact-head CI above |
| CodeQL | PASS | Exact-head CodeQL above |
| Render smoke and 60-second observation | PASS | CI artifact and runtime JSON |
| Latest translucent-water image visually inspected | OPEN | Inspect the exact candidate PNG; assess transparency, shoreline transition, tonal seam and wave subtlety |
| Native desktop resize behaviour | OPEN | Run on a physical desktop session |
| F11 borderless fullscreen and restoration | OPEN | Verify entry/exit on the target desktop/window manager |
| Target-GPU frame pacing | OPEN | Record frame-time distribution and renderer/device details |
| Target-GPU idle-resource behaviour | OPEN | Observe idle CPU/GPU use after warm-up |
| Maintainer visual sign-off | OPEN | Explicit acceptance after evidence review |

**M1 is not accepted. M2 is not started.** No later-milestone weather, fauna, vegetation simulation or RootCause runtime integration should be pulled into this acceptance work.

## 8. Review protocol

Review the exact artifact associated with the exact source commit; do not substitute a PNG from an earlier opaque-shelf candidate. At native resolution, assess:

1. Whether the shelf reads as shallow, layered water rather than a turquoise plate or detached halo.
2. Whether the substrate remains perceptible through the water gradient.
3. Whether the outer shelf joins the open ocean without a specular or colour ring.
4. Whether the two wave fields are broad and quiet, without visible beating, flicker or distracting repetition.
5. Whether the island silhouette, camera framing, sand rim and negative-space balance remain intact.

A visually defective result should be corrected before M1 sign-off. Automated pixel-region checks are scene-presence checks only; they cannot certify these aesthetic properties.

---

**Current baseline:** `e84d2420bb366316e959081edb8713a972e8d993` is technically verified by CI and CodeQL, but the translucent-water render has not yet received human visual inspection. The next source candidate described in this review must earn its own exact-head evidence; it does not inherit the preceding candidate's CI result.
