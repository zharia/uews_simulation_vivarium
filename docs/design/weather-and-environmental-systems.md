# Weather and environmental systems specification

**Status:** Foundational design specification; implementation is milestone-gated  
**Authority:** Canonical design for weather phenomena, atmospheric conditions and environmental consequences  
**Implementation order:** [Implementation Roadmap](../implementation-roadmap.md)  
**Simulation methods:** [Simulation Methods and Practices Register](simulation-methods-and-practices.md)  
**Visual treatment:** [Visual Style Guide](../style/visual-style-guide.md)  
**Product boundary:** [Project Mandate](../../PROJECT_MANDATE.md)

## 1. Purpose

Weather is a first-class environmental system in Vivarium. It must do more than select a sky appearance or activate particle effects: it changes the physical and ecological conditions to which the island, vegetation, ocean and inhabitants respond.

The design target is a convincing, varied tropical-island atmosphere with persistent consequences. Weather arises from evolving environmental conditions, varies across the island and unfolds without observer input. A storm does not end when its rain effect stops; wet ground, freshwater, altered vegetation and behavioural responses persist and recover over appropriate timescales.

**Weather is a causal process, not a visual preset.**

This is a bounded environmental model for an ambient ecosystem, not a general-purpose meteorological simulator. It does not require full atmospheric dynamics, computational fluid dynamics or scientific forecasting fidelity.

## 2. Experience goals

The system must provide:
- A broad, recognisable range of tropical weather phenomena.
- Continuous transitions rather than abrupt global preset changes.
- Spatial variation: local showers, cloud shadows, coastal mist and uneven rainfall.
- Coherent relationships between atmospheric conditions, wind, ocean, lighting and precipitation.
- Consequences affecting habitat, freshwater, vegetation and inhabitants.
- Persistence and gradual recovery after weather events.
- Long-term variation, including wet/dry seasonal tendencies and rare severe events.
- Deterministic reproducibility for tests, with varied seeded world histories.
- Graceful quality under idle-power and performance constraints.

Weather should reward observation without becoming constant spectacle. Calm periods, gradual cloud development and ordinary trade winds matter as much as dramatic storms.

## 3. Model architecture

Use a hybrid model of continuous environmental variables, spatially varying fields, broad weather regimes and discrete events.

```text
WORLD TIME + SEED + SEASONAL TENDENCIES
                  |
                  v
       ENVIRONMENTAL DRIVERS
 solar heating / ocean influence / moisture /
 terrain exposure / prevailing wind
                  |
                  v
       ATMOSPHERIC CONDITIONS
 temperature / humidity / pressure tendency /
 instability / wind / cloud / visibility
                  |
          +-------+-------+
          |               |
          v               v
    WEATHER REGIMES   LOCAL PHENOMENA
    clear / fair      showers / squalls /
    unsettled         fog / thunderstorms
    wet / dry         lightning / rainbows
          |               |
          +-------+-------+
                  |
                  v
       SPATIAL WEATHER FIELDS
 wind / cloud cover / rainfall / temperature /
 humidity / visibility / solar attenuation
                  |
                  v
       ENVIRONMENTAL CONSEQUENCES
 ocean / soil moisture / runoff / freshwater /
 vegetation / habitat / inhabitants
                  |
                  v
       SLOW FEEDBACK + RECOVERY
```

This is a causal design, not a requirement for a heavyweight atmospheric solver. Implement the smallest model that produces the required observable behaviour.

### 3.1 Authoritative state and presentation

Authoritative weather and environmental state belongs in the engine-independent domain model wherever practical. Bevy rendering, particles, cloud appearance, lightning flashes and audio are presentation projections.

Visual effects must not determine rainfall totals, soil moisture, ecological damage or world time. Presentation quality may be scaled without changing authoritative simulation outcomes.

### 3.2 Continuous conditions and discrete events

Continuous fields describe slowly varying temperature, humidity, wind and soil moisture. Discrete events describe a shower cell passing, a gust front arriving, lightning occurring or a rainbow becoming visible.

A weather regime is broad context, not a substitute for those variables. Regimes may influence tendencies and event likelihoods, but transitions remain gradual and coherent.

