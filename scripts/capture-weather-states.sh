#!/usr/bin/env bash
set -euo pipefail

# Capture the actual Bevy renderer under four deterministic atmospheric states.
# The fixed camera, terrain, ocean and shoreline are untouched.
cargo build --locked --package vivarium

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
  cat "$log"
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

python3 - "$out" <<'PY'
import json, sys
from pathlib import Path
from PIL import Image, ImageChops
root = Path(sys.argv[1])
names = ("fair", "overcast", "rain", "storm")
images = []
for name in names:
    path = root / f"{name}.png"
    image = Image.open(path).convert("RGB")
    assert image.size == (1280, 720), (name, image.size)
    assert ImageChops.invert(image).getbbox(), f"{name} is blank"
    report = json.loads((root / f"{name}-runtime.json").read_text())
    assert report["schema"] == "vivarium.runtime-observation.v1"
    images.append(image)
for i, left in enumerate(images):
    for j, right in enumerate(images[i+1:], i+1):
        diff = ImageChops.difference(left, right).convert("L")
        mean = sum(diff.getdata()) / (1280 * 720)
        assert mean > 0.5, f"Weather captures {names[i]} and {names[j]} are indistinguishable"
        print(f"Verified visual distinction {names[i]} vs {names[j]}: mean absolute pixel delta={mean:.3f}")
print("All four Bevy weather captures and runtime telemetry verified.")
PY
