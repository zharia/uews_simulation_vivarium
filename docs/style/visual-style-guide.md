# Vivarium visual identity and rendering standard

**Status:** Foundational design specification  
**Authority:** Canonical visual art direction for the Vivarium product, first island environment, assets and presentation  
**Product boundary:** [Project Mandate](../../PROJECT_MANDATE.md)  
**Implementation order:** [Implementation Roadmap](../implementation-roadmap.md)  
**Related experience guidance:** [Product Design Guide](../design/product-design-guide.md)

## 1. Identity

**Vivarium — Life, unfolding.**

Vivarium is a living illustration: a beautifully composed natural world, rendered with the dimensionality of a 3D environment and the deliberate visual language of fine animated illustration.

Its defining treatment is **refined stylised naturalism with elegant, material-aware cel-shading and restrained continuous animation**. The result should feel tactile, atmospheric, organic and quietly wondrous.

The target is neither photorealism nor cartoon. It is not a low-poly game, a generic toon filter, a painterly 2D backdrop, or a technical visualisation. Natural forms are selectively simplified and art-directed; light and shadow give them sculptural clarity; colour and surface detail retain warmth; motion makes the scene feel inhabited.

The world must remain beautiful when observed for seconds, compelling over minutes and calm over hours.

### 1.1 Art-direction statement

> A tropical world rendered like an exquisite animated natural-history illustration: sculpted organic forms, painterly material character, graphic yet nuanced light, atmospheric depth and subtle life in every moving element.

### 1.2 Desired qualities

- **Distinctive:** recognisable silhouettes, considered colour relationships and a coherent rendering signature.
- **Organic:** forms and motion arise from natural structure, not repeated mechanical patterns.
- **Elegant:** restraint, hierarchy and negative space; no gratuitous effects.
- **Illustrative:** deliberate tonal grouping and designed surface detail, not an indiscriminate photographic treatment.
- **Atmospheric:** convincing distance, humidity, light, weather and time of day.
- **Alive:** subtle, coordinated environmental motion and credible inhabitant behaviour.
- **Enduring:** visual comfort and composition suitable for unattended, long-duration display.

## 2. Visual principles

These principles take precedence over individual effects or asset trends.

1. **Shape before detail.** A convincing silhouette and readable large-scale composition matter more than texture density.
2. **Light describes form.** Cel-shading should clarify volume and material, not flatten the world into graphic cut-outs.
3. **Material character is specific.** Foliage, water, sand, rock, cloud and animal surfaces share an art direction, not one identical shader.
4. **Depth remains continuous.** Graphic tonal bands coexist with atmospheric perspective, soft ambient illumination and nuanced reflections.
5. **Motion has causes.** Wind, water, light and inhabitants respond to shared world conditions; arbitrary independent oscillation is avoided.
6. **Detail is hierarchical.** Stronger detail and contrast belong near the focal region; distant forms simplify gracefully.
7. **Restraint creates distinction.** No permanent outlines, excessive saturation, noisy textures, gratuitous particles or constant dramatic weather.
8. **The world is the interface.** Persistent UI, labels and overlays must not compete with the environment.

## 3. Rendering language: refined cel-shading

Cel-shading is a central visual signature, but it must be implemented as a family of related material treatments rather than a universal post-process.

### 3.1 Tonal structure

Use a small, controlled number of readable lighting regions:

- **Light:** direct illumination and selected sun-facing accents.
- **Mid-tone:** the principal material colour and broad form.
- **Shadow:** a deliberate darker region that describes orientation and overlap.
- **Ambient influence:** soft, continuous fill that prevents shadow regions from becoming dead, black cut-outs.

As a starting art-direction target, use approximately three principal direct-light tonal regions, with continuous ambient contribution. This is a visual target, not a mandate for a particular shader algorithm or hard-coded threshold count.

Transitions may be crisp where they clarify a form, but should be softened or varied where a hard boundary would look mechanical. Avoid posterisation, banding, temporal flicker and unstable thresholds as the camera or light moves.

### 3.2 Outlines and contours

