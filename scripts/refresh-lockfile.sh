#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

cargo generate-lockfile
cargo metadata --locked --format-version 1 >/dev/null

printf '\nCargo.lock has been generated and validated.\n'
printf 'Review the dependency changes, then commit Cargo.lock directly to main.\n'
printf 'This script does not create branches, commits or pull requests.\n'
