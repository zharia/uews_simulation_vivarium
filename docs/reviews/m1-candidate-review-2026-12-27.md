# Vivarium M1 — Candidate Engineering Review

**Review date:** 28 December 2026  
**Latest source candidate:** `4c308807d25505852ee5c9e6763c653f286c5992`  
**Last fully verified source:** `e84d2420bb366316e959081edb8713a972e8d993`  
**Milestone:** M1 — rendered tropical-island vertical slice  
**Disposition:** **ACTIVE — NOT ACCEPTED**  
**Current verification:** [CI 52191916560](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52191916560) · [CodeQL 52191916491](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52191916491) — in progress  
**Last verified evidence:** [CI 52184008195](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195) · [CodeQL 52184008134](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008134) · [artifact 18005578584](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195/artifacts/18005578584)

---

## 1. Executive assessment

The current candidate is a compact, fixed-observer island environment. Its landform is a single continuous heightfield, its irregular shoreline is shared with a graded shallow-water annulus, and the scene is framed by a broad ocean plane and atmospheric sky. The water annulus is translucent and animated by two broad, low-frequency fragment-shader fields. Its mesh is static; no fluid solver or per-frame CPU geometry deformation is used.

The preceding source `e84d242` passed the complete automated verification suite. The latest refinement replaces the shared elapsed-time shader input with two independently wrapped phase components. This removes the arbitrary 4,096-second reset that could make both wave fields jump simultaneously. The first CI attempt caught rustfmt differences; the formatter correction is in `4c30880`. Exact-head CI and CodeQL for the corrected source are in progress. The previous candidate's passing results do not yet verify the phase refinement.

## 2. Visual and compositional invariants

The approved miniature-world direction remains unchanged:

- Compact irregular island; softly sculpted green interior.
- Warm sandy rim, with no abrupt green-to-water boundary.
- Expansive blue negative space.
- Fixed elevated observer and restrained daylight.
- Naturalistic, low-frequency movement rather than conspicuous repeated animation.

Protected parameters:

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

The landform is generated from a 129×129 little-endian R16 heightfield (33,282 bytes) produced by the pinned RootCause CLI R16 workflow. Vivarium consumes this generated file as an offline asset. It does not invoke RootCause at application startup and does not include RootCause as a Cargo runtime dependency.

The continuous terrain surface owns both upland and beach colour transitions. Geometry is generated once at startup.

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

The colour ramp is interpolated in linear light. Alpha decreases monotonically from 0.58 at the shore to 0.30 offshore, allowing the underlying ocean plane to contribute to the visible coastal colour. The shelf and open ocean share roughness 0.32 and metallic 0.08.

Two broad directional sine fields modulate fragment luminance by at most ±3.5%. CPU-side work is limited to updating one two-component phase uniform; the wave fields are evaluated per fragment. Each phase is wrapped by its own (2\pi) period, so there is no shared arbitrary-duration reset. This remains an illustrative water surface, not a fluid simulation.

### Geometry memory estimate

| Buffer | Raw payload |
|---|---:|
| Positions | 39,936 bytes |
| Normals | 39,936 bytes |
| Colours | 53,248 bytes |
| Indices | 73,728 bytes |
| **Total** | **206,848 bytes (202 KiB)** |

This is raw mesh payload only. It excludes allocator capacity, engine bookkeeping, GPU alignment, staging buffers and driver allocations.

## 5. Verified baseline

The preceding exact-head [CI 52184008195](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195) passed Linux/Windows quality, Rust 1.97.1 MSRV, dependency policy, rendered-scene smoke/capture, 60-second observation, mandatory PNG + JSON publication, and Linux all-target tests (**21 application + 2 core; zero failures**). Exact-head [CodeQL 52184008134](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008134) passed Rust and GitHub Actions analyses.

Artifact [18005578584](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52184008195/artifacts/18005578584) contains the 1280×720 PNG and runtime JSON. SHA-256: `768fa5d444472e30499ba09eeb0675dbfea45637f0381293fb18d3cf2779c947`. GitHub retention expires 3 January 2027.

The capture harness verified sky, ocean, sand and vegetation regions, then a second non-blank 1280×720 frame after the observation. Runtime telemetry recorded 12 samples over 60.0 seconds, 276.95% average CPU relative to one logical CPU, and 515,604 KiB maximum RSS.

**Measurement limitation:** this was Mesa llvmpipe software Vulkan on a GitHub-hosted runner. These figures are not target-GPU performance, power, frame-pacing or idle-resource evidence.

