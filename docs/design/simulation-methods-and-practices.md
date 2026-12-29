# Simulation methods, techniques and process register

**Status:** Accepted project methodology and implementation reference  
**Authority:** Canonical index of simulation methods adopted, conditionally adopted, deferred or rejected by Vivarium  
**Scope:** The tropical-island ambient-world experience; this is not a general-purpose simulation methodology framework  
**Implementation order:** Governed exclusively by the [Implementation Roadmap](../implementation-roadmap.md)  
**Product boundary:** [Project Mandate](../../PROJECT_MANDATE.md)

## 1. Purpose and how to use this register

This document explains how Vivarium's simulation is composed and records the established methods and processes selected to build it. It is intended for maintainers, contributors, reviewers and coding agents who need to understand the model without reconstructing decisions from scattered design notes.

It distinguishes four states:

- **Adopted — policy:** The method is an accepted design rule. It may govern current work, but this label does not claim that a runtime implementation exists.
- **Adopted — implemented:** The method is present in the code or production workflow and has been verified. The evidence must be linked or recorded.
- **Planned — milestone-gated:** The method is accepted for a named future milestone, but must not be implemented before that milestone becomes active.
- **Conditional / deferred:** The method may be used only if a stated need and acceptance test justify it.
- **Rejected:** The method is deliberately outside Vivarium's scope.

A document, architecture sketch, empty module or roadmap item is not implementation evidence. Status changes to **Adopted — implemented** only when working code or a working production process exists and the relevant tests, inspection or measurements are recorded.

This register is an index and explanatory guide. Detailed specifications and architecture decision records remain authoritative for their own subject matter. The roadmap remains authoritative for sequencing.

## 2. Simulation composition at a glance

Vivarium is a bounded, spatially heterogeneous, temporally evolving ecological world. Its composition is deliberately layered:

```text
                    LOGICAL WORLD TIME
                           |
                           v
              ENVIRONMENTAL PROCESSES
       light / weather / wind / water / disturbance
                           |
                           v
                  HABITAT CONDITIONS
       terrain / exposure / moisture / substrate /
                shelter / vegetation / food
                           |
                           v
                  ORGANISMS & POPULATIONS
       physical state / perception / drives / behaviour /
                  movement / growth / rest
                           |
                           v
                ECOLOGICAL CONSEQUENCES
       resource use / waste / litter / damage / dispersal /
                  reproduction / mortality
                           |
                           v
                ENVIRONMENTAL FEEDBACK
       habitat modification / nutrient return / succession /
                 recovery / altered resources
                           |
                           +----------> (next world state)

       AUTHORITATIVE DOMAIN MODEL
       deterministic or seeded inputs where useful
       fixed-step progression and multirate scheduling
       bounded processes, explicit causal relationships
                           |
                           v
                 PRESENTATION PROJECTION
       Bevy rendering / animation / audio / screensaver host
       interpolation and visual effects; no authority over ecology
```

This is a conceptual composition, not a claim that every box or feedback loop is implemented today. Each process enters the runtime only through its roadmap milestone.

### 2.1 Authority and dependency direction

1. The authoritative world model owns ecological and environmental state.
2. Environmental processes update conditions that organisms and habitats can respond to.
3. Organisms respond to locally available information and constraints; their actions may alter world state.
4. Those changes can affect later environmental, habitat and organism processes.
5. Bevy presents the resulting state. Render-only effects do not silently become ecological truth.
6. Persistence stores the minimum authoritative state needed for continuity, not transient presentation state.

The model should make causal feedback real, not merely describe it. For every important ecological relationship, trace:

**producer → state transition or signal → consumer → observable consequence → verification.**

A relationship declared only in documentation, metadata or a type definition is not an implemented relationship.

## 3. Adopted simulation methods and techniques

The table is the high-level status index. Detailed application rules follow.

