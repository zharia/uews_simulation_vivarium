# Security policy

## Reporting a vulnerability

Please do not report exploitable vulnerabilities in public issues.

Use GitHub's private vulnerability reporting for this repository where available. If private reporting is unavailable, contact the repository maintainers through a private channel listed on the organisation profile.

Include the affected version or commit, impact, reproduction steps and any suggested mitigation. Avoid including real secrets or personal data in reports.

## Scope

Security reports may include vulnerabilities in application code, persistence and import/export paths, asset processing, platform integration, update mechanisms, dependencies, release packaging and CI workflows.

## Automated controls

The repository includes:
- CodeQL analysis for Rust source and GitHub Actions workflows.
- Cargo dependency advisory, licence, source and ban checks.
- Dependency review for explicitly opened pull requests.
- Full commit-SHA pinning for external GitHub Actions, checked by CI.
- Cross-platform formatting, compilation, lint and test checks.

GitHub-native secret scanning and push protection are repository settings. See [repository security settings](docs/development/repository-settings.md) and verify that scanning and push protection are enabled. Public-repository availability does not remove the need to inspect alerts and rotate exposed credentials.

## Response

Maintainers will acknowledge reports as promptly as practicable, assess severity and coordinate remediation and disclosure with the reporter. Do not publicly disclose an unpatched vulnerability.
