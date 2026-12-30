#!/usr/bin/env bash
set -euo pipefail

# Compile before starting the observation window; the timeout measures runtime, not build time.
if [[ "${VIVARIUM_SKIP_BUILD:-0}" != "1" ]]; then
  cargo build --locked --package vivarium
elif [[ ! -x target/debug/vivarium ]]; then
  echo "VIVARIUM_SKIP_BUILD=1 but target/debug/vivarium is missing; build the application once before invoking this script." >&2
  exit 1
fi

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
env -u VIVARIUM_WEATHER_CAPTURE_PRESET VIVARIUM_WEATHER_OBSERVATION=1 \
  timeout --signal=TERM --kill-after=5s 240s xvfb-run -a -s "-screen 0 1280x720x24" \
  bash scripts/capture-window.sh "$log_file" "$xwd_file" "$screenshot_file" "$vulkan_icd" "$metrics_file"
status=$?
set -e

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
assert report["observation_seconds"] >= 164.0
assert report["sample_count"] >= 10
assert len(report["samples"]) == report["sample_count"]
assert report["maximum_rss_kib"] > 0
print(f"Verified runtime evidence JSON: {report['sample_count']} samples over {report['observation_seconds']:.1f}s")
natural = json.loads((Path(sys.argv[1]).parent / "vivarium-natural-weather-observation.json").read_text(encoding="utf-8"))
assert natural["schema"] == "vivarium.natural-weather-observation.v1"
assert natural["world_seed_hex"] == "0x564956415249554d"
assert natural["runtime_mode"].startswith("ordinary application launch")
assert natural["wall_observation_seconds"] >= 164
assert natural["sample_count"] >= 7
assert natural["samples"][0]["minute"] == 0
assert natural["samples"][-1]["minute"] >= 50
assert natural["samples"][0]["regime"] == "Fair"
assert len(natural["regimes_observed"]) >= 2
assert natural["maximum_cloud_cover"] > natural["samples"][0]["cloud_cover"] + 0.10
end_frame = Path(sys.argv[1]).parent / natural["end_frame"]
assert end_frame.is_file() and end_frame.stat().st_size > 0
print(f"Verified natural weather: {natural['sample_count']} samples, regimes={natural['regimes_observed']}, final minute={natural['samples'][-1]['minute']}")
PY

echo "Vivarium initialised on Mesa llvmpipe Vulkan, remained running for a 165-second stability observation, and produced a verified scene render, natural-weather state trace and end-frame evidence."
