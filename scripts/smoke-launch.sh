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
mkdir -p "$(dirname "$screenshot_file")"
trap 'rm -f "$log_file" "$xwd_file"' EXIT

# Keep the real app alive while capturing the Xvfb root window. The inner
# timeout owns the application process; the outer timeout bounds the harness.
set +e
timeout --signal=TERM --kill-after=5s 35s xvfb-run -a -s "-screen 0 1280x720x24" \
  bash -c '
    set -euo pipefail
    log_file="$1"
    xwd_file="$2"
    screenshot_file="$3"
    vulkan_icd="$4"
    timeout --signal=TERM --kill-after=5s 22s \
      env VK_ICD_FILENAMES="$vulkan_icd" WGPU_BACKEND=vulkan \
      cargo run --locked --package vivarium >"$log_file" 2>&1 &
    app_pid=$!
    for _ in $(seq 1 20); do
      if grep -Fq "Vivarium is starting — life, unfolding." "$log_file" 2>/dev/null; then
        break
      fi
      if ! kill -0 "$app_pid" 2>/dev/null; then
        wait "$app_pid" || exit $?
        echo "Vivarium exited before its startup marker." >&2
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
    xwd -root -silent -out "$xwd_file"
    convert "$xwd_file" "$screenshot_file"
    test -s "$screenshot_file"
    echo "Captured rendered scene: $screenshot_file"
    set +e
    wait "$app_pid"
    status=$?
    set -e
    if [[ "$status" -ne 124 && "$status" -ne 137 ]]; then
      echo "Vivarium did not remain running for the full observation window (exit: $status)." >&2
      exit 1
    fi
  ' _ "$log_file" "$xwd_file" "$screenshot_file" "$vulkan_icd"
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

echo "Vivarium initialised on Mesa llvmpipe Vulkan, remained running for 22 seconds, and produced a 1280x720 render capture."
