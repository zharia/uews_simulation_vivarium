# M1 coastal-shallows review

**Status:** Candidate implementation; visual acceptance pending  
**Implementation:** [0585ce0](https://github.com/zharia/uews_simulation_vivarium/commit/0585ce0d2517a8e0d3f03d9748a1e3d941b57444)  
**Milestone:** M1 — First rendered tropical-island vertical slice

## Purpose

Improve the transition between the approved sandy shoreline and the open tropical ocean. The previous scene placed a single deep-ocean plane directly beneath the beach. The landform itself was coherent, but the water offered no intermediate shallow-water cue.

## Implemented treatment

A dedicated annular mesh follows the island's existing irregular coastline profile. It is not a perfect circle and does not introduce another terrain generator.

| Property | Value |
|---|---:|
| Angular segments | 256 |
| Radial intervals | 12 |
| Inner radius | 1.00 × coastline profile |
| Outer radius | 1.22 × coastline profile |
| Local surface height | −0.526 m |
| World-space offset above ocean | 0.004 m |
| Generation | Once at application startup |
| Per-frame CPU work | None |

The vertex-colour gradient moves from lagoon turquoise at the beach to the existing open-ocean blue-green at the shelf's outer edge. The shelf shares the island's transform and shoreline radius function, so its inner contour remains coupled to the actual landform rather than to a separately approximated circle.

## Geometry and rendering constraints

- The approved observer camera and island footprint are unchanged.
- The RootCause R16 heightfield, source revision, provenance and terrain adaptation are unchanged.
- The beach waterline and open-ocean datum remain unchanged.
- The small vertical offset prevents the shelf and ocean plane from being coplanar.
- The shelf is opaque and uses a restrained rough material; no transparency sorting or particle effects are introduced.
- The mesh is static. It is not a wave simulation, weather system or early implementation of M2.

## Regression coverage

The application test module now verifies:

1. Expected mesh vertex count and matching position/colour attribute lengths.
2. Finite positions and colours, with fully opaque vertex colours.
3. A turquoise-to-blue colour progression from inner to outer edge.
4. Inner-edge conformity to the island's irregular coastline function.
5. A world-space surface offset of exactly 0.004 m above the ocean plane.

## Visual acceptance checklist

- [ ] The shelf reads as shallow coastal water at the approved 1280×720 observer composition.
- [ ] The turquoise gradient is visible but restrained; it does not become a bright outline.
- [ ] The outer boundary blends into the open ocean without reading as a detached annulus.
- [ ] The beach remains continuous and the shoreline does not exhibit gaps, z-fighting or intersections.
- [ ] The shelf does not compete with the green upland or consume the ocean's negative space.
- [ ] A direct side-by-side comparison confirms a net improvement over the previous render.

## Verification status

The source implementation and two regression tests are committed. Exact-head CI, fresh capture and native-resolution visual inspection are required before acceptance. The previous llvmpipe measurements are not a performance comparison for this change. Because the shelf is generated once and has no update system, its expected incremental runtime CPU cost is zero; GPU geometry cost is small but still requires observation on the rendered build.

**Decision:** candidate only. M1 remains ACTIVE / NOT ACCEPTED. M2 remains NOT STARTED.