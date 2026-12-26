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
trap 'rm -f "$log_file"' EXIT

set +e
timeout --signal=TERM --kill-after=5s 20s \
  xvfb-run -a -s "-screen 0 1280x720x24" \
  env VK_ICD_FILENAMES="$vulkan_icd" WGPU_BACKEND=vulkan \
  cargo run --locked --package vivarium >"$log_file" 2>&1
status=$?
set -e

cat "$log_file"

if ! grep -Fq "Vivarium is starting — life, unfolding." "$log_file"; then
  echo "Vivarium startup marker was not observed." >&2
  exit 1
fi

if [[ "$status" -ne 124 && "$status" -ne 137 ]]; then
  echo "Vivarium did not remain running until the smoke-test timeout (exit: $status)." >&2
  exit 1
fi

echo "Vivarium initialised on Mesa llvmpipe Vulkan and remained running for the 20-second smoke-test window."
