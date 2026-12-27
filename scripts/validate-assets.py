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
CATEGORIES = {"geology", "vegetation", "coastal-ecology", "habitat-detail", "environment", "other"}
FORMATS = {"glb", "gltf", "png", "jpg", "webp", "ktx2", "wav", "ogg", "other"}


class ValidationError(Exception):
    pass


def require(condition: bool, message: str) -> None:
    if not condition:
        raise ValidationError(message)


def repository_file(relative: Any, label: str) -> Path:
    require(isinstance(relative, str) and bool(relative.strip()), f"{label}: path must be a non-empty string")
    candidate = (ROOT / relative).resolve()
    require(candidate.is_relative_to(ROOT), f"{label}: path escapes repository: {relative}")
    require(candidate.is_file(), f"{label}: file does not exist: {relative}")
    return candidate


def require_text(value: Any, label: str, non_empty: bool = True) -> None:
    require(isinstance(value, str), f"{label} must be a string")
    if non_empty:
        require(bool(value.strip()), f"{label} must not be empty")


def require_digest(value: Any, label: str) -> None:
    require(isinstance(value, str) and SHA256.fullmatch(value) is not None, f"{label} must be a lowercase SHA-256 digest")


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
        raise ValidationError(f"cannot read valid JSON: {exc}") from exc

    require(isinstance(data, dict), "top-level JSON value must be an object")
    require(data.get("schema_version") == 1, "schema_version must be 1")
    asset_id = data.get("asset_id")
    require(isinstance(asset_id, str) and SLUG.fullmatch(asset_id) is not None, "asset_id must be a lowercase kebab-case identifier")
    require_text(data.get("description"), "description")
    require(data.get("category") in CATEGORIES, f"category must be one of: {', '.join(sorted(CATEGORIES))}")
    tags = data.get("biome_tags")
    require(isinstance(tags, list) and all(isinstance(tag, str) and tag.strip() for tag in tags), "biome_tags must be an array of non-empty strings")
    require(len(tags) == len(set(tags)), "biome_tags must not contain duplicates")

    artifact = data.get("artifact")
    require(isinstance(artifact, dict), "artifact object is required")
    artifact_path = repository_file(artifact.get("path"), "artifact")
    require(artifact.get("format") in FORMATS, f"artifact.format must be one of: {', '.join(sorted(FORMATS))}")
    require_digest(artifact.get("sha256"), "artifact.sha256")
    require(artifact_path.parent == sidecar.parent, "asset sidecar must be a sibling of its artifact")
    require(digest(artifact_path) == artifact["sha256"], f"artifact SHA-256 mismatch: {artifact.get('path')}")

    provenance = data.get("provenance")
    require(isinstance(provenance, dict), "provenance object is required")
    for field in ("creator", "source_url", "license"):
        require_text(provenance.get(field), f"provenance.{field}")
    require_text(provenance.get("attribution"), "provenance.attribution", non_empty=False)
    try:
        date.fromisoformat(provenance.get("acquired_at", ""))
    except (TypeError, ValueError) as exc:
        raise ValidationError("provenance.acquired_at must be an ISO date (YYYY-MM-DD)") from exc

    generator = provenance.get("generated_by")
    require(isinstance(generator, dict), "provenance.generated_by object is required")
    for field in ("name", "version", "source_url"):
        require_text(generator.get(field), f"provenance.generated_by.{field}")

    recipe = provenance.get("recipe")
    require(isinstance(recipe, dict), "provenance.recipe object is required")
    recipe_path = repository_file(recipe.get("path"), "recipe")
    require_digest(recipe.get("sha256"), "recipe.sha256")
    require(digest(recipe_path) == recipe["sha256"], f"recipe SHA-256 mismatch: {recipe.get('path')}")
    require("seed" in recipe and isinstance(recipe.get("parameters"), dict), "recipe.seed and recipe.parameters are required")

    source_assets = provenance.get("source_assets")
    require(isinstance(source_assets, list), "provenance.source_assets must be an array")
    for index, source in enumerate(source_assets):
        label = f"provenance.source_assets[{index}]"
        require(isinstance(source, dict), f"{label} must be an object")
        for field in ("asset_id", "source_url", "license"):
            require_text(source.get(field), f"{label}.{field}")
        require_digest(source.get("sha256"), f"{label}.sha256")

    modifications = data.get("modifications")
    require(isinstance(modifications, list), "modifications must be an array")
    for index, modification in enumerate(modifications):
        label = f"modifications[{index}]"
        require(isinstance(modification, dict), f"{label} must be an object")
        require_text(modification.get("description"), f"{label}.description")
        require_text(modification.get("tool"), f"{label}.tool")

    redistribution = data.get("redistribution")
    require(isinstance(redistribution, dict) and isinstance(redistribution.get("allowed"), bool), "redistribution.allowed must be an explicit boolean")
    require_text(redistribution.get("notes"), "redistribution.notes", non_empty=False)
    require(redistribution["allowed"], "asset is not approved for redistribution")

    technical = data.get("technical")
    require(isinstance(technical, dict), "technical object is required")
    require(technical.get("units") == "metres", "technical.units must be metres")
    require_text(technical.get("origin"), "technical.origin")
    dimensions = technical.get("dimensions_m")
    require(isinstance(dimensions, list) and len(dimensions) == 3, "dimensions_m must contain three values")
    require(all(isinstance(value, (int, float)) and value > 0 for value in dimensions), "dimensions_m values must be positive")
    bounds = technical.get("bounds_m")
    require(isinstance(bounds, dict) and set(bounds) == {"min", "max"}, "bounds_m must contain min and max")
    for edge in ("min", "max"):
        values = bounds[edge]
        require(isinstance(values, list) and len(values) == 3 and all(isinstance(value, (int, float)) for value in values), f"bounds_m.{edge} must contain three numbers")
    require(all(low < high for low, high in zip(bounds["min"], bounds["max"])), "each bounds_m min coordinate must be less than its max coordinate")
    for field in ("materials", "lods", "animation"):
        require(isinstance(technical.get(field), list) and all(isinstance(value, str) for value in technical[field]), f"technical.{field} must be an array of strings")

    print(f"OK  {asset_id}: {sidecar.relative_to(ROOT)}")


