# Vivarium production toolchain

**Status:** Accepted production direction; individual integrations remain milestone-gated  
**Scope:** Offline creation, conditioning, inspection and validation of Vivarium assets  
**Runtime rule:** all production tools remain external. M1 runs the pinned RootCause CLI offline and embeds only its versioned R16 heightfield asset; no RootCause Rust crate, CLI, MCP server or WASM package is shipped or invoked by the application.

## Tool responsibilities

| Tool | Vivarium role | Use | Not responsible for |
|---|---|---|---|
| [RootCause](https://github.com/wrong-nebula/rootcause) | M1 offline tropical terrain source; preferred natural-world generator | M1: pinned CLI `biome_world("01_tropical_moist")` recipe, deterministic R16 heightfield, provenance and diagnostic exports; M3+: broader CLI-generated terrain, geology, coastal landforms, drainage, biome flora and reproducible world assets | Hard-surface/parametric product geometry; Vivarium's authoritative weather, ecological succession, inhabitant behaviour, Bevy rendering or final art direction |
| [Sculta](https://github.com/wrong-nebula/sculta) | Designated hard-surface and procedural geometry producer | Parametric/polyhedral modelling, B-rep/CSG and boolean operations, assemblies, bevels, shells, sweeps/lofts, spatial contracts, mesh creation and GLB/CAD interchange | Natural-world terrain/biome generation, rigging/animation, static-mesh conditioning or Bevy runtime authority |
| [Hullyeah](https://github.com/wrong-nebula/hullyeah) | Conditional static-mesh conditioner | Inspect, repair, decimate, UV-pack, bake maps, create static LODs and collision representations where needed | Mandatory processing of every mesh; default processing of skinned/animated assets |
| [BoneDry](https://github.com/wrong-nebula/bonedry) | Preferred articulated-asset production tool | Rigging, skin binding, IK, authored/baked clips, animation lint and preview | Runtime behaviour selection, ecological state, default per-frame physics |
| [Jolteon](https://github.com/wrong-nebula/jolteon) | Optional offline visual diagnostic renderer | Reproducible stills/contact sheets, material/geometry inspection and optional path-traced references | Bevy compatibility, Vivarium cel-shading fidelity, runtime performance or final visual approval |
| [Goal Planner](https://github.com/wrong-nebula/planner) | Optional future workflow orchestrator | Typed multi-tool dependency graphs, cached outputs and reproducible multi-stage builds | A prerequisite for the initial direct-CLI workflow |

## M1 RootCause CLI integration

M1 generates its base tropical landform offline with the pinned RootCause CLI, using `assets/recipes/m1-tropical-island.rcp`. The recipe evaluates `biome_world("01_tropical_moist", weather="fair", road=false, size=129, tex_res=512, density=0.0, seed=42)` at RootCause revision `3c993c50bb1ac86576d937660b1fc7a65131b9a1`.

The generation workflow verifies that a repeated evaluation produces byte-identical R16 heightfield data, exports diagnostic/look-development evidence, and commits the normalized 129×129 uint16 little-endian heightfield plus provenance to `assets/generated/rootcause/m1/`. Vivarium embeds and samples that static source field, then owns the island outline, coastal shelf, beach transition, ocean, Bevy materials and presentation. No terrain generation or RootCause code runs at application startup.

The full CLI bundle remains available as a CI artifact for review. Its tropical-moist biome tile is a source field, not a finished island; the Vivarium coastline adapter remains necessary. M3 extends this proven offline workflow to the wider natural-world asset family.

## Why this composition

RootCause and Sculta are complementary producers, not substitutes: RootCause creates natural-world source assets; Sculta creates designed hard-surface, parametric and constrained geometry (for example constructed props, architectural elements, fixtures, engineered structures and deliberately modelled assemblies). Hullyeah is downstream and conditional: it should only alter a static mesh when inspection shows a real defect or optimisation need. BoneDry operates on geometry after static conditioning and produces articulated assets with baked animation. Jolteon can provide a separate diagnostic view of generated assets. The accepted result is then tested in the actual Bevy application.

```text
                 RootCause recipe + seed
                           |
                           v
          terrain / geology / coastal flora / water
                           |
                           +-------------------------------+
                                                           |
Sculta recipe + parameters + constraints                  |
             |                                             |
             v                                             v
     designed geometry ------------------------------> candidate GLB
                           |
                 static mesh only, if needed
                           v
                      Hullyeah
                           |
                 articulated asset, if needed
                           v
                       BoneDry
                           |
                Jolteon diagnostic (optional)
                           |
                           v
              independent format inspection
                           |
                           v
               actual Bevy import and review
                           |
                           v
               accepted asset + provenance
```

This is not a compulsory linear chain. A static rock may go RootCause → Bevy without Hullyeah or BoneDry. An inhabitant may use an independently authored source mesh and then BoneDry. A clean mesh should not be degraded by unnecessary processing.

## RootCause suitability and limitations

The reviewed RootCause source contains tropical-moist, tropical-dry, mangrove and coastal-headland biome categories, and tropical forms including banana, tropical palm, mangrove-stilt and tropical-broadleaf plants. It also describes terrain erosion, drainage, coastal waves, geological forms, deterministic seeds and GLB/world-bundle exports.

This is a strong fit for the island's natural asset source. It is not yet proven to produce the exact Vivarium island composition, all required species, freshwater features or a Bevy-ready GLB without conversion. The first M3 compatibility proof must examine the actual generated files and the current Bevy importer.

RootCause also has sky, clouds and weather generation/presentation capabilities. Vivarium may use these as offline reference material, but its M2 weather system remains authoritative. Do not substitute RootCause's weather presets or target-engine shaders for the Vivarium causal weather model and Bevy rendering.

## Adoption states and reviewed revisions

The immutable commits below are the review baseline observed on 2026-12-26. They are not claims that the binaries have been built, that the tools are mutually compatible, or that Vivarium integration has passed. Before production use, check out the exact SHA in [toolchain-lock.toml](toolchain-lock.toml), inspect its licence and build it locally. Update the lock only through [Runbook 07](../runbooks/07-upgrade-toolchain.md).

| Tool | Reviewed revision | Declared licence | State |
|---|---|---|---|
| RootCause | `3c993c50bb1ac86576d937660b1fc7a65131b9a1` | MIT; bundled PBR pack separately declares CC0 | Preferred natural-world producer; Bevy compatibility proof pending |
| Sculta | `6b63c235f32a2a57ebeb0b914f04cd6b4e669208` | GPL-3.0-or-later | Designated hard-surface/procedural geometry producer; optional per asset; licence/distribution review required |
| Hullyeah | `8f1f97c746dcc5f4b2a5a5c859e2705a7d86d4ec` | MIT OR Apache-2.0 | Accepted conditional utility; use only for static meshes |
| BoneDry | `d9e347466d24891163e0ead9c23fe6a5d262b4a3` | MIT OR Apache-2.0 | Preferred articulated-asset tool; Bevy playback proof pending |
| Jolteon | `69f0825a118a519257e09b38261cd80d39f4ec34` | MIT | Optional diagnostics; not a Bevy oracle |
| Goal Planner | `f167f36f7fb47bd607c7d8f870a0a46c51f51986` | MIT OR Apache-2.0 | Optional; direct CLI workflow first |

Licences above describe the reviewed upstream repositories, not generated assets or third-party inputs. Every source texture, model, data file and recipe input still needs its own provenance and redistribution review. The asset sidecar is authoritative for each accepted deliverable.

## Superseded, optional and deferred tools

- **GeoMeshy:** superseded as the preferred natural-world generator. Do not create new recipes for it.
- **Sculta:** designated hard-surface and procedural geometry producer; it is retained in the toolchain and is not superseded by RootCause. Invoke it when an asset needs designed/parametric geometry; it is not a mandatory stage for natural assets. The upstream project declares GPL-3.0-or-later, so review the tool's own redistribution obligations and the provenance/licences of all inputs and outputs before distribution. Do not assume that merely running Sculta as a separate offline tool automatically relicenses independently generated assets under GPL.

- **NeDO-Web-Sim:** research reference only. Do not add its browser/WebGPU runtime; follow the tiered shader/kinematic decision.
- **Goal Planner:** optional, not required now. Its use must not add a dependency to Vivarium or obscure the provenance and explicit steps of the underlying tools.

## Coordinate, format and authority boundaries

- RootCause and BoneDry document a right-handed Z-up authoring convention in their core DSLs. Do not assume the exported GLB is correctly oriented for the Vivarium scene. Inspect the actual asset, document its coordinate basis and perform one explicit, reproducible conversion if required.
- Bevy is the final import target. Godot/Unity/Unreal integration kits do not prove Bevy compatibility.
- Preserve mesh/node names, material slots, scale, origin, bounds and hierarchy through each handoff.
- Keep geometry production, static-mesh conditioning and articulated-asset production distinct. Sculta produces designed geometry; Hullyeah conditionally repairs/optimises existing static meshes; BoneDry produces rigs, skin bindings and animation. Do not treat Hullyeah as a replacement for Sculta.
- Keep runtime assets in glTF 2.0/GLB unless a documented Bevy capability requires another format.
- Never embed generator, conditioner, renderer or planner execution in the shipped application.

## Runbooks

The [runbook index](../runbooks/README.md) is the operational authority. Runbooks standardise setup, natural-world generation, hard-surface geometry production, conditioning, rigging, visual review, acceptance and tool upgrades. A workflow change must update the runbook and the relevant design/toolchain record together.
