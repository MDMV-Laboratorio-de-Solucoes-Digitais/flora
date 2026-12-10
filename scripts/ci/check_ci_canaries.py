#!/usr/bin/env python3
"""Static Phase A canaries for the path-aware CI design (cycle 198).

Deterministic and local; it does not replace remote CI. Fails when:
- a required job is gated by the `changes` filter or gains a job-level
  `if:`/`continue-on-error` (the only allowed `if:` is the PR-only
  dependency-review job, mirroring the gate oracle's narrow allowlist);
- an advisory job loses its path/schedule condition;
- the nightly schedule disappears from either required workflow;
- a rust-cache step saves outside `main` pushes or loses its per-job
  shared-key namespace;
- the aggregator DEFER marker disappears from ROADMAP.md.

The single `if: always()` aggregator remains deferred (Tier 4): adopting it
changes branch protection and needs canary proof plus a SWE window.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WORKFLOWS = ROOT / ".github" / "workflows"
ROADMAP = ROOT / "ROADMAP.md"

REQUIRED_BY_FILE = {
    "rust.yml": ("rust-build", "db-tests", "dependency-review"),
    "ci.yml": ("frontend-build",),
}
ADVISORY_EXPECTED_TOKENS = {
    "supply-chain-vet": ("schedule", "deps", "shared", "unknown"),
    "e2e-browser": ("schedule", "ui", "shared", "unknown"),
}
ALLOWED_REQUIRED_IF = {
    "dependency-review": "if: github.event_name == 'pull_request'",
}
CACHE_KEY_BY_JOB = {
    "rust-build": "flora-rust-build",
    "db-tests": "flora-db-tests",
    "e2e-browser": "flora-e2e-browser",
}

JOB_RE = re.compile(r"^  ([A-Za-z0-9][A-Za-z0-9_-]*):\s*$")


def parse_jobs(text: str) -> dict[str, list[str]]:
    jobs: dict[str, list[str]] = {}
    current: str | None = None
    for line in text.splitlines():
        match = JOB_RE.match(line)
        if match:
            current = match.group(1)
            jobs[current] = []
            continue
        if current is not None:
            jobs[current].append(line)
    return jobs


def job_if_lines(block: list[str]) -> list[str]:
    return [line.strip() for line in block if re.match(r"^    if:\s", line)]


def main() -> int:
    failures: list[str] = []
    texts: dict[str, str] = {}
    for name in ("rust.yml", "ci.yml"):
        path = WORKFLOWS / name
        if not path.is_file():
            failures.append(f"{name}: missing workflow")
            continue
        texts[name] = path.read_text()

    jobs_by_file = {name: parse_jobs(text) for name, text in texts.items()}

    for filename, required in REQUIRED_BY_FILE.items():
        jobs = jobs_by_file.get(filename, {})
        for job in required:
            block = jobs.get(job)
            if block is None:
                failures.append(f"{filename}:{job}: required job missing")
                continue
            for line in block:
                stripped = line.strip()
                if stripped.startswith("needs:") and "changes" in stripped:
                    failures.append(f"{filename}:{job}: required job gated by changes")
            for if_line in job_if_lines(block):
                if ALLOWED_REQUIRED_IF.get(job) != if_line:
                    failures.append(f"{filename}:{job}: unexpected job-level if: {if_line!r}")
            if any(line.strip() == "continue-on-error: true" for line in block):
                failures.append(f"{filename}:{job}: required job has continue-on-error")

    rust_jobs = jobs_by_file.get("rust.yml", {})
    for job, tokens in ADVISORY_EXPECTED_TOKENS.items():
        block = rust_jobs.get(job)
        if block is None:
            failures.append(f"rust.yml:{job}: advisory job missing")
            continue
        if_lines = job_if_lines(block)
        joined = " ".join(if_lines)
        for token in tokens:
            if token not in joined:
                failures.append(f"rust.yml:{job}: if: missing token {token!r} (got {joined!r})")

    for name, text in texts.items():
        if "schedule:" not in text or "cron:" not in text:
            failures.append(f"{name}: nightly schedule missing")

    for job, expected_key in CACHE_KEY_BY_JOB.items():
        block = rust_jobs.get(job)
        if block is None:
            failures.append(f"rust.yml:{job}: job missing for cache check")
            continue
        keys = [
            line.strip().removeprefix("shared-key:").strip()
            for line in block
            if line.strip().startswith("shared-key:")
        ]
        if keys != [expected_key]:
            failures.append(
                f"rust.yml:{job}: shared-key {keys!r}, expected [{expected_key!r}]"
            )
        saves = [
            line.strip() for line in block if line.strip().startswith("save-if:")
        ]
        if not saves or any("refs/heads/main" not in line for line in saves):
            failures.append(f"rust.yml:{job}: cache must save only on main pushes")

    if ROADMAP.is_file():
        roadmap = ROADMAP.read_text()
        if "198-ci-fase-a" not in roadmap or "DEFER" not in roadmap:
            failures.append("ROADMAP.md: cycle 198 DEFER marker missing")
    else:
        failures.append("ROADMAP.md: missing")

    if failures:
        for failure in failures:
            print(f"ERR {failure}")
        return 1
    print("ci-canaries: PASS")
    print("  ok  required jobs present, never gated by changes")
    print("  ok  advisory jobs conditional on schedule/domain/shared/unknown")
    print("  ok  nightly schedule present in both workflows")
    print("  ok  rust-cache saves only on main with per-job namespaces")
    print("  ok  aggregator DEFER marker present in ROADMAP.md")
    return 0


if __name__ == "__main__":
    sys.exit(main())
