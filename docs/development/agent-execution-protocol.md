# Agent execution protocol

**Status:** Mandatory  
**Applies to:** Every human-directed or autonomous coding agent operating in this repository.

This protocol exists to keep implementation linear, bounded and deliverable. It is subordinate to the [Project Mandate](../../PROJECT_MANDATE.md) and works with the [Implementation Roadmap](../implementation-roadmap.md).

## Before doing anything

1. Read `PROJECT_MANDATE.md` in full.
2. Read `AGENTS.md` and the active milestone in the implementation roadmap.
3. Read only the design/architecture documents directly relevant to the active task.
4. Inspect the current implementation and tests before proposing changes.
5. Confirm the current task pointer. If the roadmap does not identify one, do not invent a new workstream; update the pointer only after establishing the actual first incomplete task.

## One task, one direction

- Work only on the first incomplete milestone and its next unchecked task.
- Do not skip ahead, parallelise later milestones or start a second workstream.
- Do not reinterpret "continue" as permission to redesign the project.
- Do not produce a menu of architectural options when the roadmap already decides the approach.
- Do not repeatedly research settled decisions. Reopen a decision only when a concrete implementation blocker or new contradictory evidence appears.
- Do not add features because they are interesting, elegant, fashionable or potentially useful later.
- Do not expand a task into a refactor unless the refactor is the smallest necessary way to complete that task.
- Do not create abstractions for hypothetical future consumers.
- Do not add dependencies or tools unless the active task cannot reasonably be completed without them.
- Do not change product scope, milestone order, acceptance criteria or architectural decisions without explicit maintainer approval.

## Tangent-control procedure

When an adjacent idea appears:

1. Ask whether it is explicitly required by the active task's acceptance criteria.
2. If no, do not research or implement it.
3. If it is potentially valuable, add one concise entry to the roadmap's Deferred section with the reason it is deferred.
4. Return immediately to the active task.

When blocked:

1. Identify the exact failing command, missing input, external permission or unresolved decision.
2. Make one focused attempt to resolve it within the active task.
3. If it remains blocked by an external dependency or maintainer decision, record the blocker and stop.
4. Never replace the blocked task with an unrelated task to appear productive.

## Change discipline

- Make the smallest complete change that satisfies the active task.
- Preserve existing working behaviour.
- Avoid opportunistic formatting, renaming, broad cleanup and unrelated documentation rewrites.
- Do not add a crate, plugin, service, workflow or dependency without a demonstrated need.
- Never create branches or pull requests. Work directly on `main`; explicit, task-specific maintainer authorisation is the sole exception.
- Never force-push, rewrite history or discard another contributor's changes.
- Never commit generated build output, secrets or assets with incomplete provenance.

## Verification

- Run the narrowest relevant test while iterating.
- Before declaring a task complete, run the milestone's required checks and the repository verification suite when applicable.
- For visual changes, run the application and inspect the actual rendered result. A successful compile is not visual verification.
- For performance changes, record baseline and changed measurements under comparable conditions.
- For procedural assets, run the provenance validator and inspect the actual generated output.
- Report failed, skipped, unavailable and queued checks honestly. Do not call a pending workflow a pass.
- Do not add unrelated tests merely to inflate coverage or delay a completed task.

## Documentation and milestone bookkeeping

For each completed task:

1. Update the relevant implementation documentation.
2. Tick only the task actually completed in the roadmap.
3. Record commit SHA and concise verification evidence in the milestone's evidence notes.
4. Move the task pointer to the next unchecked task.
5. Mark a milestone complete only when every task and its exit gate are satisfied.
6. Keep exactly one milestone active.

Do not mark a design document, plan, scaffold or placeholder as an implemented feature.

## Required completion report

Every task report must contain only:

- **Task:** the exact roadmap task completed.
- **Result:** what now works, with relevant file paths.
- **Verification:** commands/results, visual evidence or precise blocker.
- **Commit:** commit SHA on `main`.
- **Next task:** copy the exact next task from the roadmap.

Do not append speculative recommendations or a new list of possible future improvements.

## Stop conditions

Stop and ask the maintainer only when:
- a requested change conflicts with the Project Mandate;
- an acceptance criterion cannot be met without changing scope or architecture;
- a licence or redistribution right is unclear;
- a required external permission or credential is unavailable;
- the repository state is unsafe to modify without resolving ownership/conflict.

Do not ask questions whose answers are already established in the mandate, roadmap or architecture decisions.
