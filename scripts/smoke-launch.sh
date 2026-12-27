#!/usr/bin/env bash
set -euo pipefail

# Compile before starting the observation window; the timeout measures runtime, not build time.
cargo build --locked --package vivarium

# GitHub-hosted Linux runners do not expose a physical GPU. Use Mesa's Vulkan
# software device explicitly so Bevy exercises its real renderer, not a mock.
vulkan_icd="$(find /usr/share/vulkan/icd.d -maxdepth 1 -type f -name 'lvp_icd*.json' -print -quit)"
if [[ -z "$vulkan_icd" ]]; then
  echo "Mesa lavapipe Vulkan ICD was not found; install mesa-vulkan-drivers." >&2
  exit 1
fi

echo "Using software Vulkan ICD: $vulkan_icd"
vulkan_summary="$(VK_ICD_FILENAMES="$vulkan_icd" vulkaninfo --summary 2>&1)"
printf '%s\n' "$vulkan_summary"
if ! grep -qi 'llvmpipe' <<<"$vulkan_summary"; then
  echo "Vulkan did not expose Mesa llvmpipe; refusing to run a misleading smoke test." >&2
  exit 1
fi

log_file="$(mktemp)"
xwd_file="$(mktemp --suffix=.xwd)"
screenshot_file="${RUNNER_TEMP:-/tmp}/vivarium-m1.png"
evidence_dir="${GITHUB_WORKSPACE:-$PWD}/target/m1-evidence"
metrics_file="$evidence_dir/vivarium-m1-runtime.json"
mkdir -p "$(dirname "$screenshot_file")" "$evidence_dir"
rm -f "$metrics_file"
trap 'rm -f "$log_file" "$xwd_file"' EXIT

# The capture logic lives in its own script so its shell quoting is checked
# independently and shader failures cannot be hidden by nested bash quoting.
set +e
timeout --signal=TERM --kill-after=5s 180s xvfb-run -a -s "-screen 0 1280x720x24" \
  bash scripts/capture-window.sh "$log_file" "$xwd_file" "$screenshot_file" "$vulkan_icd" "$metrics_file"
status=$?
set -e

cat "$log_file"

if [[ "$status" -ne 0 ]]; then
  echo "Headless render capture or application startup failed (exit: $status)." >&2
  exit "$status"
fi
if [[ ! -s "$screenshot_file" ]]; then
  echo "The M1 rendered-scene capture was not produced." >&2
  exit 1
fi
if [[ ! -s "$metrics_file" ]]; then
  echo "The M1 runtime telemetry report was not produced at the workspace evidence path: $metrics_file" >&2
  exit 1
fi
python3 - "$metrics_file" <<'PY'
import json
import sys
from pathlib import Path

report = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
assert report["schema"] == "vivarium.runtime-observation.v1"
assert report["observation_seconds"] >= 59.0
assert report["sample_count"] >= 10
assert len(report["samples"]) == report["sample_count"]
assert report["maximum_rss_kib"] > 0
print(f"Verified runtime evidence JSON: {report['sample_count']} samples over {report['observation_seconds']:.1f}s")
PY

echo "Vivarium initialised on Mesa llvmpipe Vulkan, remained running for a 60-second stability observation, and produced a verified non-blank 1280x720 application-window render capture plus interval-based runtime telemetry."
