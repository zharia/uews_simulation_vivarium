# Product design guide

## Product definition

Vivarium is a desktop ambient-world experience and screensaver. It presents a persistent, autonomous tropical island ecosystem whose inhabitants and environment continue to change without requiring an observer.

The experience is contemplative, quietly captivating and self-sufficient. It should feel less like operating software and more like looking through a window into a world that was already there and will continue after the window closes.

This guide is subordinate to [the Project Mandate](../../PROJECT_MANDATE.md), which defines the hard scope boundary. Its visual presentation requirements are specified by the canonical [Visual Style Guide](../style/visual-style-guide.md), which governs the illustrated-naturalism art direction, cel-shading, palette, composition and motion language.

## Experience principles

### 1. Observe, do not operate

The default mode is passive observation. The world must be active without user input. Controls should be few, obvious and operational: for example, pause/resume, environment selection when multiple finished environments exist, and restrained presentation settings.

No creature command interface, construction tools, resource controls, scenario authoring or gameplay UI.

### 2. A world, not a sequence

Avoid scripted loops that visibly repeat. Use autonomous state, environmental variation, seeded variation and event-driven behaviour to create continuity. Events should arise from world conditions and inhabitant behaviour rather than a sequence of player-facing objectives.

### 3. Quietly legible complexity

The ecosystem may be complex internally, but the presentation should remain calm and intelligible. Important behaviour should be readable through movement, proximity, environmental response, sound and subtle visual cues. Do not expose debug values or simulation dashboards in the ordinary experience.

### 4. Discoverability without demands

Reward attention with occasional moments: an animal emerging from cover, a change in weather, a feeding interaction, a tide revealing shoreline, or a distant flock crossing the sky. Never demand that the observer catch an event, act before a timer expires or maintain a streak.

### 5. Continuity with restraint

Persist enough state to make return visits meaningful. Use versioned, robust persistence and graceful recovery. Do not turn persistence into inventories, character progression, achievements or player save slots.

## Experience modes

The product should privilege a full-screen ambient presentation. A minimal configuration surface may expose only settings necessary to operate the application: display behaviour, quality/performance preference, audio level, pause/resume and world choice where supported.

Diagnostics, profiling and developer inspection belong in separate development tooling or explicitly enabled diagnostic builds. They must not leak into the normal screensaver experience.

## Temporal design

Different phenomena should evolve at appropriate timescales:
- Fast: locomotion, immediate reactions, local interactions.
- Medium: feeding, resting, social behaviour, short weather changes.
- Slow: tides, vegetation growth, population balance, seasonal or long-term environmental drift.

Use simulation scheduling that reflects these timescales. The renderer must not dictate the rate at which the world exists.

## Audio

Audio is environmental, spatial where useful, and subordinate to the visual experience. Prefer a restrained soundscape with meaningful variation over constant dense playback. Provide a simple master mute/volume control. Avoid dialogue, UI chatter, reward sounds, musical scoring that implies game progression, or attention-demanding alerts.

## Accessibility and comfort

- Avoid aggressive flashes, abrupt full-screen transitions and unnecessarily rapid motion.
- Provide sensible audio controls.
- Maintain readable contrast for any interface elements.
- Respect display and power-management conventions.
- Ensure the experience can be left running unattended without modal prompts or urgent notifications.

## Product acceptance

A feature is acceptable only if it strengthens autonomous life, ecological coherence, temporal continuity, atmosphere, quiet discovery, craft or ambient operation; remains within the Project Mandate; and has a proportionate performance and maintenance cost.
