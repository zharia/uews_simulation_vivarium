#!/usr/bin/env python3
"""Validate Vivarium asset sidecars and verify their source/output digests."""

from __future__ import annotations

import hashlib
import json
import re
import sys
from datetime import date
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "assets"
SLUG = re.compile(r"^[a-z0-9]+(?:-[a-z0-9]+)*$")
SHA256 = re.compile(r"^[a-f0-9]{64}$")


class ValidationError(Exception):
    pass


def require(condition: bool, message: str) -> None:
    if not condition:
        raise ValidationError(message)


def repository_file(relative: str, label: str) -> Path:
    require(isinstance(relative, str) and bool(relative), f"{label}: path must be a non-empty string")
    candidate = (ROOT / relative).resolve()
    require(candidate.is_relative_to(ROOT), f"{label}: path escapes repository: {relative}")
    require(candidate.is_file(), f"{label}: file does not exist: {relative}")
    return candidate


def digest(path: Path) -> str:
    hasher = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            hasher.update(chunk)
    return hasher.hexdigest()


def validate_record(sidecar: Path) -> None:
    try:
        data: dict[str, Any] = json.loads(sidecar.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise ValidationError(f"{sidecar.relative_to(ROOT)}: cannot read valid JSON: {exc}") from exc

    require(data.get("schema_version") == 1, "schema_version must be 1")
    asset_id = data.get("asset_id")
    require(isinstance(asset_id, str) and SLUG.fullmatch(asset_id) is not None, "asset_id must be a lowercase kebab-case identifier")
    for field in ("description", "category"):
        require(isinstance(data.get(field), str) and bool(data[field].strip()), f"{field} is required")
    require(isinstance(data.get("biome_tags"), list), "biome_tags must be an array")

    artifact = data.get("artifact")
    require(isinstance(artifact, dict), "artifact object is required")
    artifact_path = repository_file(artifact.get("path"), "artifact")
    expected = artifact.get("sha256")
    require(isinstance(expected, str) and SHA256.fullmatch(expected) is not None, "artifact.sha256 must be a lowercase SHA-256 digest")
    require(digest(artifact_path) == expected, f"artifact SHA-256 mismatch: {artifact.get('path')}")

    provenance = data.get("provenance")
    require(isinstance(provenance, dict), "provenance object is required")
    for field in ("creator", "source_url", "license", "attribution"):
        require(isinstance(provenance.get(field), str), f"provenance.{field} is required")
    try:
        date.fromisoformat(provenance.get("acquired_at", ""))
    except (TypeError, ValueError) as exc:
        raise ValidationError("provenance.acquired_at must be an ISO date (YYYY-MM-DD)") from exc

    generator = provenance.get("generated_by")
    require(isinstance(generator, dict), "provenance.generated_by object is required")
    for field in ("name", "version", "source_url"):
        require(isinstance(generator.get(field), str) and bool(generator[field].strip()), f"generated_by.{field} is required")

    recipe = provenance.get("recipe")
    require(isinstance(recipe, dict), "provenance.recipe object is required")
    recipe_path = repository_file(recipe.get("path"), "recipe")
    recipe_hash = recipe.get("sha256")
    require(isinstance(recipe_hash, str) and SHA256.fullmatch(recipe_hash) is not None, "recipe.sha256 must be a lowercase SHA-256 digest")
    require(digest(recipe_path) == recipe_hash, f"recipe SHA-256 mismatch: {recipe.get('path')}")
    require("seed" in recipe and isinstance(recipe.get("parameters"), dict), "recipe.seed and recipe.parameters are required")

    require(isinstance(provenance.get("source_assets"), list), "provenance.source_assets must be an array")
    modifications = data.get("modifications")
    require(isinstance(modifications, list), "modifications must be an array")
    redistribution = data.get("redistribution")
    require(isinstance(redistribution, dict) and isinstance(redistribution.get("allowed"), bool), "redistribution.allowed must be an explicit boolean")
    require(isinstance(redistribution.get("notes"), str), "redistribution.notes is required")
    require(redistribution["allowed"], "asset is not approved for redistribution")

    technical = data.get("technical")
    require(isinstance(technical, dict), "technical object is required")
    require(technical.get("units") == "metres", "technical.units must be metres")
    for field in ("dimensions_m", "origin", "bounds_m", "materials", "lods", "animation"):
        require(field in technical, f"technical.{field} is required")
    require(isinstance(technical["dimensions_m"], list) and len(technical["dimensions_m"]) == 3, "dimensions_m must contain three values")
    require(all(isinstance(v, (int, float)) and v > 0 for v in technical["dimensions_m"]), "dimensions_m values must be positive")
    require(isinstance(technical["origin"], str) and bool(technical["origin"].strip()), "technical.origin is required")
    require(isinstance(technical["bounds_m"], dict) and set(technical["bounds_m"]) == {"min", "max"}, "bounds_m must contain min and max")
    for edge in ("min", "max"):
        values = technical["bounds_m"][edge]
        require(isinstance(values, list) and len(values) == 3 and all(isinstance(v, (int, float)) for v in values), f"bounds_m.{edge} must contain three numbers")
    require(all(isinstance(technical[field], list) for field in ("materials", "lods", "animation")), "materials, lods and animation must be arrays")

    print(f"OK  {asset_id}: {sidecar.relative_to(ROOT)}")


def main() -> int:
    sidecars = sorted(ASSETS.rglob("*.asset.json"))
    failures = 0
    for sidecar in sidecars:
        try:
            validate_record(sidecar)
        except ValidationError as exc:
            failures += 1
            print(f"FAIL {sidecar.relative_to(ROOT)}: {exc}", file=sys.stderr)
    if failures:
        print(f"Asset validation failed: {failures} invalid sidecar(s).", file=sys.stderr)
        return 1
    print(f"Asset validation passed: {len(sidecars)} provenance record(s) checked.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