| Method / technique | Vivarium use | Status | Roadmap application |
|---|---|---|---|
| Pattern-oriented modelling (POM) | Specify ecological credibility through observable patterns at multiple levels, rather than fitting isolated behaviours | Adopted — policy | Model design and validation as relevant; first inhabitants M5 |
| ODD model description | Consistent description of purpose, entities/state, processes/scheduling, design concepts, initialisation, inputs and submodels | Adopted — policy | Documentation whenever a substantive model is introduced |
| Verification vs validation | Separate checking implementation against specification from checking model credibility for its intended experience | Adopted — policy | All simulation milestones |
| Deterministic and seeded stochastic simulation | Reproducible tests, world generation and controlled random events | Adopted — implemented for the world clock, cloud solver, weather evolution, hydrology and atmospheric event stream; identical seeded daily replay is CI-tested | M2 weather progression; M3 asset generation; M5 behaviour; M6 continuity |
| Fixed-step authoritative progression | Decouple simulation progression from render frame rate | Adopted — implemented for authoritative world time and its weather consumers in Bevy FixedUpdate; render-frame deltas do not drive environmental progression | M2 weather progression and later simulation milestones |
| Multirate / timescale-aware scheduling | Update processes at rates appropriate to their phenomena | Adopted — implemented across logical-minute weather, six ten-second cloud steps per weather minute, one-second atmospheric effects and frame-rate presentation | M2 onward |
| Spatially heterogeneous environmental fields | Represent meaningful local differences in exposure, light, moisture, wind, substrate and habitat | Adopted — implemented for local wind exposure, cloud density, shower footprints, rainfall and island hydrology; ecological consumers remain later work | M2 environment; M5 habitat |
| Explicit ecological feedback and causal traceability | Ensure organisms and ecological processes can change conditions that affect subsequent processes | Adopted — implemented for wind/cloud/weather coupling and cloud-fallout-to-hydrology consequences; vegetation and inhabitant feedback remain later work | M2, M4, M5 and later |
| Bounded agent responsibility separation | Distinguish physical state, perception, drives/constraints, behaviour selection and locomotion | Planned — milestone-gated | M5 |
| Resource and energy accounting | Model only costs/gains needed to make selected behaviour causally credible | Planned — milestone-gated | M5 |
| Localised spatial event signals | Bounded events such as food discovery or disturbance, with real producers and consumers | Conditional — milestone-gated | M5, only where an interaction requires it |
| Spatial partitioning / neighbour indexing | Accelerate local queries when measured population/query cost warrants it | Conditional — profile first | M5 or later |
| Ecological succession | Represent gradual habitat and community change through bounded local state transitions | Adopted — implemented for persistent rainfall, soil-water storage, surface water, runoff, drainage and drying; ecological damage/recovery responses remain later work | M2/M4/M5 |
| Disturbance and recovery | Give storms or other events persistent, bounded ecological consequences | Planned — later model evolution | After M2/M4 foundations |
| Detrital and nutrient cycling | Simplified litter, decomposition and nutrient return where visible ecological feedback benefits | Conditional — later model evolution | Only when a concrete ecological loop needs it |
| Simplified hydrology | Rainfall, infiltration, runoff, drainage and moisture retention without fluid-dynamics simulation | Adopted — implemented as bounded first-order rainfall, infiltration, moisture storage, runoff, drainage and drying; no fluid-dynamics solver | M2 |
| Resource landscapes and bounded foraging | Let food distribution, accessibility and local cost influence organism activity | Planned — milestone-gated | M5 |
| Hierarchical bounded behaviour | Separate locomotion, immediate activity and broader activity cycles without heavyweight AI | Planned — milestone-gated | M5 |
| Invariant and property-based testing | Check model constraints across examples and generated initial conditions | Adopted — policy | All domain-model milestones |
| Pattern-oriented and visual validation | Compare model outputs with target patterns and inspect the actual rendered experience | Adopted — policy | M1 onward; ecological validation as model complexity grows |
| Procedural asset generation and provenance | Reproducible offline creation, review, optimisation and traceable runtime assets | Adopted — production policy; pipeline implementation separately evidenced | M3 |
| Tiered deformable motion | Prefer static/shader/kinematic presentation; narrowly consider compute only after simpler tiers fail | Adopted — policy | M4 |
| Offline rigging and animation production | Use BoneDry selectively for rigging, skinning, IK, procedural clip authoring and validated GLB export; Bevy plays accepted clips | Adopted — production direction; integration unverified | M4/M5 |
| Runtime-to-design traceability | Map declared behaviours and relations to executable code and tests | Adopted — policy | All ecological increments |

## 4. Model design and validation methods

### 4.1 Pattern-oriented modelling (POM)

**Purpose:** constrain model design using observable patterns at more than one level of organisation. A model should not be judged solely because one individual appears plausible or one animation looks attractive.

For Vivarium, patterns may be drawn from these levels:

- **Individual:** plausible movement, rest, foraging, response to disturbance and use of habitat.
- **Organism or group:** coherent activity rhythms, spacing, clustering, shelter use or interaction.
- **Population:** bounded abundance, recruitment or decline where these processes are represented.
- **Community:** plausible coexistence and resource/habitat relationships among represented organisms.
- **Habitat and environment:** spatial variation, weather response, vegetation structure and recovery.
- **Ecosystem:** persistent feedback among environmental conditions, organisms, resources and habitat.

For each modelled phenomenon, record only the patterns relevant to the intended scope. A pattern record should state:

1. The phenomenon and scale.
2. The observable pattern or expected qualitative/quantitative behaviour.
3. The conditions under which it should appear.
4. The evidence source or design rationale.
5. The model mechanism expected to produce it.
6. The test, measurement or visual review used to assess it.
7. Known limitations and patterns intentionally not modelled.

POM is a design and evaluation discipline, not a requirement to calibrate Vivarium against a comprehensive scientific dataset. Do not invent ecological precision where the product only requires perceptual credibility.

### 4.2 ODD model descriptions

Use a lightweight ODD structure when documenting a substantive ecological or environmental model:

- **Overview:** purpose, entities/state variables and process overview/scheduling.
- **Design concepts:** emergence, adaptation, objectives, learning, prediction, sensing, interaction, stochasticity, collectives and observation, where relevant.
- **Details:** initialisation, input data and submodels.

Do not fill sections with irrelevant boilerplate. Explicitly state when a design concept does not apply. ODD descriptions should make the model reproducible and understandable, not become paperwork detached from implementation.

### 4.3 Verification and validation

Keep these questions distinct:

- **Verification:** Does the implementation behave as its specification and code-level model say it should?
- **Validation:** Is that model sufficiently credible for the ambient-world experience it is intended to produce?

Use complementary evidence rather than one universal test:

- unit and integration tests for state transitions and process composition;
- invariants for bounded quantities and legal state;
- property-based tests for robustness across generated initial states and inputs;
- seeded repeatability tests where deterministic reproduction is required;
- pattern-oriented checks for expected model-level outcomes;
- visual face validation in the running application;
- long unattended runs for temporal coherence and stability;
- performance measurements under comparable workloads.

A passing unit test does not validate ecological credibility. A convincing screenshot does not prove state correctness or temporal stability.

### 4.4 Invariants and property-based testing

State explicit invariants for each model. Examples, to be tailored rather than applied indiscriminately:

- quantities that cannot be negative remain non-negative;
- bounded values remain within declared limits;
- an organism occupies a valid state and habitat location;
- resource consumption cannot exceed available resources;
- time does not progress backwards;
- a fixed seed and identical authoritative inputs reproduce the same model result where determinism is promised;
- simulation outcomes do not depend on render frame rate;
- local event signals expire or leave range according to their declared rules.

Property-based tests should generate useful ranges of initial conditions and event sequences. Keep failures reproducible by reporting the seed and generated case.

## 5. Time, scheduling and randomness

### 5.1 Implemented world clock foundation (M2)

The engine-independent `WorldClock` in `crates/vivarium-core/src/lib.rs` owns:
- a saturating authoritative simulation tick;
- elapsed logical world time and a 24-hour day fraction;
- an explicit seed and a reproducible SplitMix64 random stream.

The desktop runtime advances it only from Bevy's `FixedUpdate` schedule using `Time<Fixed>::delta()`. Rendering-frame deltas are not an input to authoritative time. The initial runtime seed is a stable explicit constant; persistence/configuration of world identity belongs to M6. The current 60:1 logical-time scale is a first runtime rate, not a claim of calibrated natural time. Six unit tests cover progression, pause, saturation, seed replay, seed divergence and bounded sampling.

This foundation is now consumed by M2 weather and cloud progression, hydrology updates and one-second atmospheric electrical/optical effects. The app advances six ten-second cloud steps for each completed logical weather minute; presentation remains separate from authoritative state. Persistence and restoration of world identity remain M6 work.


### 5.2 Fixed-step simulation

Authoritative world progression must not be coupled to display refresh rate. Use controlled simulation steps and interpolate presentation where needed. Bound catch-up work after pauses or delays; never allow a large elapsed interval to trigger unbounded work.

### 5.3 Multirate scheduling

Different phenomena have different natural timescales. The intended policy is:

