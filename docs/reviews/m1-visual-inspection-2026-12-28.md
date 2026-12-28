# M1 visual inspection — exact-head render — 28 December 2026

**Source:** `7f6c61628cc16fa68958fcc6df8f6652ee37172e`  
**Artifact:** `vivarium-m1-render`, ID `18009198241`  
**Image:** `1280×720`, SHA-256 `2724a32488758d14249034087180da18d4e755c08f92a2547d82c8de794fb847`  
**Review type:** direct inspection of the exact-head PNG at native resolution. This is not maintainer sign-off and cannot assess animation or target-GPU behaviour.

## Findings

| Area | Disposition | Observation |
|---|---|---|
| Island silhouette | CONCERN | The coast is irregular, but the landform reads primarily as a small, horizontally stretched oval. |
| Terrain relief | CONCERN | Broad upland relief is visible, though the green interior reads as a smooth, soft mound. The image does not communicate a richly articulated habitat. |
| Sandy rim | CONCERN | A continuous pale rim is clearly visible, but it is broad and nearly uniform in colour and surface character. |
| Shallow-water shelf | FAIL — NOT VISUALLY ESTABLISHED | No distinct turquoise coastal shelf, transparent layering or visible substrate contribution can be identified in this still. The beach meets an apparently uniform blue field. |
| Ocean | CONCERN | The frame shows a broad blue field with a vertical tonal gradient. No wave structure or surface highlights are discernible in this still. Motion remains unassessed. |
| Sky and atmosphere | CONCERN | The upper field is a smooth blue gradient; no visible cloud structure or meaningful atmospheric depth cue is apparent. M1 does not require dynamic weather. |
| Overall composition | CONCERN | The island occupies a small central portion of the frame. Most of the image is uninterrupted blue negative space. This is consistent with the protected miniature-island composition, so it is not grounds to change the camera or scale during this gate. |

## Decision

The image proves that the application renders the island scene, but it does **not** establish visual acceptance of the shallow-water treatment. The shelf is not visually legible in the supplied still, despite the source implementation and automated checks. The scene also remains a sparse island blockout rather than a visibly inhabited ecosystem; inhabitants and vegetation are later milestones and must not be smuggled into M1.

This is a concrete visual finding, not a request for another cosmetic variation. The next M1 action is to establish whether the shallow shelf is genuinely present and legible in a running native render, then correct that specific defect only if it is reproducible. Do not alter the approved camera, island footprint, coastline, ocean datum or composition to disguise it.

## Limits

- A single still cannot verify water animation, flicker, temporal continuity or phase stability.
- The llvmpipe capture cannot establish physical-GPU frame pacing, idle power or resource cost.
- This review does not perform the native desktop F11/resize checks.
- The review does not accept M1. Native desktop and target-hardware gates remain open.