- Do not outline every object with a uniform black stroke.
- Prefer selective edge accents based on silhouette, overlap, curvature or material boundaries.
- Use darkened local colour rather than pure black in most cases.
- Keep contours restrained at distance; allow small details to disappear naturally.
- Avoid halos, doubled edges, noisy normal-based outlines and temporal crawling.

An outline is an optional compositional accent, not a substitute for good shape design, lighting or material separation.

### 3.3 Preserve depth and light

Cel-shading must coexist with:
- soft ambient illumination and indirect colour influence;
- atmospheric perspective and distance haze;
- contact and cast shadows where useful;
- controlled specular response and reflections;
- gradual changes in illumination through the day;
- material-specific translucency or subsurface-like response where visually valuable.

Do not quantise every lighting contribution. In particular, avoid flattening the sky, atmospheric haze, water reflections or all indirect illumination into the same tonal bands as opaque foliage.

### 3.4 Material-specific treatment

| Material family | Visual treatment | Avoid |
|---|---|---|
| Foliage | Clear light/shadow grouping, layered greens, subtle translucency, varied leaf response | Uniform green cards, black outlines around every leaf |
| Bark and wood | Sculpted planes, restrained grain and warm/cool tonal variation | High-frequency procedural noise |
| Rock | Broad faceted planes, mineral colour variation, softened weathering | Generic grey low-poly rocks |
| Sand and soil | Quiet tonal variation, subtle granular detail, warm reflected light | Repeating noisy textures |
| Ocean | Layered blue-green colour, broad animated forms, controlled highlights and shoreline variation | A single flat toon-blue plane or expensive realism for its own sake |
| Shallows | Transparent-looking colour layering, visible substrate influence and gentle value transitions | A hard colour boundary at the waterline |
| Clouds | Sculptural masses, soft internal value transitions and atmospheric integration | Outlined cotton-ball shapes |
| Inhabitants | Readable anatomical volumes, restrained tonal grouping and material-specific highlights | Toy-like plastic, mascot expressions or generic black contouring |

## 4. Colour system

The palette is botanical, coastal, mineral and sun-warmed. It should feel rich without becoming uniformly saturated.

### 4.1 Foundational palette

The following values are the initial reference palette for art direction. They are starting tokens, not immutable per-pixel constraints. Lighting, weather, material and time of day may move colours naturally.

| Token | Hex | Intended role |
|---|---|---|
| Deep mangrove | `#102D2B` | Deep botanical shadow, dark foliage |
| Canopy green | `#286B50` | Principal vegetation |
| Sunlit foliage | `#79A96B` | Illuminated leaves and grasses |
| Limestone | `#D9B982` | Sand, pale rock, warm earth |
| Lagoon | `#287C91` | Sheltered and shallow water |
| Deep ocean | `#174B68` | Open water and cool depth |
| Golden light | `#E7A66C` | Warm sunlight and selective accents |
| Cloud pearl | `#DCE4D9` | Cloud light, mist and pale highlights |

### 4.2 Colour rules

- Build colour from related families rather than isolated saturated swatches.
- Reserve the brightest values for sunlight, water glints, selected flowers and meaningful focal details.
- Use warm/cool contrast to distinguish sunlit and shaded planes without relying on black.
- Keep vegetation varied: deep emerald, olive, jade, yellow-green and muted blue-green according to species, light and moisture.
- Water should transition between deep ocean, coastal blue-green, turquoise shallows and substrate-influenced sand tones.
- Let dawn, midday, dusk, night and weather shift the whole scene coherently.
- Avoid neon accents, uniformly vivid foliage, candy colours and arbitrary per-asset palettes.

### 4.3 Time-of-day colour behaviour

The same environment should read as one coherent place through changing light:
- **Dawn:** cool atmosphere gradually warmed by low-angle sunlight.
- **Day:** clear colour separation, rich botanical greens and luminous coastal water.
- **Late afternoon:** warmer directional light and longer sculptural shadows.
- **Dusk:** restrained warm horizon, cooler land and water shadows.
- **Night:** blue/cool ambient readability, subdued highlights and preserved silhouettes.

These are compositional targets. Do not add a complicated colour-management framework solely to encode them.

## 5. Composition, landscape and camera

### 5.1 Landscape hierarchy

