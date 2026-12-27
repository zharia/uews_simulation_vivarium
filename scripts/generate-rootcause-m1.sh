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

VERIFY_DIR="${ROOT_DIR}/artifacts/rootcause-m1-verify"
rm -rf "$VERIFY_DIR"
mkdir -p "$VERIFY_DIR"
"$ROOTCAUSE_BIN" eval "$RECIPE" \
  --target threejs \
  --out terrain_bundle,manifest \
  --out-dir "$VERIFY_DIR" > "$VERIFY_DIR/eval.log"
cmp "$OUT_DIR/island_height.r16" "$VERIFY_DIR/island_height.r16"
echo "Determinism check: repeated RootCause heightfield bytes are identical."

python3 - "$OUT_DIR" "$RECIPE" <<'PY'
import hashlib, json, pathlib, sys
out = pathlib.Path(sys.argv[1])
recipe = pathlib.Path(sys.argv[2])
summary = json.loads((out / "eval.log").read_text())
asset = summary["changed"][0]
metadata = {
    "schema_version": "1.0.0",
    "generator": "RootCause",
    "generator_repository": "https://github.com/wrong-nebula/rootcause",
    "generator_revision": "3c993c50bb1ac86576d937660b1fc7a65131b9a1",
    "recipe": "assets/recipes/m1-tropical-island.rcp",
    "recipe_sha256": hashlib.sha256(recipe.read_bytes()).hexdigest(),
    "target": summary["target"],
    "seed": summary["seed"],
    "grid": {"width": 129, "height": 129, "encoding": "uint16-little-endian-normalized"},
    "geometry_hash": asset["geometry_hash"],
    "vertices": asset["vertices"],
    "triangles": asset["triangles"],
    "non_manifold_edges": asset["wood_nm"],
    "terrain_relief_m": asset["terrain_relief_m"],
    "terrain_mean_svf": asset["terrain_mean_svf"],
    "terrain_max_slope_deg": asset["terrain_max_slope_deg"],
    "eco_instances_generated": asset["eco_instances"],
    "heightfield_sha256": hashlib.sha256((out / "island_height.r16").read_bytes()).hexdigest(),
}
(out / "island_source.json").write_text(json.dumps(metadata, indent=2) + "\n")
print(json.dumps(metadata, indent=2))
PY

echo "RootCause M1 terrain bundle generated: $OUT_DIR"
