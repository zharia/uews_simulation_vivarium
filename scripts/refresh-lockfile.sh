#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

cargo generate-lockfile
cargo metadata --locked --format-version 1 >/dev/null

printf '\nCargo.lock has been generated and validated.\n'
printf 'The lockfile workflow verifies resolution and publishes Cargo.lock directly to main.\n'
printf 'The push triggers the full read-only CI matrix; this script does not create branches or pull requests.\n'
