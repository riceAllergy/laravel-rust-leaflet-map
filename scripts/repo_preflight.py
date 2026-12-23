#!/usr/bin/env python3
"""Dependency-free structural checks for the Mapcraft Atlas starter."""

from __future__ import annotations

import json
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
errors: list[str] = []


def require(condition: bool, message: str) -> None:
    if not condition:
        errors.append(message)


try:
    cargo = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
except (OSError, tomllib.TOMLDecodeError) as exc:
    print(f"FAIL: Cargo.toml could not be parsed: {exc}", file=sys.stderr)
    raise SystemExit(1)

try:
    package = json.loads((ROOT / "package.json").read_text(encoding="utf-8"))
except (OSError, json.JSONDecodeError) as exc:
    print(f"FAIL: package.json could not be parsed: {exc}", file=sys.stderr)
    raise SystemExit(1)

require(cargo.get("package", {}).get("name") == "mapcraft-atlas", "unexpected Cargo package name")
require(
    cargo.get("dependencies", {}).get("laravel-rust", {}).get("version") == "=0.4.0",
    "Laravel Rust must remain pinned to the reviewed 0.4.0 release",
)
require(package.get("dependencies", {}).get("leaflet") == "1.9.4", "Leaflet runtime must remain pinned to 1.9.4")
require("@types/leaflet" in package.get("dependencies", {}), "Leaflet 1.x TypeScript declarations are missing")
require(not (ROOT / "composer.json").exists(), "Composer manifest found; this must remain a native Rust project")
require(not list(ROOT.rglob("*.php")), "PHP source file found; this must remain a native Rust project")
env_example = (ROOT / ".env.example").read_text(encoding="utf-8")
require("APP_KEY=\n" in env_example, "APP_KEY must be blank so key:generate can initialize it")

required_files = [
    "src/app.rs",
    "src/http/handlers/assets.rs",
    "src/models/asset.rs",
    "src/services/geojson.rs",
    "resources/js/components/AssetMap.tsx",
    "resources/views/app.html",
    "docs/LEAFLET_2_DEEP_RESEARCH.md",
    "docs/DATA_MIGRATION.md",
    "docs/GEOJSON_CONTRACT.md",
]
for relative in required_files:
    require((ROOT / relative).is_file(), f"required file missing: {relative}")

try:
    sample = json.loads((ROOT / "docs/samples/pakandangan-assets.geojson").read_text(encoding="utf-8"))
    require(sample.get("type") == "FeatureCollection", "sample GeoJSON root must be a FeatureCollection")
    features = sample.get("features")
    require(isinstance(features, list) and len(features) > 0, "sample GeoJSON must contain features")
    for index, feature in enumerate(features if isinstance(features, list) else []):
        coordinates = feature.get("geometry", {}).get("coordinates")
        require(
            isinstance(coordinates, list)
            and len(coordinates) >= 2
            and isinstance(coordinates[0], (int, float))
            and isinstance(coordinates[1], (int, float)),
            f"sample feature {index} must have numeric [longitude, latitude] coordinates",
        )
except (OSError, json.JSONDecodeError) as exc:
    errors.append(f"sample GeoJSON could not be parsed: {exc}")

if errors:
    for error in errors:
        print(f"FAIL: {error}", file=sys.stderr)
    raise SystemExit(1)

print("Mapcraft Atlas preflight passed.")
print("- Native Laravel Rust structure; no PHP or Composer runtime.")
print("- Laravel Rust pinned at 0.4.0.")
print("- Leaflet 1.9.4 runtime pin preserved.")
print("- Core architecture, migration, GeoJSON, and Leaflet research files present.")
print("- Sample GeoJSON parses and uses longitude-first positions.")