The island should read as a complete, coherent place. Establish a hierarchy among:
1. recognisable island mass and horizon;
2. shoreline and ocean;
3. major vegetation masses and distinctive silhouettes;
4. open clearings and focal regions;
5. small details and inhabitants.

Use foreground, middle-ground and background to create depth. Preserve negative space for sky, water and the movement of inhabitants. Avoid filling every visible area with foliage or detail.

### 5.2 Observer camera

- The default camera is a calm, considered vantage point.
- Composition should work at common desktop aspect ratios and viewing distances.
- Avoid game-like free movement, aggressive orbiting, constant reframing and attention-seeking camera motion.
- Any camera movement must be slow, purposeful and comfortable over long periods.
- Important environmental activity should remain legible without forcing the observer to search a busy frame.

### 5.3 Visual rhythm

Balance dense and open regions, warm and cool regions, detailed and simplified regions, stillness and movement. Repetition should create natural rhythm rather than obvious tiling or procedural scatter.

## 6. Lighting and atmosphere

Lighting is a principal compositional instrument.

- Establish one coherent dominant daylight direction.
- Use broad ambient illumination to preserve readable shadow colour.
- Use contact shadows and occlusion selectively to anchor forms.
- Allow cloud cover and weather to alter illumination and contrast.
- Use humidity and haze to separate distance layers and soften the horizon.
- Keep atmospheric transitions smooth even where direct surface lighting is cel-shaded.
- Avoid excessive bloom, lens flare, exaggerated god rays and constant dramatic contrast.
- Night must be legible without looking artificially lit.

Visual plausibility is the objective; this does not authorise a general-purpose global-illumination or atmospheric-scattering research project.

## 7. Water, weather and environmental response

Water is a major visual signature of the first environment. It should have layered motion and depth cues without requiring fluid simulation.

- Distinguish open ocean, coastal water and shallow lagoon through colour, scale and motion.
- Use broad, slow wave structure with smaller secondary detail only where visible.
- Integrate shoreline motion, foam and wet/dry transitions with restraint.
- Keep reflections and highlights controlled; avoid glittering noise.
- Cloud movement, wind, light, water and vegetation should feel coordinated.
- Weather transitions should evolve rather than snap between unrelated visual presets.
- Rain and storms should alter the atmosphere and surfaces without becoming constant spectacle.

## 7.1 Weather as a visual system

Weather presentation is governed by the [Weather and Environmental Systems Specification](../design/weather-and-environmental-systems.md). Visual effects must reflect shared authoritative conditions and remain coherent across the island.

- Build a varied sky through evolving cloud forms, spatial cloud cover, moving shadows and atmospheric depth; avoid global sky-preset swaps.
- Give showers and storms a readable spatial footprint, rain direction and relationship to wind.
- Let overcast, rain and cloud shadows alter illumination without flattening the cel-shaded material language.
- Differentiate mist, haze and rain by depth, density and scale; preserve legibility.
- Make lightning event-driven, brief and compositionally controlled; avoid repeated full-frame white flashes.
- Let ocean roughness, wave scale and direction respond to the same wind/storm inputs used elsewhere.
- Show aftermath: wet surfaces, runoff, lingering pools, mist and gradual clearing should outlast the precipitation effect.
- Reserve rainbows for suitable sun/rain geometry and use them sparingly. Treat them as weak atmospheric scattering: broad feathered edges, continuous colour blending, low-to-moderate saturation, non-uniform luminance and distance/haze integration. No crisp discrete stripes, hard silhouette, uniformly opaque arc or conspicuously synthetic colour.
- Weather audio should be restrained, spatially coherent and subordinate to the visual environment.

Weather must remain beautiful in calm conditions. Dramatic effects are occasional accents, not the default atmosphere.

## 8. Shape language and asset design

### 8.1 Organic form

- Prioritise distinctive, species-appropriate silhouettes.
- Use controlled exaggeration to improve readability, not caricature.
- Vary branching, leaf arrangement, canopy profile, rock strata and shoreline contours.
- Avoid obvious mirrored duplicates, repeated asset clusters and uniform spacing.
- Use broad shape masses first; add small detail only where it survives the intended viewing distance.
- Inhabitants should have believable proportions and readable movement, without mascot-like facial acting.

### 8.2 Stylised naturalism, not generic low-poly