## 4. Environmental variables

Keep the initial model compact. Add a variable only when it drives a visible/ecological consequence or is needed for a coherent phenomenon.

### 4.1 Atmospheric state

Candidate variables:
- Air temperature.
- Relative or specific humidity (choose one consistent representation).
- Pressure tendency, rather than a full high-resolution pressure field initially.
- Convective instability / storm potential as a bounded derived quantity.
- Wind vector, speed, gust strength and bounded turbulence.
- Cloud cover and cloud-layer/formation descriptors.
- Precipitation rate and accumulated rainfall.
- Visibility, haze and fog density.
- Solar illumination / attenuation.

Cloud type and altitude may initially be compact descriptors. Do not create detailed cloud microphysics.

### 4.2 Environmental drivers

Use a small set of meaningful drivers:
- Solar heating from logical time, cloud cover and surface exposure.
- Ocean moderation of coastal temperature and humidity.
- Moisture availability and evaporation tendencies.
- Prevailing trade-wind direction and seasonal variation.
- Terrain elevation, slope, aspect and exposure where relevant.
- Seeded stochastic variation for localised disturbances.

Geography should influence weather where it produces a visible or ecological difference. Do not invent fine-resolution terrain-atmosphere coupling without need.

### 4.3 Cloud dynamics and representation

Cloud state is an atmospheric field, not a bank of animated primitives. The first numerical implementation is an engine-independent 3-D warm-cloud domain in `vivarium-core::cloud`: air temperature, vapour mixing ratio, liquid-water mixing ratio, velocity and precipitation are advanced on a bounded grid. It uses semi-Lagrangian transport, bounded conservative sub-grid mixing of vapour, liquid condensate, temperature and momentum, a Magnus saturation-vapour-pressure approximation, saturation adjustment for condensation/evaporation, latent-heat coupling, buoyancy and bulk warm-rain autoconversion. The Bevy fixed-time integration advances six bounded 10-second solver steps per logical world minute.

This is a reduced warm-cloud model, not a complete atmospheric solver. It omits ice-phase processes, resolved turbulence, pressure-projection/incompressibility, drop-size distributions, precipitation fallout trajectories and cloud-radiation feedback. The Bevy renderer now packs its liquid-water field into a 3-D texture and raymarches the atmospheric volume using front-to-back Beer-Lambert extinction. The current shader uses a restrained vertical lighting gradient; view-dependent phase response and volumetric self-shadowing remain future refinements. Runtime shader validation and actual visual acceptance are still required.

The target presentation is a volumetric density field reconstructed from condensate and physically informed procedural detail, rendered with front-to-back extinction/in-scattering, view-dependent phase response and self-shadow approximation. The renderer must consume the numerical cloud field; it must not substitute decorative spheres or a scrolling texture for cloud evolution.

### 4.4 Spatial representation

Weather is not globally uniform. Represent meaningful local variation using bounded, low-resolution spatial fields or localised event regions with interpolation.

Examples include a shower crossing one side of the island while another remains sunlit; moving cloud shadows; coastal mist; sheltered and exposed wind conditions; and rainfall differences across windward/leeward terrain where justified.

Avoid a global high-resolution volumetric grid. Choose resolution according to the smallest spatial feature that matters at the observer's scale.

## 5. Weather repertoire

The model should be capable of producing this repertoire over its development. This is design intent, not a claim that each phenomenon is implemented.

