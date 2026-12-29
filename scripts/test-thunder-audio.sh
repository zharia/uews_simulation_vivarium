#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

if [[ "${VIVARIUM_THUNDER_AUDIO_TEST:-0}" != "1" ]]; then
  export VIVARIUM_THUNDER_AUDIO_TEST=1
fi

echo "Vivarium real-device thunder check:"
echo "- lightning flash at launch"
echo "- one thunder roll after approximately 7.29 seconds"
echo "- leave the application open for at least 30 seconds"
echo "- this diagnostic runs at 1x world time; ordinary launches remain at 60x"

if command -v wpctl >/dev/null 2>&1; then
  wpctl status || true
elif command -v pactl >/dev/null 2>&1; then
  pactl info || true
elif command -v aplay >/dev/null 2>&1; then
  aplay -l || true
else
  echo "No PipeWire/PulseAudio/ALSA listing utility found; Bevy startup logs remain authoritative for device detection."
fi

cargo run --locked --release --package vivarium
