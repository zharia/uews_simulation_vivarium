#!/usr/bin/env python3
"""Validate and record the ordinary-run natural weather observation trace."""

from __future__ import annotations

import json
import re
import shutil
import sys
from pathlib import Path

WEATHER_PATTERN = re.compile(
    r"WEATHER_OBSERVATION minute=(?P<minute>\d+) regime=(?P<regime>[A-Za-z]+) "
    r"temp_c=(?P<temperature>[-+0-9.eE]+) humidity=(?P<humidity>[-+0-9.eE]+) "
    r"cloud=(?P<cloud>[-+0-9.eE]+) rain_mm_per_hour=(?P<rain>[-+0-9.eE]+) "
    r"wind_x=(?P<wind_x>[-+0-9.eE]+) wind_z=(?P<wind_z>[-+0-9.eE]+)"
)


def parse_samples(log_path: Path) -> list[dict[str, object]]:
    samples: list[dict[str, object]] = []
    for line in log_path.read_text(encoding="utf-8", errors="replace").splitlines():
        match = WEATHER_PATTERN.search(line)
        if match is None:
            continue
        values = match.groupdict()
        samples.append(
            {
                "minute": int(values["minute"]),
                "regime": values["regime"],
                "temperature_c": float(values["temperature"]),
                "humidity": float(values["humidity"]),
                "cloud_cover": float(values["cloud"]),
                "rain_rate_mm_per_hour": float(values["rain"]),
                "wind_x": float(values["wind_x"]),
                "wind_z": float(values["wind_z"]),
            }
        )
    return samples


def validate_samples(samples: list[dict[str, object]]) -> tuple[list[str], float]:
    if len(samples) < 7:
        raise ValueError(
            f"Expected initial plus six 10-minute weather observations; found {len(samples)}"
        )

    minutes = [int(sample["minute"]) for sample in samples]
    if minutes[0] != 0 or minutes[-1] < 50:
        raise ValueError(f"Weather observation window is incomplete: minutes={minutes}")
    if minutes != sorted(set(minutes)) or any(minute % 10 for minute in minutes):
        raise ValueError(f"Weather observations are not unique ordered 10-minute samples: {minutes}")
    if samples[0]["regime"] != "Fair":
        raise ValueError(
            f"Ordinary application must start in Fair conditions, got {samples[0]['regime']}"
        )

    regimes = sorted({str(sample["regime"]) for sample in samples})
    maximum_cloud = max(float(sample["cloud_cover"]) for sample in samples)
    initial_cloud = float(samples[0]["cloud_cover"])
    if len(regimes) < 2 or maximum_cloud <= initial_cloud + 0.10:
        raise ValueError(
            f"Natural weather did not visibly vary in the unattended window: "
            f"regimes={regimes}, initial_cloud={initial_cloud}, max_cloud={maximum_cloud}"
        )
    return regimes, maximum_cloud


def record_observation(
    log_path: Path,
    output_path: Path,
    end_frame: Path,
    end_output: Path,
    observation_seconds: float,
) -> dict[str, object]:
    samples = parse_samples(log_path)
    regimes, maximum_cloud = validate_samples(samples)
    shutil.copy2(end_frame, end_output)
    report: dict[str, object] = {
        "schema": "vivarium.natural-weather-observation.v1",
        "world_seed_hex": "0x564956415249554d",
        "runtime_mode": "ordinary application launch; no weather capture preset or accelerated test clock",
        "wall_observation_seconds": float(observation_seconds),
        "sample_interval_world_minutes": 10,
        "sample_count": len(samples),
        "regimes_observed": regimes,
        "maximum_cloud_cover": maximum_cloud,
        "samples": samples,
        "start_frame": "vivarium-m1.png",
        "end_frame": end_output.name,
    }
    output_path.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    first_minute = int(samples[0]["minute"])
    last_minute = int(samples[-1]["minute"])
    print(
        f"Verified normal-speed weather observation: {len(samples)} samples over "
        f"world minutes {first_minute}–{last_minute}; regimes={regimes}; "
        f"maximum cloud cover={maximum_cloud:.3f}"
    )
    return report


def main(argv: list[str] | None = None) -> int:
    arguments = list(sys.argv[1:] if argv is None else argv)
    if len(arguments) != 5:
        raise SystemExit(
            "usage: natural_weather_observation.py LOG OUTPUT_JSON END_FRAME END_OUTPUT OBSERVATION_SECONDS"
        )
    log_path, output_path, end_frame, end_output = map(Path, arguments[:4])
    observation_seconds = float(arguments[4])
    record_observation(
        log_path, output_path, end_frame, end_output, observation_seconds
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
