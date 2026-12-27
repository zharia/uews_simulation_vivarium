#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ROOTCAUSE_BIN="${ROOTCAUSE_BIN:-${ROOT_DIR}/tools/rootcause/target/release/rootcause}"
RECIPE="${ROOT_DIR}/assets/recipes/m1-tropical-island.rcp"
OUT_DIR="${ROOT_DIR}/artifacts/rootcause-m1"

if [[ ! -x "$ROOTCAUSE_BIN" ]]; then
  echo "RootCause CLI not found at: $ROOTCAUSE_BIN" >&2
  echo "Build the pinned RootCause CLI first (see docs/toolchain/README.md)." >&2
  exit 2
fi

rm -rf "$OUT_DIR"
mkdir -p "$OUT_DIR"

"$ROOTCAUSE_BIN" eval "$RECIPE" \
  --target threejs \
  --out terrain_bundle,lookdev6_png,manifest \
  --out-dir "$OUT_DIR" | tee "$OUT_DIR/eval.log"

test -s "$OUT_DIR/island.glb"
test -s "$OUT_DIR/island_height.r16"
test -s "$OUT_DIR/island_lookdev6.png"
test -s "$OUT_DIR/rootcause_manifest.json"

python3 - "$OUT_DIR/rootcause_manifest.json" <<'PY'
import json, pathlib, sys
p = pathlib.Path(sys.argv[1])
manifest = json.loads(p.read_text())
assets = manifest.get("assets", manifest)
print(json.dumps(assets, indent=2)[:12000])
PY

echo "RootCause M1 terrain bundle generated: $OUT_DIR"
