# GitHub repository settings

This document records the repository-level controls that complement versioned policy and CI. These settings live in GitHub, not in the Git tree.

The repository is public. The available GitHub integration for this task can read settings but cannot mutate repository administration settings. The items below therefore require maintainer action in GitHub Settings.

## Repository metadata

Set the repository description to:

> A persistent autonomous 3D island world and ambient screensaver. Life, unfolding.

Suggested topics: `vivarium`, `bevy`, `rust`, `screensaver`, `ambient-world`, `ecosystem`, `procedural-environment`.

## Branch and workflow controls

- Default branch: `main`.
- Preserve direct-to-main commits by the maintainer.
- Prevent deletion of `main`.
- Block force pushes to `main`.
- Do not require pull requests.
- Do not enable auto-merge.
- Do not enable automated branch deletion or any branch-producing bot.
- Keep Actions workflow permissions read-only by default. The manually dispatched lockfile workflow has a narrowly scoped `contents: write` permission because it commits only `Cargo.lock` directly to `main`.
- Do not enable Dependabot version-update pull requests or security-update pull requests.

**Legacy cleanup:** one Dependabot-generated branch, `dependabot/github_actions/actions/checkout-7`, and its pull request (#1) predated this policy. Pull request #1 has been closed and the Dependabot configuration removed. Delete that now-obsolete branch manually from the repository's Branches page; the available GitHub integration cannot delete refs.

The exact branch rule is documented in [branching-policy.md](branching-policy.md). Never configure a rule that causes an agent or bot to create a branch.

## Dependency security

Enable the dependency graph and Dependabot alerts. Keep automatic Dependabot security updates disabled: alerts are useful; automatic update PRs and their branches are prohibited.

CI performs:
- Cargo dependency advisory, licence, source and duplicate-version checks with `cargo-deny`.
- Dependency review on pull requests that have been explicitly opened.
- Cross-platform compilation, linting and tests.

## Secret protection

For this public repository, GitHub documents free secret-scanning availability for public repositories. In repository Settings → Security → Code security and analysis:

1. Confirm Secret scanning is enabled.
2. Enable Push protection if the setting is available.
3. Review any existing secret-scanning alerts and remediate exposed credentials; revoke and rotate credentials rather than merely deleting them from the latest commit.

Push protection is a GitHub account/repository setting and cannot be enabled by a workflow in this repository. See [GitHub's secret scanning guide](https://docs.github.com/en/code-security/how-tos/secure-your-secrets/detect-secret-leaks/enable-secret-scanning) and [push protection guide](https://docs.github.com/en/code-security/how-tos/secure-your-secrets/prevent-future-leaks/enable-push-protection).

## Code scanning

The repository includes an advanced CodeQL workflow for Rust and GitHub Actions. Once GitHub code scanning is available/enabled for this public repository, findings appear in the Security tab. Review alerts and remediate them; do not suppress findings merely to obtain a green check.

## Manual verification checklist

- [ ] Delete the legacy `dependabot/github_actions/actions/checkout-7` branch (PR #1 is already closed).
- [ ] Repository description and topics set.
- [ ] Default branch is `main`.
- [ ] `main` cannot be deleted or force-pushed.
- [ ] Direct maintainer pushes remain permitted.
- [ ] Dependabot alerts enabled; automatic update PRs disabled.
- [ ] Dependency graph enabled.
- [ ] Secret scanning enabled.
- [ ] Push protection enabled where available.
- [ ] Code scanning alerts visible.
- [ ] Actions default workflow permissions are read-only.
- [ ] No branch-producing automation is enabled.
