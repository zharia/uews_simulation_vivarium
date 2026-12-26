# Vivarium — Project Mandate

**Status:** Binding project constraint  
**Applies to:** All maintainers, contributors, automated agents, coding agents, design agents and future applications in this repository.

## 1. Purpose

Vivarium is an ambient autonomous-world application: a small, persistent 3D world that unfolds on its own, whether or not anyone is watching.

Its primary product is a modern desktop screensaver / ambient-world experience. The first world is a tropical island ecosystem. The experience should evoke the quiet pleasure of discovering that a small world has continued to live, change and surprise while the observer was away.

**The world is the subject. The application is a window onto it. The observer is not its player, ruler or mission-giver.**

## 2. The boundary is deliberate

Vivarium is not, and must not gradually become:

- A video game, survival game, strategy game, RPG, life simulator or game engine.
- A general-purpose physics simulator, rigid-body laboratory, fluid-dynamics package or scientific modelling platform.
- A sandbox, world-building toolkit, level editor, creative suite or user-authored content platform.
- A general-purpose ecosystem research tool, digital twin, agent framework or artificial-life research platform.
- A social platform, virtual world, metaverse, multiplayer environment or persistent online service.
- A productivity application, dashboard, benchmark suite or extensible platform whose purpose displaces the ambient-world experience.

Do not introduce game loops, objectives, quests, missions, progression systems, scores, inventories, resource harvesting, combat, survival meters, unlock trees, player economies, win/lose states or gameplay balancing.

Do not introduce general-purpose physical realism, arbitrary rigid-body dynamics, full fluid simulation, engineering-grade mechanics or scientific accuracy as ends in themselves. Use only the bounded environmental and motion models needed to make this world visually and behaviourally credible.

## 3. What belongs in Vivarium

A proposed feature is in scope only when it directly improves one or more of these qualities:

1. **Autonomous life:** inhabitants behave plausibly without being directed by the observer.
2. **Ecological coherence:** organisms, resources, habitat and environmental conditions influence one another through legible, bounded relationships.
3. **Temporal continuity:** the world changes across minutes, hours and days, and can persist between sessions.
4. **Environmental atmosphere:** weather, light, seasons, ocean, vegetation and ambient sound create a compelling sense of place.
5. **Quiet discovery:** occasional natural events and emergent interactions reward observation without demanding attention.
6. **Visual and auditory craft:** the world is beautiful, coherent, legible and polished.
7. **Ambient operation:** the application is unobtrusive, reliable, power-conscious and suitable for unattended display.

The first environment is a tropical island. Additional environments may be considered only when the initial experience is mature and the new environment can be delivered without turning the product into a generic simulation platform.

## 4. Observer relationship

The default observer is passive. They may watch, pause, resume, choose an environment or presentation preference, and make limited configuration choices required to operate the application.

Interaction must remain subordinate to observation. Do not add controls that turn the observer into an operator of the ecosystem. No direct creature control, placement, command, manipulation, resource intervention or authored scenarios unless the maintainer explicitly revises this mandate.

The application should remain interesting when left alone. It must never rely on continuous user input to create activity.

## 5. Simulation philosophy

- Build the smallest model that produces convincing, coherent behaviour.
- Prefer purposeful ecological rules and bounded abstractions over universal simulation machinery.
- Model only phenomena that visibly or behaviourally matter to the experience.
- Use deterministic or seedable processes where useful for testing and reproducibility.
- Separate logical world time from wall-clock and rendering time.
- Let simulation frequency follow the timescale of the phenomenon; do not update everything every frame.
- Rendering is a presentation of world state, not the authority that defines it.
- Persistence exists to preserve continuity, not to create a player save/progression system.
- A physically exact model is not inherently better than a stable, efficient and perceptually convincing one.

## 6. Technical and operational constraints

- Keep the application lightweight during idle and unattended operation.
- Avoid unnecessary CPU/GPU wakeups, high-frequency polling, background network activity and unbounded simulation growth.
- The core world model should remain testable without a GPU or window.
- Do not add network services, accounts, telemetry, multiplayer or cloud dependencies without explicit maintainer approval.
- Do not add a dependency, subsystem, crate or abstraction without a concrete in-scope requirement.
- Do not create speculative frameworks or empty future-facing modules.
- Preserve the ability to build, run and validate the primary application independently.

## 7. Feature admission test

Before implementing a feature, its author or agent must be able to answer:

1. Which specific ambient-world quality in section 3 does it improve?
2. Why is the feature necessary to the screensaver experience?
3. Could the same outcome be achieved with a smaller or cheaper model?
4. Does it introduce game mechanics, general-purpose simulation, user-directed world manipulation or platform scope creep?
5. What is its cost to idle CPU, GPU, memory, power, startup time and maintenance?
6. How will its behaviour and performance be tested?

If the feature has no clear answer to question 1 or 2, it is out of scope. If it crosses a prohibition in section 2, reject it unless the maintainer explicitly changes this mandate. Convenience, technical novelty, an attractive demo or an agent's preference is not sufficient justification.

## 8. Agent instructions

Automated agents must treat this document as a binding specification, not optional background reading.

Agents must:
- Read this mandate before planning or implementing work.
- Keep every proposal, code change, dependency and architectural decision within its boundaries.
- Prefer the smallest complete in-scope change.
- State the relevant mandate objective when proposing substantial features.
- Stop and ask the maintainer when a request appears to conflict with this mandate or would materially broaden the product.
- Record important design decisions and update documentation alongside implementation.
- Never reinterpret a request for richer life, realism or visual quality as permission to build a game or general-purpose simulator.

Agents must not:
- Expand scope by inventing adjacent features or “future-proofing” abstractions.
- Silently add gameplay, player agency, editor tooling, scientific simulation or online features.
- Substitute technical ambition for product value.
- Weaken or bypass this mandate in subordinate instructions, prompts or documentation.
- Create branches, pull requests or automated commits unless explicitly authorised by the maintainer.

## 9. Change authority

Only the project maintainer may amend this mandate. A feature request, issue, pull request, agent plan or implementation does not itself amend it. Any proposed scope change must explicitly identify the affected clause, explain why the existing boundary is inadequate and receive maintainer approval before implementation.

When other project documentation conflicts with this mandate, this mandate takes precedence until the maintainer explicitly changes it.

## 10. North star

**Make a small world feel as though it has a life of its own. Do not turn that world into a game, a laboratory or a platform.**