## 6. Current exact-head verification

The latest phase-continuity change is source candidate `4c308807d25505852ee5c9e6763c653f286c5992`. Its first run, [CI 52191807607](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52191807607), stopped at rustfmt and was superseded. The reported differences were formatting-only. They were corrected in `4c30880`.

Replacement [CI 52191916560](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52191916560) and [CodeQL 52191916491](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52191916491) are running against the corrected source. Until they complete, the phase change is **not yet verified** and the preceding evidence must not be represented as exact-head verification.

## 7. M1 acceptance register

| Acceptance gate | State | Closure condition |
|---|---|---|
| Preceding candidate Linux/Windows quality | PASS | CI 52184008195 |
| Preceding candidate MSRV/dependency policy | PASS | CI 52184008195 |
| Preceding candidate CodeQL | PASS | CodeQL 52184008134 |
| Latest phase-continuity candidate | IN PROGRESS | Exact-head CI and CodeQL above |
| Latest translucent-water image visually inspected | OPEN | Inspect exact candidate PNG for transparency, shoreline transition, tonal seam and wave subtlety |
| Native desktop resize behaviour | OPEN | Validate on physical desktop |
| F11 borderless fullscreen/restoration | OPEN | Verify entry and exit on target desktop/window manager |
| Target-GPU frame pacing | OPEN | Record frame-time distribution and device/renderer |
| Target-GPU idle-resource behaviour | OPEN | Observe idle CPU/GPU use after warm-up |
| Maintainer visual sign-off | OPEN | Explicit acceptance after evidence review |

**M1 is not accepted. M2 is not started.** Do not pull later-milestone weather, fauna, vegetation simulation or RootCause runtime integration into this acceptance work.

## 8. Visual review protocol

Use a render artifact produced by the exact source commit under review; do not substitute an image from an earlier opaque-shelf candidate. At native resolution, assess:

1. Does the shelf read as shallow, layered water rather than a turquoise plate or detached halo?
2. Does the substrate remain perceptible through the water gradient?
3. Does the outer shelf join the open ocean without a specular or colour ring?
4. Are the two wave fields broad and quiet, without beating, flicker or distracting repetition?
5. Are the island silhouette, camera framing, sandy rim and negative-space balance preserved?

Automated pixel-region checks establish scene presence only. They cannot certify these aesthetic properties.

---

**Current disposition:** the preceding candidate is technically verified. The current phase-continuity refinement is awaiting its own exact-head CI and CodeQL evidence. Visual inspection, native desktop checks, target-GPU measurements and maintainer acceptance remain open.



## Superseding source update — long-uptime wave precision — 28 December 2026

The current source head is `0851910c4faa0803ecb583df45a6db5faefb3872`. It improves the preceding independent-phase implementation by performing elapsed-time multiplication and modulo reduction in `f64`, then narrowing only the bounded phase values to the `f32` shader uniform. The application now reads Bevy's double-precision elapsed-seconds value. This avoids progressively losing sub-frame phase precision as uptime grows; the regression test now exercises a one-billion-second elapsed-time input as well as both individual wrap boundaries.

This is a narrowly scoped numerical-stability improvement. The shader's spatial fields, phase rates, ±3.5% luminance envelope, mesh, transparency, camera, terrain, shoreline and composition are unchanged. It introduces no dependency, geometry or per-frame mesh work.

Exact-head CI [52192700003](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192700003) and CodeQL [52192700016](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192700016) have been created for this source revision and were pending at the time of this documentation update. No result from the preceding `4c30880` run is being attributed to this newer source. Until the exact-head workflows complete and a fresh render artifact is published, the preceding `e84d242` source remains the last fully verified render baseline.

M1 remains **ACTIVE / NOT ACCEPTED**. Visual inspection of the translucent-water render, native desktop resize/F11 validation, target-GPU frame pacing and idle-resource observations, and maintainer sign-off remain open. M2 remains **NOT STARTED**.


## Regression evidence refinement — 28 December 2026

The current candidate `7f6c61628cc16fa68958fcc6df8f6652ee37172e` adds a precision-sensitive assertion: at (10^9) seconds, adding one millisecond must advance each wave phase. It also explicitly checks the expected wrap orientation for each independently signed phase before checking trigonometric continuity. This makes the tests discriminate against loss of millisecond resolution in a single-precision elapsed-time path.

Exact-head CI [52192943212](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943212) was queued and CodeQL [52192943230](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943230) pending at the time of this update. No render from this revision is available yet.