| Phenomenon | Atmospheric character | Expected response |
|---|---|---|
| Clear/fair conditions | High visibility, limited cloud, stable conditions | Strong sunlight, readable shadows, calm-to-moderate sea |
| Trade winds | Persistent prevailing flow with variation and gusts | Cloud drift, ocean swell, vegetation and flight response |
| Cumulus development | Daytime convective cloud growth and decay | Evolving sky, moving shade, changing solar input |
| High cloud / cirrus | Thin elevated cloud formations | Subtle sky composition and filtered sunlight |
| Coastal haze | Humid, reduced distant visibility | Softened horizon and atmospheric depth |
| Sea mist / fog | Localised near-surface moisture and cooling | Low-lying visibility reduction and gradual dissipation |
| Overcast | Extensive layered cloud | Diffuse illumination, reduced contrast |
| Passing showers | Localised precipitation cells | Rain curtains, wet surfaces and spatial rainfall |
| Heavy tropical rain | High precipitation rate | Runoff, pooling, reduced visibility, wet vegetation and sound |
| Squalls / gust fronts | Rapid wind change associated with showers/storms | Bounded wind response, rougher sea and vegetation movement |
| Thunderstorms | Deep convection, heavy rain and electrical activity | Lightning, thunder, strong rain, gusts and disturbance |
| Lightning | Event-driven electrical discharge | Brief scene illumination and distance-delayed thunder |
| Rainbows | Suitable sun/rain/observer geometry | Conditional, short-lived optical phenomenon |
| Dry spells | Persistent low rainfall and elevated drying | Declining soil moisture, plant stress, altered activity |
| Severe tropical storms | Rare prolonged high-wind/high-rain regime | Rough seas, heavy rain, damage and recovery |
| Tropical cyclone-like event | Rare organised large-scale storm representation | Broad storm presentation and persistent consequences; bounded, non-forecasting model |

Not every phenomenon must occur. Likelihood depends on modelled conditions, season and seeded variation.

## 6. Weather evolution and event lifecycle

Weather evolves through continuous transitions and local events. A typical convective storm lifecycle is a useful integration case:

1. **Heating and initiation:** solar heating and moisture increase convective potential.
2. **Cloud growth:** formations develop; illumination and shadows change.
3. **Organisation and approach:** local wind and cloud fields evolve; inhabitants may seek shelter.
4. **Active storm:** precipitation, gusts, lightning and thunder occur as related but distinct events.
5. **Passage and dissipation:** rainfall and wind ease; cloud cover breaks unevenly.
6. **Aftermath:** surfaces remain wet; runoff and freshwater persist; mist may form; sunlight returns.
7. **Recovery:** soil and surfaces dry at different rates; vegetation and inhabitants respond gradually.

Duration, intensity, path, spatial footprint and event sequence should vary within plausible bounds.

### 6.1 Transition rules

- Interpolate continuous variables; avoid abrupt global changes.
- Give events explicit start, evolution and termination conditions.
- Prevent impossible combinations through invariants (for example, a rainbow requires suitable illumination and precipitation geometry).
- Bound event frequency and intensity.
- Permit local weather to differ from the broad regime.
- Use persistence, hysteresis or bounded transition rules to prevent noisy threshold oscillation.

### 6.2 Seeded variation

Weather histories must be reproducible from an explicit seed and relevant initial state. Distinct worlds may use different seeds. Tests must replay known sequences and verify consequences. Do not use uncontrolled frame-time randomness for authoritative weather or ecological state.

## 7. Wind as a shared environmental signal

Wind is a cross-cutting environmental field, not a collection of unrelated animation loops. It should provide prevailing direction and speed, local exposure/shelter variation, gust events, and deterministic sampling at a world position and simulation time.

The same wind signal should coherently influence cloud movement, ocean response, vegetation and airborne inhabitants. Material- and organism-specific response may differ, but the environmental input must agree. Rendering may interpolate the field; it must not invent contradictory wind.

## 8. Environmental and ecological consequences

Consequences are part of weather acceptance, not optional embellishments.

### 8.1 Rainfall and hydrology

The initial hydrological model should be simplified and conservative:
- Accumulate rainfall over time and space.
- Partition water into interception, infiltration, surface runoff and temporary storage using bounded approximations.
- Track soil moisture by meaningful habitat region or low-resolution field.
- Represent drainage, evaporation and drying over slower timescales.
- Represent pools or freshwater stores only where geography supports them.
- Permit heavy rain to produce runoff, temporary pooling or localised erosion where justified.
- Preserve accumulated conditions after visual rain ends.

Water accounting should be internally consistent within the chosen abstraction. Do not claim a detailed water balance if the model uses visual heuristics.

### 8.2 Ocean and coast

Weather and wind influence wave scale, direction, roughness and coastal conditions. Severe events may increase swell and shoreline disturbance. Ocean presentation must use shared environmental inputs, not unrelated animation. A full hydrodynamic solver is out of scope.