def validate_rootcause_m1_source() -> None:
    """Validate the generated source-data provenance consumed by the M1 app."""
    metadata_path = ASSETS / "generated/rootcause/m1/island_source.json"
    try:
        data = json.loads(metadata_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise ValidationError(f"cannot read RootCause M1 provenance JSON: {exc}") from exc

    require(isinstance(data, dict), "RootCause M1 provenance must be a JSON object")
    require(data.get("schema_version") == "1.0.0", "RootCause M1 schema_version must be 1.0.0")
    require(data.get("generator") == "RootCause", "RootCause M1 generator identity mismatch")
    require(
        data.get("generator_repository") == "https://github.com/wrong-nebula/rootcause",
        "RootCause M1 generator repository mismatch",
    )
    require(
        data.get("generator_revision") == "3c993c50bb1ac86576d937660b1fc7a65131b9a1",
        "RootCause M1 generator revision is not the reviewed immutable pin",
    )
    require(data.get("seed") == 42, "RootCause M1 seed must remain 42")
    require(data.get("target") == "three_js", "RootCause M1 export target mismatch")

    recipe = repository_file(data.get("recipe"), "RootCause M1 recipe")
    require_digest(data.get("recipe_sha256"), "RootCause M1 recipe_sha256")
    require(digest(recipe) == data["recipe_sha256"], "RootCause M1 recipe SHA-256 mismatch")

    grid = data.get("grid")
    require(isinstance(grid, dict), "RootCause M1 grid metadata is required")
    width, height = grid.get("width"), grid.get("height")
    require(width == 129 and height == 129, "RootCause M1 grid must remain 129×129")
    require(
        grid.get("encoding") == "uint16-little-endian-normalized",
        "RootCause M1 heightfield encoding mismatch",
    )

    heightfield = repository_file("assets/generated/rootcause/m1/island_height.r16", "RootCause M1 heightfield")
    require(heightfield.stat().st_size == width * height * 2, "RootCause M1 R16 byte length does not match its grid")
    require_digest(data.get("heightfield_sha256"), "RootCause M1 heightfield_sha256")
    require(
        digest(heightfield) == data["heightfield_sha256"],
        "RootCause M1 heightfield SHA-256 mismatch",
    )

    for field in ("vertices", "triangles"):
        require(isinstance(data.get(field), int) and data[field] > 0, f"RootCause M1 {field} must be positive")
    require(data.get("non_manifold_edges") == 0, "RootCause M1 source geometry must remain manifold")
    print("OK  RootCause M1: pinned CLI recipe, 129×129 R16 bytes and provenance digests")


def main() -> int:
    sidecars = sorted(ASSETS.rglob("*.asset.json"))
    failures = 0
    try:
        validate_rootcause_m1_source()
    except ValidationError as exc:
        failures += 1
        print(f"FAIL RootCause M1 source: {exc}", file=sys.stderr)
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
