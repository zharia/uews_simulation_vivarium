# Visual style guide

## Art direction

Vivarium should feel like a beautifully observed fragment of nature: immersive, atmospheric, organic and quietly wondrous. The first environment is a tropical island ecosystem, not a stylised game level or a scientific visualisation.

The visual language should balance naturalistic form with deliberate artistic composition. Aim for a premium animated nature diorama with convincing depth, coherent light and rich environmental detail. Avoid toy-like proportions, generic low-poly game aesthetics, glossy science-fiction interfaces and sterile technical visualisation.

## Mood

- Lush, warm, humid and alive.
- Serene rather than saccharine; mysterious rather than fantastical.
- Detailed at close range, composed and readable at a distance.
- Natural variation without visual noise.
- Cinematic light without theatrical excess.

The island should feel like a place with its own weather and rhythms, not a static backdrop.

## Composition and camera

- Treat the environment as a coherent landscape with a clear visual hierarchy.
- Establish a recognisable island silhouette, shoreline, water plane, vegetation masses and open sky.
- Use foreground, middle-ground and background layers to create depth.
- Preserve negative space so inhabitants and environmental events remain legible.
- Prefer a stable, considered observer camera. Movement should be slow and purposeful; avoid game-like camera controls, aggressive orbiting and constant dramatic reframing.
- The composition must work when viewed for long periods and from typical desktop viewing distances.

## Shape language

- Organic silhouettes, varied scale and species-specific profiles.
- Avoid obvious repetition, mirrored duplicates and mechanical motion.
- Vegetation should have layered canopies, irregular branching and natural clustering.
- Inhabitants should have believable proportions and readable movement, without exaggerated mascot expressions or humanoid acting.
- Reuse assets intelligently, but vary orientation, scale, animation phase and placement to avoid an assembled-from-clones appearance.

## Colour

Use a restrained tropical palette:
- Deep ocean blues and blue-greens.
- Turquoise and jade in shallows and sheltered water.
- Layered botanical greens, from shadowed emerald to sunlit yellow-green.
- Warm sand, weathered stone and muted earth.
- Atmospheric sky tones that shift naturally through dawn, day, dusk and night.

Saturation should be selective. Reserve the brightest colour for sunlight, water glints, flowers or meaningful focal details. Avoid uniformly saturated foliage and electric neon accents.

## Lighting and atmosphere

- Use physically plausible directionality as a visual aid, not as a mandate for general-purpose physical simulation.
- Support a coherent day/night cycle with gradual transitions.
- Let cloud cover, humidity, haze and weather influence light and distance.
- Use soft shadows, ambient occlusion and reflections judiciously, with quality scaling for hardware.
- Storms should have depth and atmosphere, not constant dramatic lightning.
- Night should retain enough environmental readability to feel inhabited without looking artificially illuminated.

## Water and weather

Water is a defining visual element. Prioritise layered motion, shoreline interaction, changing reflections, gentle wave variation and convincing shallow-water colour. Do not pursue computationally expensive fluid mechanics for their own sake.

Weather should be perceptible through several coordinated cues: cloud formations, light, wind response in foliage, water surface, precipitation and ambient sound. Changes should unfold over time rather than switch abruptly between presets.

## Animation and motion

- Motion should be continuous, organic and species-appropriate.
- Use eased acceleration and deceleration; avoid linear starts/stops and mechanical oscillation.
- Give inhabitants varied timing and individual phase so groups do not move in synchrony.
- Locomotion should communicate weight, intent and interaction with terrain.
- Wind response should propagate through vegetation at varied amplitudes and phases.
- Avoid excessive idle motion, twitching, jitter, clipping and visibly looping cycles.
- Animation must remain calm and natural at all supported frame rates.

## Materials and detail

Prefer coherent material response and silhouette quality over indiscriminate texture density. Materials should respond consistently to light and weather. Use detail to support scale and habitat identity, not to overwhelm the composition.

## Interface style

The ordinary experience should have almost no persistent interface. When controls are visible, they should be restrained, unobtrusive and visually subordinate to the world. Use typography sparingly, clear hierarchy, generous spacing and subtle transitions. No HUD, minimap, quest markers, health bars, inventory panels, score displays or game-like overlays.

## Performance as an art constraint

Visual ambition must be scalable. Use level of detail, culling, instancing, impostors or simplified distant motion where appropriate. Keep idle rendering and simulation costs low. A stable, graceful scene is preferable to expensive effects that compromise sustained operation.

## Asset integrity

Maintain provenance for every external asset. Visual consistency does not override licensing, attribution or redistribution requirements.