### 8.3 Vegetation and habitat

Weather may influence plant water availability and stress, growth suitability and recovery, leaf/frond motion and exposure, temporary damage during severe events, habitat shelter and resource availability. Do not simulate detailed plant physiology before a selected vegetation family or inhabitant needs it. Use bounded state variables with observable consequences.

### 8.4 Inhabitants

Weather-aware behaviour may include sheltering or reducing exposed activity during heavy rain/high wind, altered movement or flight, changing foraging/rest patterns, and responses to temperature, moisture and visibility. Behaviour remains bounded and species-appropriate. Weather provides conditions and signals; it does not hard-code every creature's response.

### 8.5 Disturbance and recovery

Severe weather may cause persistent but bounded disturbance: damaged foliage, displaced material, altered local resources or temporary habitat changes. Recovery should occur over suitable timescales and interact with succession when those systems exist. Avoid a general disaster framework.

## 9. Seasonal and long-term variation

Use tropical seasonal tendencies rather than conventional four-season assumptions:
- wet and dry periods;
- gradual temperature and humidity shifts;
- changes in prevailing wind;
- changes in cloud development and rainfall frequency;
- occasional prolonged dry or unusually wet intervals;
- rare severe storm periods/events.

Seasonality biases conditions and probabilities; it does not impose a rigid scripted calendar. It should emerge over long observation, not be exaggerated within a short session.

Tropical cyclone-like events are rare exceptional events. The initial representation need only produce a convincing bounded large-scale storm with coherent wind, rain, sea and ecological consequences. It is not operational forecasting or a physically complete cyclone model.

## 10. Presentation and audio

Follow the [Visual Style Guide](../style/visual-style-guide.md). Weather effects reinforce refined stylised naturalism and material-aware cel-shading.

- Clouds: solver-driven layered shape, depth and gradual evolution. Show coherent advection with shared wind, buoyant growth, deformation, turbulent mixing, evaporation, edge diffusion, fragmentation and dissipation. Cloud cover must evolve spatially: neighbouring regions should not merely rise or fall together in opacity. Retain recognisable large-scale masses while their boundaries soften, billow, split and reform. Avoid obvious texture scrolling, frozen silhouettes and shader-only motion that leaves the underlying cloud field static.
- Rain: spatially coherent curtains and impact response; avoid uniform particle noise.
- Lightning: event-driven and brief, controlled illumination rather than repeated full-screen flashes.
- Fog/mist: spatially grounded and depth-preserving.
- Rainbows: rare, geometrically conditional and optically restrained. Present a broad, soft-edged atmospheric arc with continuous spectral transitions, subdued saturation and luminance, and attenuation into surrounding sky/haze. Avoid hard-edged discrete stripes, uniform opacity, neon colour and the appearance of a solid object placed in front of the scene.
- Ocean: communicate changing wind/storm intensity without glittering noise.
- Wet materials: subtle, consistent changes in surface response.
- Audio: rain, wind, surf and thunder should be spatially coherent, with product-level mute/volume controls.

Audio and visual effects are presentation. They do not drive simulation state.

### Real-device thunder verification

The synthesised thunder WAV is registered once and played on the transition into the authoritative delayed-thunder audible interval. The edge-trigger regression test covers one-shot behaviour; the real-device diagnostic is documented in [RB-09](../runbooks/09-verify-thunder-audio.md). Set `VIVARIUM_THUNDER_AUDIO_TEST=1` only for that procedure. It injects a single 2.5 km strike, uses 1× world time for the test process and expects one thunder playback after approximately 7.29 seconds. CI has no physical audio device and cannot satisfy the audibility gate.


## 11. Scheduling, persistence and performance

### 11.1 Multirate scheduling

Use timescales appropriate to each process:
- rendering/interpolation: frame cadence;
- local visual effects: presentation cadence, quality-scalable;
- atmospheric progression: bounded fixed or scheduled updates;
- rainfall accumulation and hydrology: slower scheduled updates;
- vegetation/ecological response: process-specific slower updates;
- seasonal tendencies: long logical-time intervals.

