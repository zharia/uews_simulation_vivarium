#!/usr/bin/env bash
set -euo pipefail

log_file="$1"
xwd_file="$2"
screenshot_file="$3"
vulkan_icd="$4"
metrics_file="$5"
preset="${6:-baseline}"

# Software Vulkan may need several seconds to compile and warm the atmosphere.
env VK_ICD_FILENAMES="$vulkan_icd" WGPU_BACKEND=vulkan \
  ./target/debug/vivarium >"$log_file" 2>&1 &
app_pid=$!

cleanup() {
  if kill -0 "$app_pid" 2>/dev/null; then
    kill "$app_pid" 2>/dev/null || true
    wait "$app_pid" 2>/dev/null || true
  fi
}
trap cleanup EXIT

for _ in $(seq 1 20); do
  if grep -Fq "Vivarium is starting — life, unfolding." "$log_file" 2>/dev/null; then
    break
  fi
  if ! kill -0 "$app_pid" 2>/dev/null; then
    set +e
    wait "$app_pid"
    status=$?
    set -e
    cat "$log_file"
    echo "Vivarium exited before its startup marker (exit: $status)." >&2
    exit 1
  fi
  sleep 1
done

if ! grep -Fq "Vivarium is starting — life, unfolding." "$log_file"; then
  cat "$log_file"
  echo "Vivarium startup marker was not observed." >&2
  exit 1
fi

# A startup log is not proof that the first camera frame has rendered. Poll
# the actual application window until it contains meaningful image variation.
window_id=""
mean="0"
deviation="0"
sky_fraction="0"
ocean_fraction="0"
sand_fraction="0"
vegetation_fraction="0"
captured=false
# A per-command timeout is not sufficient: repeated slow-but-successful
# image operations can accumulate. Bound the complete capture phase as well.
capture_deadline=$((SECONDS + 35))
for attempt in $(seq 1 30); do
  if (( SECONDS >= capture_deadline )); then
    break
  fi
  if ! kill -0 "$app_pid" 2>/dev/null; then
    set +e
    wait "$app_pid"
    status=$?
    set -e
    cat "$log_file"
    echo "Vivarium exited before a rendered frame was available (exit: $status)." >&2
    exit 1
  fi

  if grep -Eiq "failed to process shader error|shader validation error|failed to create render pipeline|could not compile shader|shader compilation failed" "$log_file"; then
    cat "$log_file"
    echo "Bevy reported a shader or render-pipeline failure; refusing the capture." >&2
    exit 1
  fi

  # Bound every X11/ImageMagick operation: a wedged software-rendering
  # server must not leave the entire CI job waiting indefinitely.
  window_id="$(timeout 5s xwininfo -root -tree 2>/dev/null | awk '/"vivarium"/ { print $1; exit }' || true)"
  if [[ -n "$window_id" ]]; then
    if (( SECONDS >= capture_deadline )); then
      break
    fi
    if ! timeout 8s xwd -id "$window_id" -silent -out "$xwd_file" 2>/dev/null ||
      ! timeout 12s convert "$xwd_file" "$screenshot_file" 2>/dev/null; then
      sleep 1
      continue
    fi
    dimensions="$(timeout 5s identify -format '%wx%h' "$screenshot_file" 2>/dev/null || true)"
    if [[ "$dimensions" != "1280x720" ]]; then
      echo "Unexpected application-window capture dimensions: $dimensions" >&2
      exit 1
    fi

    statistics="$(timeout 5s identify -format '%[fx:mean] %[fx:standard_deviation]' "$screenshot_file" 2>/dev/null || true)"
    if [[ -z "$statistics" ]]; then
      sleep 1
      continue
    fi
    read -r mean deviation <<<"$statistics"

    # A sky-only or single-material frame is not a scene capture. Require
    # representative sky, ocean, sand and vegetation pixels before accepting
    # the image; this prevents a premature first frame from passing on variance.
    if (( SECONDS >= capture_deadline )); then
      break
    fi
    if [[ "$preset" == "overcast" || "$preset" == "rain" || "$preset" == "storm" ]]; then
      # Cloud regimes have a neutral/grey sky, not the saturated blue used by
      # the fair-weather classifier. Restrict this test to the upper sky band.
      sky_fraction="$(timeout 8s convert "$screenshot_file" -crop 1280x240+0+0 +repage -resize '160x30!' -fx '((r>0.06)&&(g>0.06)&&(b>0.06))?1:0' -format '%[fx:mean]' info:)"
    else
      sky_fraction="$(timeout 8s convert "$screenshot_file" -resize '160x90!' -fx '((r>0.25)&&(g>r*1.15)&&(b>g*1.03)&&(g>0.31)&&(b>0.39))?1:0' -format '%[fx:mean]' info:)"
    fi
    if (( SECONDS >= capture_deadline )); then break; fi
    ocean_fraction=
    if [[ "$preset" == "overcast" || "$preset" == "rain" || "$preset" == "storm" ]]; then
      ocean_fraction="$(timeout 8s convert "$screenshot_file" -resize '160x90!' -fx '((r<0.34)&&(g>0.10)&&(g<0.72)&&(b>g*1.05))?1:0' -format '%[fx:mean]' info:)"
    else
      ocean_fraction="$(timeout 8s convert "$screenshot_file" -resize '160x90!' -fx '((r<0.24)&&(g>0.22)&&(g<0.67)&&(b>g*1.10))?1:0' -format '%[fx:mean]' info:)"
    fi
    if (( SECONDS >= capture_deadline )); then break; fi
    sand_fraction=
    if [[ "$preset" == "overcast" || "$preset" == "rain" || "$preset" == "storm" ]]; then
      sand_fraction="$(timeout 8s convert "$screenshot_file" -resize '160x90!' -fx '((r>0.34)&&(g>0.28)&&(b>0.18)&&(r>g*1.02)&&(g>b*1.04))?1:0' -format '%[fx:mean]' info:)"
    else
      sand_fraction="$(timeout 8s convert "$screenshot_file" -resize '160x90!' -fx '((r>0.59)&&(g>0.51)&&(b>0.35)&&(r>g*1.02)&&(g>b*1.05))?1:0' -format '%[fx:mean]' info:)"
    fi
    if (( SECONDS >= capture_deadline )); then break; fi
    vegetation_fraction=
    if [[ "$preset" == "overcast" || "$preset" == "rain" || "$preset" == "storm" ]]; then
      vegetation_fraction="$(timeout 8s convert "$screenshot_file" -resize '160x90!' -fx '((g>0.12)&&(g>r*1.12)&&(g>b*1.04)&&(r<0.68)&&(b<0.82))?1:0' -format '%[fx:mean]' info:)"
    else
      vegetation_fraction="$(timeout 8s convert "$screenshot_file" -resize '160x90!' -fx '((g>0.27)&&(g>r*1.30)&&(g>b*1.10)&&(r<0.59)&&(b<0.75))?1:0' -format '%[fx:mean]' info:)"
    fi

    if awk -v mean="$mean" -v deviation="$deviation" -v sky="$sky_fraction" -v ocean="$ocean_fraction" -v sand="$sand_fraction" -v vegetation="$vegetation_fraction" 'BEGIN { exit !(mean > 0.01 && deviation > 0.01 && sky > 0.005 && ocean > 0.005 && sand > 0.005 && vegetation > 0.002) }'; then
      echo "Verified full-scene application render after ${attempt}s (sky=$sky_fraction, ocean=$ocean_fraction, sand=$sand_fraction, vegetation=$vegetation_fraction)."
      captured=true
      break
    fi
  fi

  sleep 1
