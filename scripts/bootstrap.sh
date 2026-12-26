#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

if ! command -v rustup >/dev/null 2>&1; then
  printf '%s\n' "Rustup is required. Install it from https://rustup.rs/ and rerun this script." >&2
  exit 1
fi

rustup toolchain install stable --profile minimal --component rustfmt --component clippy
rustup component add rustfmt clippy --toolchain stable

if ! command -v cargo-deny >/dev/null 2>&1 || ! cargo deny --version | grep -q '0\.22\.2'; then
  cargo install cargo-deny --version 0.22.2 --locked
fi

printf '\nVivarium development tools are ready.\n'
printf 'Run bash scripts/verify.sh before committing.\n'
printf 'Generate Cargo.lock with bash scripts/refresh-lockfile.sh if it is absent.\n'
printf 'Linux users must also install the native Bevy development libraries listed in README.md.\n'
