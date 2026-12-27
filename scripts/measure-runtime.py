#!/usr/bin/env python3
"""Measure a Linux process using /proc interval deltas, not ps lifetime averages."""
from __future__ import annotations
import argparse
import json
import os
import sys
import time
from datetime import datetime, timezone
from pathlib import Path


def read_process(pid: int) -> tuple[int, int]:
    proc = Path(f"/proc/{pid}")
    stat = (proc / "stat").read_text()
    # comm is parenthesised and may contain whitespace or parentheses.
    fields = stat[stat.rfind(")") + 2 :].split()
    # Remainder starts at field 3 (state); utime/stime are fields 14/15.
    cpu_ticks = int(fields[11]) + int(fields[12])
    status = (proc / "status").read_text()
    rss_kib = next(int(line.split()[1]) for line in status.splitlines() if line.startswith("VmRSS:"))
    return cpu_ticks, rss_kib


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("pid", type=int)
    parser.add_argument("duration", type=float)
    parser.add_argument("interval", type=float)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    if args.duration <= 0 or args.interval <= 0:
        parser.error("duration and interval must be positive")

    ticks_per_second = os.sysconf("SC_CLK_TCK")
    started = time.monotonic()
    wall_started = datetime.now(timezone.utc).isoformat()
    previous_ticks, _ = read_process(args.pid)
    previous_time = started
    samples: list[dict[str, float | int]] = []
    max_rss = 0
    cpu_seconds_total = 0.0

    while time.monotonic() - started < args.duration:
        remaining = args.duration - (time.monotonic() - started)
        time.sleep(min(args.interval, max(0.0, remaining)))
        try:
            current_ticks, rss_kib = read_process(args.pid)
        except (FileNotFoundError, ProcessLookupError):
            raise RuntimeError(f"process {args.pid} exited during observation")
        now = time.monotonic()
        elapsed = now - previous_time
        cpu_seconds = (current_ticks - previous_ticks) / ticks_per_second
        cpu_percent = cpu_seconds / elapsed * 100.0 if elapsed > 0 else 0.0
        samples.append({
            "elapsed_seconds": round(now - started, 3),
            "interval_seconds": round(elapsed, 3),
            "cpu_seconds": round(cpu_seconds, 4),
            "cpu_percent_one_core": round(cpu_percent, 3),
            "rss_kib": rss_kib,
        })
        cpu_seconds_total += cpu_seconds
        max_rss = max(max_rss, rss_kib)
        previous_ticks, previous_time = current_ticks, now

    observed = time.monotonic() - started
    report = {
        "schema": "vivarium.runtime-observation.v1",
        "started_at_utc": wall_started,
        "pid": args.pid,
        "observation_seconds": round(observed, 3),
        "sampling_interval_seconds": args.interval,
        "cpu_accounting": "delta of /proc/<pid>/stat utime+stime; percentage relative to one logical CPU",
        "average_cpu_percent_one_core": round(cpu_seconds_total / observed * 100.0, 3),
        "maximum_rss_kib": max_rss,
        "sample_count": len(samples),
        "samples": samples,
        "environment_note": "CI software Vulkan (Mesa llvmpipe); not representative of target-GPU performance or power.",
    }
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(report, indent=2) + "\n")
    print(
        f"Stable unattended render: {observed:.1f}s; "
        f"interval-delta CPU average={report['average_cpu_percent_one_core']:.2f}% of one logical CPU; "
        f"maximum RSS={max_rss} KiB; samples={len(samples)}; report={args.output}"
    )
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except Exception as exc:
        print(f"Runtime observation failed: {exc}", file=sys.stderr)
        raise SystemExit(1)
