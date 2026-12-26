#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
WORKFLOWS_DIR="$ROOT_DIR/.github/workflows"

if [[ ! -d "$WORKFLOWS_DIR" ]]; then
  printf 'No workflows directory found: %s\n' "$WORKFLOWS_DIR" >&2
  exit 1
fi

violations="$(grep -RhoE 'uses:[[:space:]]*[^[:space:]]+@[[:alnum:]_.-]+' "$WORKFLOWS_DIR" 2>/dev/null | grep -Ev '@[0-9a-f]{40}$' || true)"
if [[ -n "$violations" ]]; then
  printf 'GitHub Actions must be pinned to full 40-character commit SHAs:\n%s\n' "$violations" >&2
  exit 1
fi

printf 'All external GitHub Actions are pinned to immutable commit SHAs.\n'