Faceted forms may be used when they support the sculptural language, but polygon count is not an art direction. Do not equate cel-shading with low-poly geometry. Silhouette, surface planes, tonal design and material response must be deliberate.

### 8.3 Asset review

Review every candidate asset:
- in silhouette and against its intended environment;
- close-up, at normal viewing distance and at its expected distant scale;
- under representative daylight, shade and weather;
- beside other assets from its material and ecological family;
- for repeated patterns, scale inconsistencies and visual noise;
- for provenance, licence, technical quality and runtime cost.

The [procedural asset pipeline](../design/procedural-asset-pipeline.md) and asset provenance schema govern production and acceptance. An asset is not accepted merely because it was successfully generated.

## 9. Animation and motion language

Motion should make the world feel alive without making it restless. It should be continuous, causally grounded and varied.

### 9.1 General motion principles

- Use eased acceleration and deceleration.
- Avoid constant-amplitude, perfectly periodic movement.
- Give related elements phase variation and appropriate response delays.
- Use anticipation, follow-through and settling where they improve organic readability.
- Keep motion amplitude appropriate to scale and viewing distance.
- Avoid twitching, jitter, popping, clipping and visibly short loops.
- Allow meaningful stillness; not every object should move continuously.

### 9.2 Environmental motion

- **Wind:** a shared environmental signal drives coherent but varied responses across foliage and other affected elements.
- **Vegetation:** motion propagates from larger structures to smaller leaves/fronds, with restrained secondary response.
- **Water:** broad wave movement and smaller surface changes should have distinct scales and speeds.
- **Clouds:** slow, coherent drift plus genuine shape evolution in the solver-driven density field. Show advection, buoyant growth, turbulent mixing, evaporation, softening/diffusion at edges, fragmentation and dissipation. Billow animation may enrich this motion but must not masquerade as cloud evolution when the density field itself is static.
- **Light:** changes follow world time and weather smoothly.

### 9.3 Inhabitant motion

Movement should communicate weight, intent and interaction with terrain. Gait, pauses, turning, head orientation, rest and foraging should be species-appropriate. Individuals should not move in synchrony unless the behaviour genuinely calls for it.

### 9.4 Technical boundary

Use the least expensive technique that meets the visual requirement. The existing [bounded deformable-motion specification](../design/deformable-motion.md) defines the tiered approach. GPU deformation remains presentation-only; it must not become authoritative ecological state.

## 10. Materials, textures and surface detail

- Prefer a small, coherent material vocabulary over a large collection of unrelated bespoke effects.
- Use hand-authored or procedurally generated surface variation to reinforce form and material identity.
- Avoid high-frequency noise that shimmers at distance.
- Texture detail should support shape, scale and habitat; it must not compete with silhouette or lighting.
- Use roughness, reflectance and translucency differently for stone, sand, foliage, bark, water and animal surfaces.
- Keep material response stable under changing light; avoid sudden tonal popping.
- Use texture resolution and complexity appropriate to actual screen coverage.

## 11. Interface and brand expression

The normal experience should have almost no persistent interface. The environment is the principal content.

When controls or configuration surfaces are shown:
- use restrained editorial typography and a clear hierarchy;
- prefer generous spacing and quiet transitions;
- use the established botanical/coastal palette with sufficient contrast;
- keep controls compact, obvious and subordinate;
- avoid HUDs, minimaps, labels over inhabitants, quest markers, health bars, inventories, scores and game-like overlays.

The wider project identity should use the same visual principles:
- **Logo:** simple, distinctive organic emblem or wordmark; avoid generic game crests and literal clip-art leaves.
- **Typography:** refined editorial face for display use, paired with a highly legible restrained sans-serif for interface and technical text.
- **Documentation and website:** generous whitespace, consistent palette, deliberate diagrams and curated environmental imagery.
- **Application surfaces:** minimal and calm; no decorative interface chrome for its own sake.

No final logo, font family or UI component library is mandated by this foundational specification. Select those only when an actual product surface is being designed and can be reviewed in context.

## 12. Performance and visual scalability

Visual quality must remain graceful across supported hardware and during unattended operation.