Simulation remains independent of render frame rate. Do not recalculate unchanged fields every frame. Sleep, cull or reduce detail for invisible and distant effects.

### 11.2 Persistence

When continuity is implemented, persist the minimum authoritative state needed to resume:
- world logical time and seed;
- atmospheric/weather state and active event state;
- accumulated precipitation and relevant moisture/freshwater state;
- persistent weather damage or ecological consequences.

Use a versioned schema and bounded catch-up. Do not persist transient particles, individual raindrops, cloud shader phases or reconstructible presentation details.

### 11.3 Performance

Prefer low-resolution fields, local event regions and interpolation. Use GPU particles and shaders for presentation, not authoritative ecological accounting. Bound event count, field resolution and update frequency. Scale visual detail by distance, visibility and hardware. Avoid global high-resolution volumetrics and unnecessary compute dispatches. Measure idle/active CPU/GPU, memory, frame pacing and power. Quality fallbacks must not alter authoritative weather outcomes.

## 12. Verification and validation

Weather is verified as a causal system, not merely inspected as attractive effects.

### 12.1 Deterministic tests

Test seeded sequences and invariants:
- smooth bounded transitions and valid variable ranges;
- reproducibility for identical seed and initial state;
- localised precipitation affects only its intended region;
- rainfall changes soil moisture/runoff according to the chosen abstraction;
- moisture persists after rain and decays through drying/drainage;
- wind changes consistently affect active consumers;
- cloud cover changes direct illumination coherently;
- lightning triggers presentation/audio without changing authoritative state;
- event lifecycles terminate and do not accumulate indefinitely;
- persistence/resume preserves weather and environmental consequences.

### 12.2 Pattern-oriented validation

Evaluate patterns at multiple scales:
- **Event:** cloud growth, shower passage, squall and storm dissipation.
- **Local environment:** wet/dry patches, sheltered/exposed areas, runoff and mist.
- **Island:** alternation of calm and unsettled conditions, coastal/inland variation.
- **Ecology:** plant stress/recovery and inhabitant shelter/activity response.
- **Long term:** seasonal tendency, rare disturbances and recovery.

A phenomenon is not validated merely because it looks plausible. Verify its causes, state transitions, consumers and observable consequences.

### 12.3 Visual and unattended review

Capture representative calm, overcast, shower, heavy rain, thunderstorm, clearing and dry-period conditions as they become available. Include normal-speed unattended observation and accelerated deterministic runs. Record seed, logical time, conditions and performance measurements.

## 13. Implementation stages and acceptance

This specification does not change roadmap authority or permit work ahead of the active milestone.

### M1 — Environmental foundation

Establish the island, sky, ocean, lighting and observer composition. Do not implement dynamic weather in M1.

### M2 — Weather and environmental system

Deliver in coherent increments:
1. Logical world clock and deterministic seeded progression.
2. Shared wind signal and gradual day/night cycle.
3. Compact atmospheric state and continuous weather-regime transitions.
4. Cloud development, spatial cloud cover and moving illumination.
5. Localised precipitation, showers and heavy-rain presentation.
6. Wind-driven ocean response and storm/squall presentation.
7. Simplified rainfall accumulation, soil moisture, runoff and drying with deterministic tests.
8. Event-driven thunderstorm lightning and delayed thunder; fog/mist and conditional rainbows where supported by the scene.
9. Unattended variation, accelerated sequence verification and active/idle profiling.

**M2 exit criteria**
- Weather evolves without observer input and is not limited to a repeating short preset cycle.
- Clear/fair, trade-wind, overcast, local shower, heavy rain and thunderstorm conditions are represented coherently.
- Conditions vary spatially across the island.
- Wind, clouds, lighting, precipitation and ocean response share consistent environmental inputs.
- Rainfall has a tested persistent consequence, at minimum soil moisture and bounded runoff/storage response.
- Transitions and event lifecycles are deterministic under a recorded seed.
- Accelerated deterministic tests cover representative conditions and causal consequences.
- A normal-speed unattended visual run demonstrates variation and calm periods.
- CPU/GPU/memory/frame pacing and idle/active costs are recorded.
- No full CFD, general climate engine, external weather service or weather editor is introduced.

