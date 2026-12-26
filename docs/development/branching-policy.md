# Branching policy

**This policy is explicit, mandatory and intentionally restrictive.**

## 1. Default: one branch

`main` is the sole permanent branch and the default working branch. Routine development, documentation, fixes, refactoring, CI maintenance and releases are performed directly on `main`.

There is no default feature-branch, workstream-branch, release-branch or GitFlow workflow.

## 2. No automatic branch creation — ever

No branch may be created automatically. This prohibition applies to:

- AI agents and coding assistants.
- GitHub Actions workflows and scripts.
- Dependabot, Renovate and other dependency-management bots.
- Release, deployment, issue-triage and project-management automation.
- Any other bot, integration or service acting on the repository's behalf.

Automation must not create a branch as a side effect of a task, pull request, update, release, test, failed build or recovery operation. It must not create a pull request as a workaround.

The repository must not enable Dependabot version-update pull requests, Renovate PRs or equivalent automated update services. Dependency and toolchain updates are reviewed and applied deliberately by the maintainer.

## 3. Explicit authorisation is the only exception

A non-main branch may be created only when the maintainer explicitly authorises:
1. The exact branch name.
2. The specific task for which it is needed.
3. The intended completion or reconciliation path.

A request to implement a feature, investigate a problem or work independently is **not** branch authorisation. Agents must never infer permission from task size, risk, convenience or duration.

If work cannot safely proceed on `main` and explicit authorisation has not been given, stop and ask. Never create a branch first and seek approval afterwards.

## 4. Pull requests

Do not open pull requests unless the maintainer explicitly requests one. A branch authorisation does not, by itself, authorise a pull request.

The normal integration path is a coherent, tested commit directly to `main`, followed by CI validation. If CI fails, correct the issue on `main`; do not create a repair branch.

## 5. CI and automation constraints

- Workflows may run on pushes to `main`, pull requests that already exist, tags and manual dispatches.
- Workflows must not invoke branch-creation APIs or branch-producing commands.
- Workflows must not push to a newly created branch.
- A manually dispatched lockfile refresh may commit the generated `Cargo.lock` directly to `main`; it must refuse to run from any other ref.
- Release automation consumes maintainer-created version tags. It must not create branches or tags.
- Automated dependency auditing may report findings, but must not open update PRs or push changes.

## 6. Repository protection

Protect `main` against deletion and force-pushes where GitHub repository settings permit, while preserving the maintainer's direct-to-main workflow. Do not impose a pull-request-only merge rule or a required-check gate that prevents the maintainer from pushing directly to `main`.

The GitHub integration available to agents can inspect repository settings but cannot write branch-protection or ruleset settings. The maintainer must apply the settings listed in [repository settings](repository-settings.md).

## 7. Compliance

Any agent or automation that creates a branch without the maintainer's explicit, task-specific authorisation has violated repository policy. Stop the automation, report the event and do not continue work on that branch.