| Process class | Relative cadence | Examples |
|---|---|---|
| Presentation | Display cadence, with interpolation | Camera, rendering, visual smoothing |
| Fast physical/behavioural response | Frequent bounded simulation steps | Locomotion, immediate avoidance |
| Activity decisions | Periodic or event-triggered | Choosing to forage, rest or seek shelter |
| Environmental state | Slower controlled updates | Weather transitions, moisture, broad wind changes |
| Ecological change | Infrequent or event-driven | Growth, reproduction, decomposition, succession |
| Persistence | At safe checkpoints or lifecycle boundaries | Save authoritative continuity state |

These are relative classes, not fixed frequencies. Choose actual rates from the phenomenon, quality requirement and measured cost. Avoid waking every subsystem every frame.

### 5.4 Randomness and reproducibility

Distinguish:
- **Deterministic rules:** identical authoritative inputs produce identical outcomes.
- **Seeded stochastic processes:** variability is intentional but can be reproduced from a seed and controlled inputs.
- **External variability:** inputs that cannot be reproduced exactly, which must be recorded or isolated in tests.

Use temporally coherent random variation for environmental and behavioural processes. Do not generate unrelated random values every render frame when continuity is required. Record seeds and generator details where they affect reproducibility.

## 6. Spatial and ecological composition

### 6.1 Spatial heterogeneity

A tropical island is not a uniform plane. When required by active model behaviour, represent local variation in relevant factors such as:

- elevation, slope and coastal distance;
- sun exposure, shade and wind exposure;
- moisture, drainage and substrate;
- vegetation cover, shelter and food availability;
- disturbance history and recovery state.

Use the least expensive representation that preserves the distinctions needed by the model: analytical functions, coarse grids, local patches or bounded spatial queries. Do not build a universal high-resolution field framework in advance.

### 6.2 Environmental feedback

Environmental conditions influence habitat and organisms; organisms and ecological processes can in turn alter habitat, resources and later environmental/ecological outcomes. Implement only feedback loops with a concrete in-scope purpose.

A useful minimal causal record is:

| Element | Required question |
|---|---|
| Driver | What condition or event initiates the process? |
| Producer | Which system computes or emits the change? |
| State | What authoritative quantity or state changes? |
| Consumer | Which other process reads or responds to it? |
| Consequence | What observable world effect follows? |
| Verification | Which test, pattern or visual inspection proves the path? |

### 6.3 Organisms and local interactions

When M5 begins, start with one inhabitant and the smallest behaviour set that creates credible activity. Keep distinct only the responsibilities that clarify the real causal model: physical state, perception, drives/constraints, behaviour selection and locomotion.

Start with direct neighbour iteration for small populations. Introduce spatial partitioning only after profiling demonstrates a real query cost, and test indexed results against a simple reference query.

Resource accounting, event signals and foraging logic must be similarly demand-driven. Do not create generic agent, messaging, memory, metabolism or AI frameworks.

### 6.4 Succession, disturbance and nutrient processes

These are candidate ecological processes, not prerequisites for the first island scene. Introduce them only after the underlying environmental and organism state exists.

- **Succession:** local colonisation, growth, competition, canopy/shade change and recovery represented by bounded transitions.
- **Disturbance:** a storm or other event may damage selected vegetation or alter habitat; consequences should persist and recover at a credible pace.
- **Detrital cycling:** leaf litter, fallen vegetation, fruit or other organic matter may accumulate and decompose when it closes a useful ecological feedback loop.
- **Hydrology:** simplified rainfall, infiltration, runoff and drainage may shape local moisture; no computational fluid dynamics.
- **Foraging/resource landscapes:** resource availability and access may shape activity; no player-facing harvesting or resource economy.

## 7. Presentation, assets and organic motion

### 7.1 Presentation is not simulation authority

Bevy rendering, animation, audio and visual effects present the world model. Render interpolation and deformation may improve appearance but must not silently determine ecological state, persistence or organism decisions.

### 7.2 Procedural assets and provenance

The offline asset pipeline uses reviewable recipes, fixed seeds and recorded generator versions/inputs. Accepted runtime assets require provenance sidecars, hashes, licence review and technical inspection. Generation tools are not runtime dependencies.

See [Procedural Asset Production and Provenance](procedural-asset-pipeline.md), [asset metadata schema](../../assets/schemas/asset-metadata.schema.json) and [ADR-0001](../architecture/decisions/0001-procedural-assets-and-provenance.md).

### 7.3 Rigging and animation production