M3–M6 extend weather integration only where their active objectives require it: asset suitability, vegetation response, inhabitant behaviour and continuity. M7 performs holistic visual/audio/performance acceptance.

## 14. Explicit exclusions

Do not introduce:
- full computational fluid dynamics or numerical weather prediction;
- a global high-resolution 3D atmospheric grid;
- detailed cloud microphysics or operational cyclone forecasting;
- external weather APIs or real-world forecast integration;
- a general climate modelling platform;
- a user-facing weather editor or control dashboard;
- arbitrary particle effects disconnected from authoritative weather;
- ecological consequences that exist only as labels or visual decoration.

An exception must identify the active-milestone requirement, observable benefit, smallest adequate method, performance cost and verification evidence, and receive maintainer approval if it changes scope.

## 15. Change control

Update this specification when authoritative variables, causal structure, accepted phenomena, persistence or acceptance criteria materially change. Keep it aligned with the roadmap and simulation methods register.

Never mark a phenomenon implemented because it is described here. Record implementation evidence, tests, visual observations and measured costs separately.


## Implemented 3-D warm-cloud prototype (28 December 2026)

The core now contains a bounded 24 × 12 × 24 warm-cloud domain. It evolves temperature, vapour, liquid condensate, velocity and a coarse precipitation accumulator using semi-Lagrangian advection, saturation adjustment, latent heating, bulk autoconversion and buoyancy. Bevy advances six ten-second steps per completed logical weather minute, with horizontal wind supplied by the shared environment.

This prototype is deliberately narrower than the atmospheric model described in this specification. It has no ice phase, pressure projection, resolved turbulence, drop-size spectrum or cloud-radiation feedback. Layer-generated precipitation is converted from mixing ratio using moist-air density and layer thickness, yielding a dimensionally consistent column-equivalent amount. Autoconverted precipitation is now transported down the grid at a bounded terminal velocity; surface-column increments are averaged into the 4×4 hydrology grid and contribute to local rainfall sampling, soil storage, surface water and runoff. This is a first-order warm-rain fallout approximation, not a drop-size-resolved model. The Bevy renderer consumes liquid condensate through a 3-D density texture and raymarched volume material; the former illustrative cloud puffs have been removed. The logical day begins at noon and advances through a full solar cycle; the sun direction, direct illuminance, sky fill and cloud-volume lighting respond to solar phase. Exact-head shader/runtime validation and visual acceptance remain open. End-to-end cloud-to-hydrology water conservation now has a regression test; its exact-head execution is pending.

The natural weather runtime has since been extended and tested as a complete seeded daily cycle. The ordinary initial environment now progresses without preset intervention through fair, trade-wind, unsettled and wet regimes, develops heavy rain and thunderstorm electrical events, accumulates rainfall/runoff, and reproduces the same full-day state and event trace for an identical seed. Wind now relaxes toward a prevailing tropical vector rather than accumulating a permanent directional drift; exposed, partly cloud-free air can dry; and an established rain core feeds a bounded storm-cloud response. The first-hour regression verifies cloud onset, while a separate 24-hour regression verifies heavy rain, lightning, delayed audible-thunder intervals and hydrological consequences.

The cloud seed has also been retuned against the fixed observer projection. The earlier 03e0896 captures failed visual acceptance because the central crown was projected against the top edge of the frame. Candidate 932efd4 lowers the central crown and elevated formation and strengthens the low bridge without relaxing the vertical-separation, taper or condensate requirements. Its exact-head four-state captures are pending manual review; do not treat automated image-difference checks as morphological acceptance.

Hosted benchmarks now record the cloud solver and hydrology separately, but they remain CPU-domain benchmarks. Mesa llvmpipe renderer CPU/RSS measurements are not target-GPU performance or power evidence. Audible thunder remains unverified on a real output device. Continue to keep the warm-cloud approximation limitations explicit: no ice phase, pressure projection, resolved turbulence, drop-size spectrum or cloud-radiation feedback; it is not a calibrated numerical weather model. Do not infer M2 completion from source implementation or unit tests alone.
