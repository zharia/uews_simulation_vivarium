#!/usr/bin/env bash
set -euo pipefail

# Compile before starting the observation window; the timeout measures runtime, not build time.
cargo build --locked --package vivarium

log_file="$(mktemp)"
trap 'rm -f "$log_file"' EXIT

set +e
timeout --signal=TERM --kill-after=5s 20s \
  xvfb-run -a -s "-screen 0 1280x720x24 +extension GLX" \
  env LIBGL_ALWAYS_SOFTWARE=1 WGPU_BACKEND=gl \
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

echo "Vivarium initialised and remained running for the 20-second smoke-test window."
