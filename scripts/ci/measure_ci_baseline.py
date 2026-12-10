#!/usr/bin/env python3
"""Measure the CI wall-time baseline from completed pull-request runs.

Groups completed PR workflow runs by head SHA and sums their wall-clock
durations (one PR usually triggers both `CI` and `Rust CI`), then reports
the median (p50), mean, and max across unique SHAs. Read-only: it shells out
to `gh run list` and fails closed if `gh` is unavailable or returns nothing.
"""

from __future__ import annotations

import argparse
import json
import statistics
import subprocess
import sys
from collections import defaultdict
from datetime import datetime


def parse_ts(value: str) -> datetime:
    return datetime.fromisoformat(value.replace("Z", "+00:00"))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--limit", type=int, default=50, help="completed PR runs to sample")
    parser.add_argument("--repo", default="MDMV-Laboratorio-de-Solucoes-Digitais/flora")
    args = parser.parse_args()

    cmd = [
        "gh",
        "run",
        "list",
        "--repo",
        args.repo,
        "--event",
        "pull_request",
        "--status",
        "completed",
        "--limit",
        str(args.limit),
        "--json",
        "createdAt,updatedAt,headSha,workflowName",
    ]
    try:
        proc = subprocess.run(cmd, capture_output=True, text=True, timeout=120, check=False)
    except (OSError, subprocess.TimeoutExpired) as error:
        print(f"ERR cannot run gh: {error}", file=sys.stderr)
        return 1
    if proc.returncode != 0:
        print(f"ERR gh run list failed (rc={proc.returncode}): {proc.stderr.strip()}", file=sys.stderr)
        return 1

    try:
        runs = json.loads(proc.stdout)
    except json.JSONDecodeError as error:
        print(f"ERR invalid gh JSON: {error}", file=sys.stderr)
        return 1
    if not runs:
        print("ERR no completed pull-request runs returned", file=sys.stderr)
        return 1

    per_sha: dict[str, float] = defaultdict(float)
    created: list[datetime] = []
    for run in runs:
        try:
            start = parse_ts(run["createdAt"])
            end = parse_ts(run["updatedAt"])
        except (KeyError, ValueError):
            continue
        minutes = (end - start).total_seconds() / 60.0
        per_sha[run.get("headSha", "?")[:9]] += minutes
        created.append(start)

    values = sorted(per_sha.values())
    if not values:
        print("ERR no usable runs", file=sys.stderr)
        return 1
    window = f"{min(created).date().isoformat()}..{max(created).date().isoformat()}"
    print(f"ci-baseline: runs={len(runs)} unique_shas={len(values)} window={window}")
    print(f"  p50_summed_wall_minutes={statistics.median(values):.2f}")
    print(f"  mean_summed_wall_minutes={statistics.fmean(values):.2f}")
    print(f"  max_summed_wall_minutes={values[-1]:.2f}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
