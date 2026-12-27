#!/usr/bin/env bash
set -euo pipefail

report="$(mktemp)"
sleep 4 &
target_pid=$!
cleanup() {
  kill "$target_pid" 2>/dev/null || true
  wait "$target_pid" 2>/dev/null || true
  rm -f "$report"
}
trap cleanup EXIT

python3 scripts/measure-runtime.py "$target_pid" 2 1 "$report"
python3 - "$report" <<'PY'
import json
import math
import sys

with open(sys.argv[1], encoding="utf-8") as stream:
    report = json.load(stream)

assert report["schema"] == "vivarium.runtime-observation.v1"
assert report["observation_seconds"] >= 1.9
assert report["sample_count"] >= 2
assert report["maximum_rss_kib"] > 0
assert math.isfinite(report["average_cpu_percent_one_core"])
assert all(sample["interval_seconds"] > 0 for sample in report["samples"])
assert all(sample["rss_kib"] > 0 for sample in report["samples"])
print("Runtime telemetry integration test passed.")
PY