[BoneDry](https://github.com/wrong-nebula/bonedry) is the preferred candidate for offline rigging, skin binding, IK, procedural animation authoring and animation lint. Treat it as a specialist asset-production tool, not a runtime dependency. Prefer validated, baked GLB clips for Bevy playback; Vivarium's domain model selects behaviour and remains authoritative. Cloth/hair and live procedural solvers are conditional, not default runtime features.

Its use is milestone-gated: a bounded vegetation evaluation may occur at M4 only if shader/kinematic approaches leave a documented visual deficiency; the first inhabitant rig-to-Bevy path is evaluated at M5. Pin an immutable revision, review its licence and input assets, and verify exported skin/joint/animation data in the actual Bevy application. See [Character Rigging and Animation](character-rigging-and-animation.md) and [Procedural Asset Production and Provenance](procedural-asset-pipeline.md).

### 7.4 Tiered deformable motion

Use the least expensive technique that meets the visual requirement:

1. static geometry/material response;
2. vertex shader deformation;
3. bounded kinematic or skeletal animation;
4. narrowly scoped WGSL compute only when simpler tiers demonstrably fail.

NeDO-Web-Sim remains research-only. Any port requires an exact upstream revision, file-level licence review, provenance, fallback and measured benefit. Deformation remains presentation-only.

See [Bounded Deformable Motion](deformable-motion.md) and [ADR-0002](../architecture/decisions/0002-bounded-deformable-motion.md).

## 8. Established production and engineering processes

These processes govern how simulation capability is introduced and maintained:

1. **Milestone-gated delivery:** implement only the first incomplete roadmap milestone and its next unchecked task.
2. **Model specification before complexity:** describe purpose, entities/state, processes, scheduling, assumptions and observable patterns before adding a substantive model.
3. **Causal-path implementation:** identify producer, state transition, consumer and observable consequence.
4. **Verification and validation:** select tests and observation methods appropriate to the claim being made.
5. **Performance proportionality:** measure CPU, GPU, memory, frame pacing and idle/power cost where relevant; prefer the least expensive adequate model.
6. **Reproducibility:** pin relevant tools, inputs, seeds and versions; preserve evidence needed to repeat results.
7. **Asset provenance and rights review:** no production asset without technical and licence acceptance.
8. **Decision records:** record consequential architectural choices as ADRs with context, decision, alternatives, consequences and status.
9. **Evidence-based status:** distinguish design intent, planned work, implemented capability and verified behaviour.
10. **Unattended observation:** where temporal behaviour matters, verify the running world over time, not only in a short interactive session.

The [Agent Execution Protocol](../development/agent-execution-protocol.md) and [Development Standards](../development/standards.md) govern execution and code quality.

## Weather and environmental modelling

Weather is a first-class environmental process in Vivarium, not a visual preset. The canonical [Weather and Environmental Systems Specification](weather-and-environmental-systems.md) defines its variables, event repertoire, causal structure, environmental consequences, persistence, verification and M2 acceptance.

Accepted design policies for the weather model:
- **Hybrid continuous/event model:** continuous atmospheric conditions and spatial fields coexist with bounded weather regimes and discrete local events.
- **Spatial heterogeneity:** use low-resolution fields or local event regions where local variation is perceptible; avoid global high-resolution volumetrics.
- **Causal environmental feedback:** rainfall accumulation affects simplified soil moisture/runoff/storage; wind influences ocean and later vegetation/inhabitants through shared signals.
- **Seeded reproducibility:** authoritative weather progression and event generation are reproducible from explicit seeds and initial state.
- **Multirate progression:** atmospheric, hydrological, ecological and presentation processes update at appropriate timescales.
- **Presentation separation:** clouds, particles, lightning and audio project authoritative state but do not determine environmental outcomes.
- **Pattern-oriented validation:** test event, local habitat, island-wide and longer-term patterns, not merely attractive effects.

These policies now have a working, CI-tested M2 runtime: seeded weather and atmospheric events, shared wind and cloud consumers, local rainfall, simplified island hydrology and a reproducible unattended 24-hour cycle. Cloud morphology remains under visual review; the model is intentionally reduced and uncalibrated. Vegetation-specific response and inhabitant behaviour remain M4/M5 work.

## 9. Conditional and rejected techniques

### Conditional: require a demonstrated need

- Spatial grids, hashes or trees for neighbour queries.
- GPU compute for ecological simulation or deformation.
- Detailed hydrodynamics, atmospheric or climate models.
- More elaborate plant growth, reproduction, food webs or nutrient cycles.
- Complex evolutionary, learning or adaptive systems.
- Additional stochastic layers or general-purpose random-process frameworks.

A proposal must identify the active roadmap task, observable benefit, smallest implementation, runtime/maintenance cost and verification method.

### Rejected for the current product

- Full CFD, general rigid-body or deformable-body physics engines.
- Full atmospheric or climate simulation.
- Microbial or molecular simulation.
- Deep reinforcement learning and heavyweight general AI middleware.
- Universal ecological ontology or generic agent platform.
- Global high-resolution volumetric grids.
- Browser/Three.js runtime, 4D periodic world coordinates or specialised aquarium hydrodynamics inherited from unrelated research projects.
- GPU compute as a default execution path for all processes.

These exclusions may be revisited only through an explicit maintainer-approved change to the mandate or roadmap. Technical novelty is not sufficient justification.

## 10. Milestone mapping

| Milestone | Methods that may be applied when active |
|---|---|
| M0 — Reproducible baseline | Workspace verification, reproducible commands, deterministic test patterns; no simulation feature work |
| M1 — Island vertical slice | Visual face validation, composition review, bounded presentation |
| M2 — Environmental time/weather/wind | Logical time, fixed-step progression, multirate updates, shared environmental signals, bounded weather states |
| M3 — Asset production | Seeded procedural generation, provenance, hashes, licensing and visual/technical acceptance |
| M4 — Vegetation/motion | Spatial habitat placement where needed, shared wind, tiered presentation deformation, comparative profiling; conditional BoneDry test only if simpler motion fails |
| M5 — First inhabitants | POM patterns, ODD description, bounded agent responsibilities, local perception, resource constraints, causal tests, seeded stochastic behaviour; first rig-to-Bevy animation path |
| M6 — Continuity | Versioned persistence, reproducible state transitions, bounded catch-up, long-run/restart validation |
| M7 — Completion | Multi-method validation, visual review, comparable performance/power measurements and unattended operation |

This mapping does not authorise work ahead of the active roadmap pointer.

## 11. How to add or change a method

Before adding a method to the adopted register, record:

1. Name and established reference, where applicable.
2. The Vivarium problem it solves and the mandate quality it improves.
3. Why a simpler method is inadequate.
4. The smallest intended application and relevant milestone.
5. Expected CPU/GPU/memory/power and maintenance implications.
6. Verification and validation evidence.
7. Status: policy, implemented, milestone-gated, conditional or rejected.
8. Detailed design/ADR links, where appropriate.

Do not describe a method as implemented until code or a working production process and its verification evidence exist. Update this register, the relevant design document, architecture index, roadmap (if sequencing is affected), agent instructions (if execution rules change) and changelog as appropriate.

## 12. Established references

These references inform the adopted methods; they do not override Vivarium's product mandate or require scientific-model complexity beyond the experience's needs.

- **ODD protocol:** Grimm et al., “A standard protocol for describing individual-based and agent-based models” (2006), *Ecological Modelling*. [DOI: 10.1016/j.ecolmodel.2006.04.023](https://doi.org/10.1016/j.ecolmodel.2006.04.023).
- **Updated ODD guidance:** Grimm et al., “The ODD protocol for describing agent-based and other simulation models: A second update to improve clarity, replication, and structural realism” (2020), *Journal of Artificial Societies and Social Simulation*. [DOI: 10.18564/jasss.4259](https://doi.org/10.18564/jasss.4259).
- **Pattern-oriented modelling:** Grimm et al., “Pattern-oriented modelling: a ‘multi-scope’ for predictive systems ecology” (2012), *Philosophical Transactions of the Royal Society B*. [DOI: 10.1098/rstb.2011.0180](https://doi.org/10.1098/rstb.2011.0180).
- **Agent-based model validation:** “Validation of agent-based models: A review of the literature” (2024), *Journal of Artificial Societies and Social Simulation*. [DOI: 10.18564/jasss.5258](https://doi.org/10.18564/jasss.5258).
- **Complexity management:** Railsback and Grimm, *Agent-Based and Individual-Based Modeling: A Practical Introduction* (2nd ed., 2019), Princeton University Press. [Publisher reference](https://press.princeton.edu/books/hardcover/9780691190822/agent-based-and-individual-based-modeling).
- **Ecological succession:** “Ecological succession: a review of the conceptual foundations and implications for management” (2023), *Biological Reviews*. [DOI: 10.1111/brv.12995](https://doi.org/10.1111/brv.12995).

References are methodological foundations, not a demand to reproduce the full scientific machinery discussed in those works. Apply the smallest subset that improves Vivarium's coherence, credibility or reliability.
