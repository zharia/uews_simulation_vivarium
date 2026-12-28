# M1 Water Animation — Phase Stability Engineering Note

**Date:** 28 December 2026  
**Source revision:** `0851910c4faa0803ecb583df45a6db5faefb3872`  
**Disposition:** Engineering refinement; M1 remains ACTIVE / NOT ACCEPTED

## Purpose

The coastal water material uses two broad directional wave fields. Each field is represented by a scalar phase in the fragment shader. A shared elapsed-time value previously required an arbitrary reset; independent phase wrapping removed that shared reset, but retaining elapsed time and modulo arithmetic in single precision still allowed phase precision to degrade as application uptime increased.

## Implemented approach

For elapsed time (t), the two bounded phases are:

[
\phi_1(t) = (0.11t) \bmod 2\pi
\]

[
\phi_2(t) = (-0.075t) \bmod 2\pi
\]

The CPU now obtains elapsed seconds as a 64-bit floating-point value, performs multiplication and Euclidean modulo in `f64`, then converts the two bounded results to `f32` for the GPU uniform. The shader continues to evaluate the same spatial fields and sine functions.

## Why this boundary is appropriate

- The expensive per-fragment wave evaluation remains on the GPU.
- CPU work remains constant and minimal: two scalar phase calculations and one small uniform update.
- No vertex buffers are rewritten.
- The phase values remain bounded in ([0,2\pi)), preventing unbounded uniform growth.
- Double precision retains substantially more fractional resolution at long uptimes than single-precision elapsed-time arithmetic.

## Regression coverage

The application test checks:
1. Both phases remain finite and within the expected interval.
2. Inputs include ordinary startup-scale times and (10^9) seconds.
3. Crossing the first phase's wrap boundary preserves its sine and cosine state within tolerance.
4. Crossing the second phase's independently defined wrap boundary does likewise.

These are numerical unit tests. They do not establish visual smoothness, GPU frame pacing or power consumption.

## Visual and architectural invariants

This change does not modify:
- Wave direction vectors, spatial frequencies or phase rates.
- The ±3.5% luminance modulation envelope.
- Water opacity gradient, material roughness or metallic response.
- Shallow-shelf topology, vertex colours, coastline or ocean datum.
- Terrain, RootCause source asset, camera, lighting or island composition.
- Runtime dependencies or application startup behaviour.

## Verification record

Exact-head CI: [52192700003](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192700003)  
Exact-head CodeQL: [52192700016](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192700016)

Both workflows were pending when this note was committed. No successful result or new render is claimed here. The last fully verified render baseline remains source `e84d242`, CI `52184008195`, artifact `18005578584`. That artifact must not be represented as a capture of the newer source.

## Remaining M1 acceptance gates

- Exact-head CI and CodeQL completion.
- Fresh 1280×720 render and runtime evidence from the exact source revision.
- Native-resolution inspection of water transparency, substrate contribution, shoreline continuity, outer-ocean integration and restrained animation.
- Native desktop resize and F11 round-trip validation.
- Target-GPU frame-time distribution and idle-resource observation.
- Explicit maintainer visual sign-off.

M1 remains **ACTIVE / NOT ACCEPTED**. M2 remains **NOT STARTED**.


## Regression-test hardening — 28 December 2026

Source revision `7f6c61628cc16fa68958fcc6df8f6652ee37172e` strengthens the numerical tests. At one billion seconds of uptime, the test now verifies that a further millisecond changes both bounded shader phases; this would be lost if elapsed time were first rounded to `f32`. Each independent wrap test also asserts the expected side of the seam (near (2\pi\) versus near zero) before checking sine/cosine continuity. This distinguishes a genuine wrap from a merely small trigonometric difference.

Exact-head CI [52192943212](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943212) was queued and CodeQL [52192943230](https://github.com/zharia/uews_simulation_vivarium/actions/runs/52192943230) pending when recorded. No test pass or fresh render is claimed yet.
