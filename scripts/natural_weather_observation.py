#!/usr/bin/env python3
"""Validate and record the ordinary-run natural weather observation trace."""

from __future__ import annotations

import json
import math
import re
import shutil
import sys
from pathlib import Path


KNOWN_REGIMES = {"Fair", "TradeWind", "Unsettled", "Wet"}


def validate_physical_ranges(samples: list[dict[str, object]]) -> None:
    """Reject unknown regimes and physically invalid atmospheric values."""
    for index, sample in enumerate(samples):
        minute = sample.get("minute", index)
        regime = str(sample.get("regime", ""))
        if regime not in KNOWN_REGIMES:
            raise ValueError(f"Unknown weather regime at minute {minute}: {regime!r}")
        for field in (
            "temperature_c", "humidity", "cloud_cover",
            "rain_rate_mm_per_hour", "wind_x", "wind_z",
        ):
            try:
                value = float(sample[field])
            except (KeyError, TypeError, ValueError) as error:
                raise ValueError(f"Invalid {field} at minute {minute}") from error
            if not math.isfinite(value):
                raise ValueError(f"Non-finite {field} at minute {minute}: {value}")
        humidity = float(sample["humidity"])
        cloud = float(sample["cloud_cover"])
        rain = float(sample["rain_rate_mm_per_hour"])
        if not 0.0 <= humidity <= 1.0:
            raise ValueError(f"Humidity outside [0, 1] at minute {minute}: {humidity}")
        if not 0.0 <= cloud <= 1.0:
            raise ValueError(f"Cloud cover outside [0, 1] at minute {minute}: {cloud}")
        if rain < 0.0:
            raise ValueError(f"Negative rainfall at minute {minute}: {rain}")

LIGHTNING_PATTERN = re.compile(
    r"WEATHER_LIGHTNING logical_second=(?P<second>\d+) minute=(?P<minute>\d+) "
    r"strike_count=(?P<count>\d+) flash_intensity=(?P<intensity>[-+0-9.eE]+) "
    r"thunder_delay_s=(?P<delay>[-+0-9.eE]+)"
)
THUNDER_PATTERN = re.compile(
    r"WEATHER_THUNDER logical_second=(?P<second>\d+) strike_count=(?P<count>\d+) "
    r"thunder_remaining_s=(?P<remaining>[-+0-9.eE]+)"
)


def parse_lightning_events(log_path: Path) -> list[dict[str, float | int]]:
    events = []
    for line in log_path.read_text(encoding="utf-8", errors="replace").splitlines():
        match = LIGHTNING_PATTERN.search(line)
        if match is None:
            continue
        values = match.groupdict()
        event = {
            "logical_second": int(values["second"]),
            "minute": int(values["minute"]),
            "strike_count": int(values["count"]),
            "flash_intensity": float(values["intensity"]),
            "thunder_delay_s": float(values["delay"]),
        }
        if not math.isfinite(event["flash_intensity"]) or not math.isfinite(event["thunder_delay_s"]):
            raise ValueError(f"Non-finite lightning event values: {event}")
        if (
            event["logical_second"] < 1
            or event["logical_second"] > 86_400
            or event["minute"] != event["logical_second"] // 60
            or event["strike_count"] != len(events) + 1
            or not 0.72 <= event["flash_intensity"] <= 1.0
            or not 0.0 <= event["thunder_delay_s"] <= 10.4
        ):
            raise ValueError(f"Invalid or non-monotonic lightning event: {event}")
        events.append(event)
    return events


def parse_thunder_arrivals(log_path: Path) -> list[dict[str, float | int]]:
    arrivals = []
    for line in log_path.read_text(encoding="utf-8", errors="replace").splitlines():
        match = THUNDER_PATTERN.search(line)
        if match is None:
            continue
        values = match.groupdict()
        arrival = {
            "logical_second": int(values["second"]),
            "strike_count": int(values["count"]),
            "thunder_remaining_s": float(values["remaining"]),
        }
        if (
            arrival["logical_second"] < 1
            or arrival["logical_second"] > 86_400
            or arrival["strike_count"] != len(arrivals) + 1
            or not math.isfinite(arrival["thunder_remaining_s"])
            or not 0.0 < arrival["thunder_remaining_s"] <= 2.4
        ):
            raise ValueError(f"Invalid or non-monotonic thunder arrival: {arrival}")
        arrivals.append(arrival)
    return arrivals


def validate_lightning_lifecycle(
    strikes: list[dict[str, float | int]],
    arrivals: list[dict[str, float | int]],
) -> None:
    if not strikes:
        raise ValueError("Integrated application trace contains no generated lightning event")
    if not arrivals:
        raise ValueError("Integrated application trace contains no delayed thunder arrival")
    strikes_by_count = {int(event["strike_count"]): event for event in strikes}
    for arrival in arrivals:
        count = int(arrival["strike_count"])
        strike = strikes_by_count.get(count)
        if strike is None:
            raise ValueError(f"Thunder arrival has no matching lightning strike: {arrival}")
        elapsed = int(arrival["logical_second"]) - int(strike["logical_second"])
        delay = float(strike["thunder_delay_s"])
        if elapsed < delay - 1e-6 or elapsed > delay + 1.01:
            raise ValueError(
                f"Thunder arrival violates distance-derived delay for strike {count}: "
                f"elapsed={elapsed}s, expected={delay:.3f}s"
            )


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
    validate_physical_ranges(samples)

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


