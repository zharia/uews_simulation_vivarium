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
  ./target/debug/vivarium > >(tee "$log_file") 2>&1 &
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
    echo "Vivarium exited before its startup marker (exit: $status)." >&2
    exit 1
  fi
  sleep 1
done

if ! grep -Fq "Vivarium is starting — life, unfolding." "$log_file"; then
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
    echo "Vivarium exited before a rendered frame was available (exit: $status)." >&2
    exit 1
  fi

  if grep -Eiq "failed to process shader error|shader validation error|failed to create render pipeline|could not compile shader|shader compilation failed" "$log_file"; then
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
  python3 scripts/natural_weather_observation.py "$log_file" "$observation_file" "$post_observation_file" "$observation_end_file" "$observation_seconds"
fi

# Compare cloud-edge structure in the same fixed upper-sky crop at the start and
# end of the ordinary 165-second observation. This deliberately rejects a
# merely animated lighting pass: the edge field itself must evolve.
if [[ "${VIVARIUM_WEATHER_OBSERVATION:-0}" == "1" ]]; then
  start_edges="$(mktemp --suffix=.png)"
  end_edges="$(mktemp --suffix=.png)"
  trap 'rm -f "$start_edges" "$end_edges"; cleanup' EXIT
  convert "$screenshot_file" -crop 1280x300+0+0 +repage -colorspace Gray -edge 1 -threshold 10% "$start_edges"
  convert "$post_observation_file" -crop 1280x300+0+0 +repage -colorspace Gray -edge 1 -threshold 10% "$end_edges"
  cloud_edge_delta="$(convert "$start_edges" "$end_edges" -compose difference -composite -format '%[fx:mean]' info:)"
  awk -v delta="$cloud_edge_delta" 'BEGIN { exit !(delta > 0.0005) }' || {
    echo "Cloud morphology did not measurably evolve during the ordinary-run observation (sky edge delta=$cloud_edge_delta)." >&2
    exit 1
  }
  python3 - "$metrics_file" "$cloud_edge_delta" <<'PY'
import json, sys
from pathlib import Path
path = Path(sys.argv[1]).parent / "vivarium-natural-weather-observation.json"
report = json.loads(path.read_text(encoding="utf-8"))
report["cloud_morphology_edge_delta"] = float(sys.argv[2])
report["cloud_morphology_comparison"] = "same fixed 1280x300 upper-sky crop; grayscale edge maps; start versus end of ordinary 165-second observation"
report["cloud_morphology_visually_changed"] = True
path.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
print(f"Verified evolving cloud morphology: upper-sky edge-map delta={float(sys.argv[2]):.6f}")
PY
  rm -f "$start_edges" "$end_edges"
  trap 'rm -f "$log_file" "$xwd_file"' EXIT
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