- Prefer instancing, culling, level of detail and simplified distant motion where appropriate.
- Reduce detail and update frequency with distance and perceptual importance.
- Avoid expensive per-frame CPU work, unnecessary GPU dispatches and continuous updates for invisible or inactive elements.
- Provide graceful quality fallbacks without changing the visual identity.
- Evaluate sustained frame pacing, memory, CPU/GPU activity and idle power, not only a single attractive frame.
- Do not introduce an effect merely because the hardware can run it.

A stable, coherent scene is preferable to a technically impressive effect that compromises long-duration operation.

## 13. Visual acceptance standard

A visual change should be reviewed as part of the complete scene, not only as an isolated asset or shader demonstration.

### 13.1 Review conditions

Where applicable, inspect:
- the intended observer camera and display aspect ratio;
- close, medium and distant scales;
- daylight, shade and at least one alternate time/weather condition once those systems exist;
- motion both at rest and during environmental change;
- a representative unattended interval;
- performance and visual fallbacks on the available hardware.

Capture screenshots or video for substantial visual changes. Record hardware, renderer settings and relevant scene conditions for performance comparisons.

### 13.2 Acceptance checklist

- [ ] The scene reads as stylised naturalism, not generic low-poly or cartoon.
- [ ] Cel-shading clarifies form without flattening depth or making every material identical.
- [ ] Colour is coherent, selective and appropriate to the environment and light.
- [ ] Silhouettes and composition remain readable at intended viewing distance.
- [ ] Materials have distinct but related visual responses.
- [ ] Motion is subtle, continuous, varied and causally coherent.
- [ ] No distracting outlines, shimmer, noise, popping, jitter or obvious repetition.
- [ ] The scene remains calm and attractive over sustained observation.
- [ ] Visual quality has a proportionate CPU/GPU/memory/power cost.
- [ ] Assets meet provenance and licensing requirements.

A checklist is a review aid, not proof by itself. Record actual observations and known limitations.

## 14. Implementation gates

This specification establishes design intent; it does not authorise work ahead of the roadmap.

| Milestone | Visual identity application |
|---|---|
| M0 — Reproducible baseline | Documentation only; do not add visual features |
| M1 — Island vertical slice | Establish composition, observer camera, land/sea/sky palette, light and the initial stylised rendering signature |
| M2 — Environment/time/weather | Validate coherent colour and lighting transitions, water, clouds, weather and shared wind response |
| M3 — Asset production | Apply silhouette, palette, material and multi-distance asset review to the first accepted family |
| M4 — Vegetation/motion | Apply foliage material treatment and tiered wind-responsive motion; inspect close/medium/distant quality |
| M5 — Inhabitants | Apply species-appropriate shape, material and animation language without mascot or game-character conventions |
| M6 — Continuity | Ensure resume and long-run transitions preserve visual stability and do not introduce abrupt presentation changes |
| M7 — Completion | Holistic art review, UI/brand consistency, quality fallbacks and sustained performance acceptance |

The [Implementation Roadmap](../implementation-roadmap.md) remains the only source of implementation order. M1 is the active implementation milestone; consult the roadmap for its current task and acceptance evidence.

## 15. Explicit visual anti-patterns

Do not introduce:
- a universal black-outline toon filter;
- indiscriminate posterisation of all lighting and materials;
- generic low-poly asset styling as a substitute for art direction;
- uniformly saturated tropical colours;
- plastic-looking foliage or toy-like inhabitants;
- excessive bloom, lens flare, particles or cinematic effects;
- constant motion, repetitive oscillation or synchronised loops;
- noisy textures and high-frequency detail that shimmer;
- a busy HUD or game-like interface;
- photorealistic effects that undermine the illustrated visual language;
- expensive rendering techniques without a demonstrated perceptual benefit.

## 16. Change control

A substantial departure from this visual identity requires an explicit design rationale and maintainer approval. Update this document when the art direction materially changes; do not silently accumulate conflicting palettes, shaders or asset conventions.

For a new material or rendering technique, record:
1. the visual problem it solves;
2. why the existing treatment is inadequate;
3. the intended material/scene scope;
4. the expected visual improvement;
5. performance and fallback implications;
6. reference captures and acceptance observations.

The aim is a coherent identity, not an ever-growing catalogue of effects.