def find_clearing_dry_period(
    samples: list[dict[str, object]],
    after_minute: int,
    minimum_minutes: int = 60,
) -> dict[str, int]:
    """Require a sustained post-thunderstorm interval of genuinely clear, dry weather."""
    run_start: int | None = None
    run_end: int | None = None
    for sample in samples:
        minute = int(sample["minute"])
        clear_and_dry = (
            minute > after_minute
            and float(sample["rain_rate_mm_per_hour"]) <= 0.15
            and float(sample["cloud_cover"]) <= 0.44
            and str(sample["regime"]) in {"Fair", "TradeWind"}
        )
        if clear_and_dry:
            if run_start is None:
                run_start = minute
            run_end = minute
            duration = minute - run_start + 1
            if duration >= minimum_minutes:
                return {
                    "start_minute": run_start,
                    "end_minute": minute,
                    "duration_minutes": duration,
                }
        else:
            run_start = None
            run_end = None

    raise ValueError(
        "Integrated application did not produce a post-thunderstorm clearing "
        f"period of at least {minimum_minutes} consecutive minutes "
        "(rain <= 0.15 mm/h, cloud cover <= 0.44, Fair or TradeWind)"
    )


def validate_integrated_day(samples: list[dict[str, object]]) -> dict[str, object]:
    """Require a complete, unforced production-seed day from the Bevy app."""
    if len(samples) != 1_441:
        raise ValueError(f"Expected 1,441 minute samples, found {len(samples)}")
    validate_physical_ranges(samples)
    minutes = [int(sample["minute"]) for sample in samples]
    if minutes != list(range(1_441)):
        raise ValueError("Integrated application trace must contain every minute 0..1440 exactly once")
    regimes = [str(sample["regime"]) for sample in samples]
    required = {"Fair", "TradeWind", "Unsettled", "Wet"}
    missing = sorted(required.difference(regimes))
    if missing:
        raise ValueError(f"Integrated natural day omitted regimes: {missing}")
    wet_indices = [i for i, regime in enumerate(regimes) if regime == "Wet"]
    fair_after_wet = any(
        regime == "Fair" for wet_start in wet_indices
        for regime in regimes[wet_start + 1:]
    )
    if not fair_after_wet:
        raise ValueError("Integrated application did not return to Fair after a Wet interval")
    shower = [i for i, s in enumerate(samples) if 0.0 < float(s["rain_rate_mm_per_hour"]) <= 12.0]
    heavy = [i for i, s in enumerate(samples) if float(s["rain_rate_mm_per_hour"]) > 12.0]
    storm = [i for i, s in enumerate(samples) if float(s["rain_rate_mm_per_hour"]) > 12.0 and float(s["cloud_cover"]) > 0.72]
    if not shower:
        raise ValueError("Integrated application trace contains no shower interval")
    if not heavy:
        raise ValueError("Integrated application trace contains no heavy-rain interval")
    if not storm:
        raise ValueError("Integrated application trace contains no thunderstorm cloud/rain interval")
    first_thunderstorm_minute = int(samples[storm[0]]["minute"])
    clearing = find_clearing_dry_period(samples, first_thunderstorm_minute)
    return {
        "schema": "vivarium.integrated-weather-sequence.v1",
        "runtime_mode": "Bevy application; production seed; no weather presets",
        "world_minutes": 1_440,
        "sample_count": len(samples),
        "regimes_seen": sorted(set(regimes)),
        "first_shower_minute": shower[0],
        "first_heavy_rain_minute": heavy[0],
        "first_thunderstorm_minute": first_thunderstorm_minute,
        "fair_after_wet": fair_after_wet,
        "clearing_dry_period": clearing,
        "maximum_cloud_cover": max(float(s["cloud_cover"]) for s in samples),
        "maximum_rain_rate_mm_per_hour": max(float(s["rain_rate_mm_per_hour"]) for s in samples),
        "samples": samples,
    }

def record_integrated_day(log_path: Path, output_path: Path) -> dict[str, object]:
    report = validate_integrated_day(parse_samples(log_path))
    lightning_events = parse_lightning_events(log_path)
    thunder_arrivals = parse_thunder_arrivals(log_path)
    validate_lightning_lifecycle(lightning_events, thunder_arrivals)
    report["lightning_event_count"] = len(lightning_events)
    report["lightning_events"] = lightning_events
    report["thunder_arrival_count"] = len(thunder_arrivals)
    report["thunder_arrivals"] = thunder_arrivals
    output_path.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(
        "Verified integrated Bevy weather sequence: "
        f"{report['sample_count']} samples; regimes={report['regimes_seen']}; "
        f"shower={report['first_shower_minute']}m; heavy rain={report['first_heavy_rain_minute']}m; "
        f"thunderstorm={report['first_thunderstorm_minute']}m; lightning_events={report['lightning_event_count']}; thunder_arrivals={report['thunder_arrival_count']}; clearing after wet={report['fair_after_wet']}"
    )
    return report
