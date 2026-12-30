#!/usr/bin/env bash
set -euo pipefail

# Capture the actual Bevy renderer under four deterministic atmospheric states.
# The fixed camera, terrain, ocean and shoreline are untouched.
if [[ "${VIVARIUM_SKIP_BUILD:-0}" != "1" ]]; then
  cargo build --locked --package vivarium
elif [[ ! -x target/debug/vivarium ]]; then
  echo "VIVARIUM_SKIP_BUILD=1 but target/debug/vivarium is missing; build the application once before invoking this script." >&2
  exit 1
fi

vulkan_icd="$(find /usr/share/vulkan/icd.d -maxdepth 1 -type f -name 'lvp_icd*.json' -print -quit)"
if [[ -z "$vulkan_icd" ]]; then
  echo "Mesa lavapipe Vulkan ICD was not found." >&2
  exit 1
fi
vulkan_summary="$(VK_ICD_FILENAMES="$vulkan_icd" vulkaninfo --summary 2>&1)"
printf '%s\n' "$vulkan_summary"
grep -qi 'llvmpipe' <<<"$vulkan_summary" || {
  echo "Refusing weather captures without the expected software Vulkan renderer." >&2
  exit 1
}

out="${GITHUB_WORKSPACE:-$PWD}/target/weather-evidence"
mkdir -p "$out"
rm -f "$out"/*.png "$out"/*.json "$out"/*.log
for preset in fair overcast rain storm; do
  echo "=== Capturing $preset ==="
  log="$out/$preset.log"
  xwd_file="$(mktemp --suffix=.xwd)"
  screenshot="$out/$preset.png"
  metrics="$out/$preset-runtime.json"
  trap 'rm -f "$xwd_file"' EXIT
  set +e
  VIVARIUM_WEATHER_CAPTURE_PRESET="$preset" timeout --signal=TERM --kill-after=5s 180s \
    xvfb-run -a -s "-screen 0 1280x720x24" \
    bash scripts/capture-window.sh "$log" "$xwd_file" "$screenshot" "$vulkan_icd" "$metrics" "$preset"
  status=$?
  set -e
  if [[ "$status" -ne 0 || ! -s "$screenshot" || ! -s "$metrics" ]]; then
    echo "Capture failed for preset=$preset (exit=$status)." >&2
    exit 1
  fi
  grep -Fq "WEATHER_CAPTURE_PRESET preset=$preset " "$log" || {
    echo "The running application did not confirm preset=$preset." >&2
    exit 1
  }
  identify -format "$preset %wx%h mean=%[fx:mean] deviation=%[fx:standard_deviation]\n" "$screenshot"
  rm -f "$xwd_file"
  trap - EXIT
done

for preset in fair overcast rain storm; do
  screenshot="$out/$preset.png"
  metrics="$out/$preset-runtime.json"
  read -r dimensions mean deviation < <(identify -format '%wx%h %[fx:mean] %[fx:standard_deviation]\n' "$screenshot")
  if [[ "$dimensions" != "1280x720" ]] || ! awk -v mean="$mean" -v deviation="$deviation" 'BEGIN { exit !(mean > 0.01 && deviation > 0.01) }'; then
    echo "Invalid or blank $preset capture: dimensions=$dimensions mean=$mean deviation=$deviation" >&2
    exit 1
  fi
  python3 - "$metrics" "$preset" <<'PY'
import json, sys
from pathlib import Path
report = json.loads(Path(sys.argv[1]).read_text())
assert report["schema"] == "vivarium.runtime-observation.v1", sys.argv[2]
assert report["observation_seconds"] >= 59.0, sys.argv[2]
assert report["sample_count"] >= 10, sys.argv[2]
assert len(report["samples"]) == report["sample_count"], sys.argv[2]
assert report["maximum_rss_kib"] > 0, sys.argv[2]
print(f"Verified {sys.argv[2]} runtime telemetry: {report['sample_count']} samples over {report['observation_seconds']:.1f}s")
PY
done

names=(fair overcast rain storm)
for ((i=0; i<${#names[@]}; i++)); do
  for ((j=i+1; j<${#names[@]}; j++)); do
    left="$out/${names[i]}.png"
    right="$out/${names[j]}.png"
    mean="$(convert "$left" "$right" -compose difference -composite -colorspace Gray -format '%[fx:mean]' info:)"
    awk -v mean="$mean" 'BEGIN { exit !(mean > 0.002) }' || {
      echo "Weather captures ${names[i]} and ${names[j]} are visually indistinguishable (normalised mean pixel delta=$mean)." >&2
      exit 1
    }
    echo "Verified visual distinction ${names[i]} vs ${names[j]}: normalised mean absolute pixel delta=$mean"
  done
done
echo "All four Bevy weather captures and runtime telemetry verified."