done

if [[ "$captured" != true ]]; then
  cat "$log_file"
  echo "No complete scene frame appeared within 30 seconds (mean=$mean, standard_deviation=$deviation, sky=$sky_fraction, ocean=$ocean_fraction, sand=$sand_fraction, vegetation=$vegetation_fraction)." >&2
  exit 1
fi

echo "Captured rendered scene: $screenshot_file"

# Measure process CPU using /proc tick deltas over real monotonic intervals.
# ps %CPU is a lifetime average and is unsuitable for idle-interval telemetry.
observation_seconds=90
if [[ "${VIVARIUM_WEATHER_OBSERVATION:-0}" == "1" ]]; then
  observation_seconds=165
fi
python3 scripts/measure-runtime.py "$app_pid" "$observation_seconds" 5 "$metrics_file"

window_id="$(timeout 5s xwininfo -root -tree 2>/dev/null | awk '/"vivarium"/ { print $1; exit }' || true)"
post_observation_file="${screenshot_file%.png}-post-observation.png"
if [[ -z "$window_id" ]] ||
  ! timeout 8s xwd -id "$window_id" -silent -out "$xwd_file" 2>/dev/null ||
  ! timeout 12s convert "$xwd_file" "$post_observation_file" 2>/dev/null; then
  cat "$log_file"
  echo "The application did not produce a second frame after the stability observation." >&2
  exit 1
fi

