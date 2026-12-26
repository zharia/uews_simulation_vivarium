#!/usr/bin/env bash
set -euo pipefail

log_file="$1"
xwd_file="$2"
screenshot_file="$3"
vulkan_icd="$4"

timeout --signal=TERM --kill-after=5s 22s \
  env VK_ICD_FILENAMES="$vulkan_icd" WGPU_BACKEND=vulkan \
  cargo run --locked --package vivarium >"$log_file" 2>&1 &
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

sleep 3
if grep -Eiq "failed to process shader error|shader validation error|failed to create render pipeline|could not compile shader|shader compilation failed" "$log_file"; then
  cat "$log_file"
  echo "Bevy reported a shader or render-pipeline failure; refusing to accept the capture." >&2
  exit 1
fi

# Capture the Bevy application window, not the X server root.
window_id="$(xwininfo -root -tree | awk '/"vivarium"/ { print $1; exit }')"
if [[ -z "$window_id" ]]; then
  xwininfo -root -tree
  echo "Could not locate the Vivarium application window." >&2
  exit 1
fi

xwd -id "$window_id" -silent -out "$xwd_file"
convert "$xwd_file" "$screenshot_file"
test -s "$screenshot_file"

dimensions="$(identify -format '%wx%h' "$screenshot_file")"
if [[ "$dimensions" != "1280x720" ]]; then
  echo "Unexpected application-window capture dimensions: $dimensions" >&2
  exit 1
fi

statistics="$(identify -format '%[fx:mean] %[fx:standard_deviation]' "$screenshot_file")"
read -r mean deviation <<<"$statistics"
if awk -v mean="$mean" -v deviation="$deviation" 'BEGIN { exit !(mean > 0.01 && deviation > 0.01) }'; then
  echo "Verified non-blank application-window render (mean=$mean, standard_deviation=$deviation)."
else
  echo "Captured application window is blank or effectively uniform (mean=$mean, standard_deviation=$deviation)." >&2
  exit 1
fi

echo "Captured rendered scene: $screenshot_file"
set +e
wait "$app_pid"
status=$?
set -e
if [[ "$status" -ne 124 && "$status" -ne 137 ]]; then
  echo "Vivarium did not remain running for the full observation window (exit: $status)." >&2
  exit 1
fi
