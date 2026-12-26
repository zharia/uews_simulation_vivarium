# Instructions for coding agents

Before inspecting, planning or changing this repository, read [PROJECT_MANDATE.md](PROJECT_MANDATE.md) in full.

The mandate is binding. Vivarium is an ambient autonomous-world desktop application / screensaver, not a game, general-purpose physics simulator, sandbox, editor, research platform or online world. Do not expand the product beyond that boundary.

## Mandatory execution order

1. Read [Implementation Roadmap](docs/implementation-roadmap.md). It is the single source of truth for milestone order, current status and the next task.
2. Read [Agent Execution Protocol](docs/development/agent-execution-protocol.md).
3. Work only on the first incomplete milestone and its next unchecked task. Do not skip ahead or create parallel workstreams.
4. Complete that task end-to-end: implementation, relevant tests/visual verification, documentation, roadmap update and commit.
5. Report the exact next task from the roadmap. Do not invent a new direction.

The roadmap is binding. Do not change its sequence, scope, acceptance criteria or active task without explicit maintainer approval. A request to "continue" means continue the current task pointer, not explore adjacent ideas.

## Required project context

Read the following documents when relevant to the active task:
- [Branching policy](docs/development/branching-policy.md)
- [Product design guide](docs/design/product-design-guide.md)
- [Visual style guide](docs/style/visual-style-guide.md)
- [Architecture](docs/architecture/README.md)
- [Development standards](docs/development/standards.md)
- [Procedural asset pipeline](docs/design/procedural-asset-pipeline.md)
- [Production toolchain register](docs/toolchain/README.md)
- [Runbook index](docs/runbooks/README.md); follow the applicable runbook for every external asset-production operation
- [Character rigging and animation](docs/design/character-rigging-and-animation.md) when producing or changing articulated assets, rigs, skinning, animation clips or animation interchange.
- [Simulation Methods and Practices Register](docs/design/simulation-methods-and-practices.md) when designing or changing simulation models, process scheduling, ecological behaviour, validation or performance methods.
- [Weather and Environmental Systems Specification](docs/design/weather-and-environmental-systems.md) when working on atmospheric conditions, weather events, wind, rainfall, hydrology, environmental consequences or weather validation.
- [Selective transfer from Hyperdimensional Boids](docs/design/selective-transfer-hyperdimensional-boids.md) when working on environmental signals, inhabitants or ecological behaviour.
- [Release process](docs/development/release-process.md)

Use the runbooks as the standard operating procedures. If a workflow changes, update its runbook, toolchain lock if applicable, provenance requirements and relevant design/architecture reference in the same change. Record observed failures and validated fixes; do not silently drift from documented commands.

Do not reread or reopen settled architectural research unless a concrete blocker or new contradictory evidence appears.

## Absolute branch rule

**Never create a branch automatically. Ever.** No agent, script, workflow, bot, dependency updater or other automation may create a branch, whether for convenience, isolation, a pull request, a release or a dependency update.

Use the existing `main` branch directly unless the maintainer explicitly authorises a specific named branch for a specific task. Do not infer authorisation. Do not create pull requests unless explicitly requested. Do not install or enable automation that opens pull requests or creates branches.

The only branch creation authority is an explicit instruction from the maintainer. If work cannot proceed on `main` and no such instruction exists, stop and ask.

## Scope and tangent control

For every substantial feature, identify the in-scope ambient-world quality it improves and assess idle resource cost. Prefer the smallest adequate implementation.

Do not:
- start optional enhancements, speculative research or adjacent features;
- add dependencies, crates, tools, services, workflows or abstractions without a requirement in the active task;
- redesign settled architecture or perform opportunistic refactors;
- turn a bounded requirement into a general-purpose framework;
- replace a blocked task with unrelated work;
- claim a scaffold, plan or document means the feature is implemented.

When an adjacent idea appears, defer it in one concise roadmap entry and return to the active task. When genuinely blocked, record the exact blocker and stop rather than changing direction.

If a request conflicts with the mandate or requires changing roadmap scope, stop and ask the maintainer before proceeding.

## Verification and reporting

Run the checks required by the active milestone. For visual work, launch the application and inspect the rendered result; compilation alone is not visual verification. For performance work, record comparable baseline and changed measurements. Report CI states accurately; queued or pending is not passing.

Update documentation with meaningful implementation changes. Tick only completed roadmap tasks, record commit and verification evidence, and move the task pointer to the next unchecked task.

Every completion report must contain:
- **Task:** exact roadmap task completed.
- **Result:** what now works and relevant paths.
- **Verification:** commands/results or precise blocker.
- **Commit:** SHA on `main`.
- **Next task:** exact next roadmap task.

Never commit secrets, generated build output or assets without provenance and redistribution rights.
