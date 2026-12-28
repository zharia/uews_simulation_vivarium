#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"
mkdir -p artifacts
cargo run --release --locked -p vivarium-core --example weather-benchmark \
  | tee artifacts/weather-performance.json
