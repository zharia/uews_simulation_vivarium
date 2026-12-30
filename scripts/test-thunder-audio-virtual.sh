#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

icd="$(find /usr/share/vulkan/icd.d -maxdepth 1 -type f -name 'lvp_icd*.json' -print -quit)"
[[ -n "$icd" ]] || { echo "Mesa lavapipe ICD not found." >&2; exit 1; }
summary="$(VK_ICD_FILENAMES="$icd" vulkaninfo --summary 2>&1)"
printf '%s\n' "$summary"
grep -qi llvmpipe <<<"$summary" || { echo "Thunder integration check requires the CI Vulkan renderer." >&2; exit 1; }

out="${GITHUB_WORKSPACE:-$PWD}/target/thunder-audio-evidence"
mkdir -p "$out"
log="$out/virtual-audio.log"
alsa_config="$out/alsa-null.conf"
cat >"$alsa_config" <<'ALSA'
pcm.!default {
    type null
    hint {
        show on
        description "Vivarium CI virtual audio sink"
    }
}
ALSA

if [[ "${VIVARIUM_SKIP_BUILD:-0}" != "1" ]]; then
  cargo build --locked --package vivarium
elif [[ ! -x target/debug/vivarium ]]; then
  echo "VIVARIUM_SKIP_BUILD=1 but target/debug/vivarium is missing; build the application once before invoking this script." >&2
  exit 1
fi
rm -f "$log"
set +e
ALSA_CONFIG_PATH="$alsa_config" \
VIVARIUM_THUNDER_AUDIO_TEST=1 \
VK_ICD_FILENAMES="$icd" WGPU_BACKEND=vulkan \
timeout --signal=TERM --kill-after=5s 35s \
xvfb-run -a -s "-screen 0 1280x720x24" ./target/debug/vivarium >"$log" 2>&1
status=$?
set -e
cat "$log"

if [[ "$status" -ne 124 ]]; then
  echo "Expected the diagnostic application to remain running until the 35-second observation ended (timeout exit 124); got $status." >&2
  exit 1
fi

count="$(grep -Fc "THUNDER_AUDIO_TEST playback started" "$log" || true)"
if [[ "$count" -ne 1 ]]; then
  echo "Expected exactly one thunder playback event through virtual ALSA; found $count." >&2
  exit 1
fi

grep -Fq "THUNDER_AUDIO_TEST playback started at logical_second=8 (one-shot interval)." "$log" || {
  echo "Thunder playback did not begin at the expected 8-second simulation boundary." >&2
  exit 1
}

if grep -Eiq "No audio device found|failed to open audio device|audio device.*unavailable" "$log"; then
  echo "Bevy/CPAL reported that the virtual audio output could not be opened." >&2
  exit 1
fi

echo "Verified Bevy audio output integration: virtual ALSA sink opened, one thunder source started at logical second 8, and no retrigger occurred during the 35-second observation."
