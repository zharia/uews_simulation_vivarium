#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
icd="$(find /usr/share/vulkan/icd.d -maxdepth 1 -type f -name 'lvp_icd*.json' -print -quit)"
[[ -n "$icd" ]] || { echo "Mesa lavapipe ICD not found." >&2; exit 1; }
summary="$(VK_ICD_FILENAMES="$icd" vulkaninfo --summary 2>&1)"
printf '%s\n' "$summary"
grep -qi llvmpipe <<<"$summary" || { echo "Integrated sequence requires llvmpipe CI renderer." >&2; exit 1; }
out="${GITHUB_WORKSPACE:-$PWD}/target/integrated-weather-evidence"
mkdir -p "$out"
log="$out/integrated-weather.log"
trace="$out/integrated-weather-sequence.json"
shot="$out/integrated-weather-start.png"
rm -f "$log" "$trace" "$shot" "$shot.xwd"
if [[ "${VIVARIUM_SKIP_BUILD:-0}" != "1" ]]; then
  cargo build --locked --package vivarium
elif [[ ! -x target/debug/vivarium ]]; then
  echo "VIVARIUM_SKIP_BUILD=1 but target/debug/vivarium is missing; build the application once before invoking this script." >&2
  exit 1
fi
set +e
VIVARIUM_INTEGRATED_WEATHER_SEQUENCE=1 VK_ICD_FILENAMES="$icd" WGPU_BACKEND=vulkan \
 timeout --signal=TERM --kill-after=5s 360s xvfb-run -a -s "-screen 0 1280x720x24" \
 bash -c '
  set -euo pipefail
  ./target/debug/vivarium >"$1" 2>&1 & pid=$!
  trap "kill -TERM $pid 2>/dev/null || true; wait $pid 2>/dev/null || true" EXIT
  for _ in $(seq 1 30); do
   grep -Fq "Vivarium is starting — life, unfolding." "$1" && break
   kill -0 "$pid" 2>/dev/null || { cat "$1"; exit 1; }
   sleep 1
  done
  grep -Fq "Vivarium is starting — life, unfolding." "$1" || { cat "$1"; exit 1; }
  wid=""
  for _ in $(seq 1 30); do
   wid="$(xwininfo -root -tree 2>/dev/null | awk '\''tolower($0) ~ /vivarium/ {print $1; exit}'\'' || true)"
   [[ -n "$wid" ]] && break
   sleep 1
  done
  [[ -n "$wid" ]] || { cat "$1"; exit 1; }
  rendered=false
  for attempt in $(seq 1 30); do
   xwd -id "$wid" -silent -out "$2.xwd"
   convert "$2.xwd" "$2"
   if identify -format "%wx%h %[fx:mean] %[fx:standard_deviation]\\n" "$2" | awk '\''$1=="1280x720" && $2>0.01 && $3>0.01 {ok=1} END {exit !ok}'\''; then
    rendered=true
    break
   fi
   sleep 1
  done
  [[ "$rendered" == true ]] || { echo "No complete rendered scene appeared." >&2; exit 1; }
  for _ in $(seq 1 360); do
   grep -Fq "INTEGRATED_WEATHER_SEQUENCE complete: 1440 natural world minutes" "$1" && exit 0
   kill -0 "$pid" 2>/dev/null || { cat "$1"; exit 1; }
   sleep 1
  done
  cat "$1"; echo "Integrated weather sequence timed out." >&2; exit 1
 ' _ "$log" "$shot"
status=$?
set -e
[[ "$status" -eq 0 ]] || { echo "Integrated weather app failed: $status" >&2; exit "$status"; }
python3 - "$log" "$trace" <<'PY'
import sys
from pathlib import Path
sys.path.insert(0, "scripts")
from natural_weather_observation import record_integrated_day
record_integrated_day(Path(sys.argv[1]), Path(sys.argv[2]))
PY
echo "Integrated trace: $trace"
echo "Integrated initial frame: $shot"