dimensions="$(timeout 5s identify -format '%wx%h' "$post_observation_file" 2>/dev/null || true)"
statistics="$(timeout 5s identify -format '%[fx:mean] %[fx:standard_deviation]' "$post_observation_file" 2>/dev/null || true)"
read -r mean deviation <<<"$statistics"
if [[ "$dimensions" != "1280x720" ]] ||
  ! awk -v mean="$mean" -v deviation="$deviation" 'BEGIN { exit !(mean > 0.01 && deviation > 0.01) }'; then
  echo "The post-observation frame is blank or has unexpected dimensions ($dimensions)." >&2
  exit 1
fi

if [[ "${VIVARIUM_WEATHER_OBSERVATION:-0}" == "1" ]]; then
  observation_file="$(dirname "$metrics_file")/vivarium-natural-weather-observation.json"
  observation_end_file="$(dirname "$metrics_file")/vivarium-natural-weather-observation-end.png"
  python3 - "$log_file" "$observation_file" "$post_observation_file" "$observation_end_file" "$observation_seconds" <<'PY'
import json
import re
import shutil
import sys
from pathlib import Path

log_path, output_path, end_frame, end_output = map(Path, sys.argv[1:])
pattern = re.compile(
    r"WEATHER_OBSERVATION minute=(?P<minute>\d+) regime=(?P<regime>[A-Za-z]+) "
    r"temp_c=(?P<temperature>[-+0-9.eE]+) humidity=(?P<humidity>[-+0-9.eE]+) "
    r"cloud=(?P<cloud>[-+0-9.eE]+) rain_mm_per_hour=(?P<rain>[-+0-9.eE]+) "
    r"wind_x=(?P<wind_x>[-+0-9.eE]+) wind_z=(?P<wind_z>[-+0-9.eE]+)"
)
samples = []
for line in log_path.read_text(encoding="utf-8", errors="replace").splitlines():
    match = pattern.search(line)
    if not match:
        continue
    values = match.groupdict()
    samples.append({
        "minute": int(values["minute"]),
        "regime": values["regime"],
        "temperature_c": float(values["temperature"]),
        "humidity": float(values["humidity"]),
        "cloud_cover": float(values["cloud"]),
        "rain_rate_mm_per_hour": float(values["rain"]),
        "wind_x": float(values["wind_x"]),
        "wind_z": float(values["wind_z"]),
    })
if len(samples) < 7:
    raise SystemExit(f"Expected initial plus six 10-minute weather observations; found {len(samples)}")
minutes = [sample["minute"] for sample in samples]
if minutes[0] != 0 or minutes[-1] < 50:
    raise SystemExit(f"Weather observation window is incomplete: minutes={minutes}")
if minutes != sorted(set(minutes)) or any(minute % 10 for minute in minutes):
    raise SystemExit(f"Weather observations are not unique ordered 10-minute samples: {minutes}")
if samples[0]["regime"] != "Fair":
    raise SystemExit(f"Ordinary application must start in Fair conditions, got {samples[0]['regime']}")
regimes = sorted({sample["regime"] for sample in samples})
maximum_cloud = max(sample["cloud_cover"] for sample in samples)
if len(regimes) < 2 or maximum_cloud <= samples[0]["cloud_cover"] + 0.10:
    raise SystemExit(
        f"Natural weather did not visibly vary in the unattended window: regimes={regimes}, "
        f"initial_cloud={samples[0]['cloud_cover']}, max_cloud={maximum_cloud}"
    )
shutil.copy2(end_frame, end_output)
report = {
    "schema": "vivarium.natural-weather-observation.v1",
    "world_seed_hex": "0x564956415249554d",
    "runtime_mode": "ordinary application launch; no weather capture preset or accelerated test clock",
    "wall_observation_seconds": float(sys.argv[5]),
    "sample_interval_world_minutes": 10,
    "sample_count": len(samples),
    "regimes_observed": regimes,
    "maximum_cloud_cover": maximum_cloud,
    "samples": samples,
    "start_frame": "vivarium-m1.png",
    "end_frame": end_output.name,
}
output_path.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
print(
    f"Verified normal-speed weather observation: {len(samples)} samples over "
    f"world minutes {minutes[0]}–{minutes[-1]}; regimes={regimes}; "
    f"maximum cloud cover={maximum_cloud:.3f}"
)
PY
fi

rm -f "$post_observation_file"
echo "Post-observation frame verified: ${dimensions}; initial weather-state screenshot preserved; interval-based runtime telemetry: ${metrics_file}."

# Shut down cleanly after the observation window.
kill -TERM "$app_pid" 2>/dev/null || true
set +e
wait "$app_pid"
status=$?
set -e
if [[ "$status" -ne 0 && "$status" -ne 143 ]]; then
  echo "Vivarium exited unexpectedly after the stability observation (exit: $status)." >&2
  exit 1
fi
