#!/usr/bin/env python3
"""Static Phase A canaries for the path-aware CI design (cycle 198).

Deterministic and local; it does not replace remote CI. Fails when:
- a required job is gated by the `changes` filter (single-line or multiline
  `needs:`) or gains a job-level/step-level `if:`/`continue-on-error` (the only
  allowed job-level `if:` is the PR-only dependency-review job, mirroring the
  gate oracle's narrow allowlist);
- an advisory job loses its path/schedule condition or its `needs: changes`;
- the nightly schedule disappears from either required workflow (a schedule
  surviving only in comments does not count) or a workflow-level `paths:`
  filter appears;
- a rust-cache step saves outside `main` pushes (exact `save-if:` line) or
  loses its per-job shared-key namespace;
- the aggregator DEFER marker disappears from ROADMAP.md.

`--self-test` runs in-memory mutations proving each encoding is detected.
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
    "rust.yml": ("rust-gate",),
    "ci.yml": ("ci-gate",),
}
# 227 (B3): workers keep full canary validation even after becoming
# non-required aggregator inputs; REQUIRED_BY_FILE above names only the
# protection contexts.
WORKER_BY_FILE = {
    "rust.yml": ("rust-build", "db-tests", "dependency-review"),
    "ci.yml": ("frontend-build",),
}
ADVISORY_EXPECTED_TOKENS = {
    "supply-chain-vet": ("schedule", "deps", "shared", "unknown"),
    "e2e-browser": ("schedule", "ui", "shared", "unknown"),
}
ALLOWED_REQUIRED_IF = {
    "dependency-review": "if: github.event_name == 'pull_request'",
    "ci-gate": "if: always()",
    "rust-gate": "if: always()",
}
CACHE_KEY_BY_JOB = {
    "rust-build": "flora-rust-build",
    "db-tests": "flora-db-tests",
    "e2e-browser": "flora-e2e-browser",
}
EXPECTED_SAVE_IF = "save-if: ${{ github.ref == 'refs/heads/main' }}"

JOB_RE = re.compile(r"^  ([A-Za-z0-9][A-Za-z0-9_-]*):\s*$")


def is_comment(line: str) -> bool:
    return line.strip().startswith("#")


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


def needs_items(block: list[str]) -> list[str]:
    items: list[str] = []
    index = 0
    while index < len(block):
        line = block[index]
        stripped = line.strip()
        if is_comment(line) or not stripped.startswith("needs:"):
            index += 1
            continue
        rest = stripped.removeprefix("needs:").strip()
        if rest:
            items.extend(re.findall(r"[A-Za-z0-9_-]+", rest))
            index += 1
            continue
        index += 1
        while index < len(block):
            item = block[index].strip()
            if is_comment(block[index]) or not item:
                index += 1
                continue
            if item.startswith("- "):
                normalized = item[2:].split("#", 1)[0].strip().strip("\"'")
                items.append(normalized)
                index += 1
                continue
            break
    return items


def job_if_lines(block: list[str]) -> list[str]:
    return [
        line.strip()
        for line in block
        if not is_comment(line) and re.match(r"^    if:\s", line)
    ]


def has_nightly_schedule(text: str) -> bool:
    lines = [line for line in text.splitlines() if not is_comment(line)]
    for index, line in enumerate(lines):
        if line.strip() == "schedule:":
            for following in lines[index + 1 : index + 4]:
                if following.strip().startswith("- cron:"):
                    return True
    return False


def has_workflow_paths(text: str) -> bool:
    head = text.split("\njobs:", 1)[0]
    return any(
        re.match(r"^\s+paths(?:-ignore)?:(?:\s|$)", line) and not is_comment(line)
        for line in head.splitlines()
    )


def collect(texts: dict[str, str], roadmap: str) -> list[str]:
    failures: list[str] = []
    jobs_by_file = {name: parse_jobs(text) for name, text in texts.items()}

    validated_by_file: dict[str, tuple[str, ...]] = {}
    for source in (REQUIRED_BY_FILE, WORKER_BY_FILE):
        for filename, jobs in source.items():
            validated_by_file[filename] = validated_by_file.get(filename, ()) + jobs

    for filename, required in validated_by_file.items():
        jobs = jobs_by_file.get(filename, {})
        for job in required:
            block = jobs.get(job)
            if block is None:
                failures.append(f"{filename}:{job}: required job missing")
                continue
            if "changes" in needs_items(block):
                failures.append(f"{filename}:{job}: required job gated by changes")
            for if_line in job_if_lines(block):
                if ALLOWED_REQUIRED_IF.get(job) != if_line:
                    failures.append(f"{filename}:{job}: unexpected job-level if: {if_line!r}")
            for line in block:
                if is_comment(line):
                    continue
                indent = len(line) - len(line.lstrip())
                if indent != 4 and re.match(r"^\s+if:\s", line):
                    failures.append(f"{filename}:{job}: unexpected step-level if: {line.strip()!r}")
                if line.strip().startswith("continue-on-error:"):
                    failures.append(f"{filename}:{job}: required job has continue-on-error")
                    break

    # 227 (B3): pin aggregator needs and verdict shell so dropping a worker
    # or neutering the exit logic is caught here (self-test mutations below).
    aggregator_pins = {
        "ci-gate": (
            ["frontend-build"],
            ['"$FRONTEND_BUILD_RESULT" != "success"', '!= "success"', "exit 1"],
        ),
        "rust-gate": (
            ["rust-build", "db-tests", "dependency-review"],
            [
                '"$RUST_BUILD_RESULT" != "success"',
                '"$DB_TESTS_RESULT" != "success"',
                "DEPENDENCY_REVIEW_RESULT",
                "pull_request",
                "success|skipped) ;;",
                "fail=1",
                'exit "$fail"', 
            ],
        ),
    }
    for filename, jobs in jobs_by_file.items():
        for job, (expected_needs, needles) in aggregator_pins.items():
            block = jobs.get(job)
            if block is None:
                continue
            if needs_items(block) != expected_needs:
                failures.append(
                    f"{filename}:{job}: aggregator needs {needs_items(block)} != {expected_needs}"
                )
            joined = "\n".join(block)
            for needle in needles:
                if needle not in joined:
                    failures.append(f"{filename}:{job}: aggregator logic missing {needle!r}")

    rust_jobs = jobs_by_file.get("rust.yml", {})
    for job, tokens in ADVISORY_EXPECTED_TOKENS.items():
        block = rust_jobs.get(job)
        if block is None:
            failures.append(f"rust.yml:{job}: advisory job missing")
            continue
        if "changes" not in needs_items(block):
            failures.append(f"rust.yml:{job}: advisory job lost needs: changes")
        joined = " ".join(job_if_lines(block))
        for token in tokens:
            if token not in joined:
                failures.append(f"rust.yml:{job}: if: missing token {token!r} (got {joined!r})")

    for name, text in texts.items():
        if not has_nightly_schedule(text):
            failures.append(f"{name}: nightly schedule missing or only in comments")
        if has_workflow_paths(text):
            failures.append(f"{name}: workflow-level paths: filter present")

    for job, expected_key in CACHE_KEY_BY_JOB.items():
        block = rust_jobs.get(job)
        if block is None:
            failures.append(f"rust.yml:{job}: job missing for cache check")
            continue
        keys = [
            line.strip().removeprefix("shared-key:").strip()
            for line in block
            if not is_comment(line) and line.strip().startswith("shared-key:")
        ]
        if keys != [expected_key]:
            failures.append(f"rust.yml:{job}: shared-key {keys!r}, expected [{expected_key!r}]")
        saves = [
            line.strip()
            for line in block
            if not is_comment(line) and line.strip().startswith("save-if:")
        ]
        if saves != [EXPECTED_SAVE_IF]:
            failures.append(f"rust.yml:{job}: save-if must be exactly {EXPECTED_SAVE_IF!r}")

    if "198-ci-fase-a" not in roadmap or "DEFER" not in roadmap:
        failures.append("ROADMAP.md: cycle 198 DEFER marker missing")
    return failures


def self_test(texts: dict[str, str], roadmap: str) -> int:
    rust = texts.get("rust.yml", "")
    ci = texts.get("ci.yml", "")
    mutations: list[tuple[str, dict[str, str]]] = []

    def mutated(name: str, new_rust: str) -> None:
        mutations.append((name, {"rust.yml": new_rust, "ci.yml": ci}))

    mutated(
        "multiline needs: changes on rust-build",
        rust.replace(
            "  rust-build:\n    runs-on:",
            "  rust-build:\n    needs:\n      - changes\n    runs-on:",
            1,
        ),
    )
    mutated(
        "continue-on-error expression on db-tests",
        rust.replace("  db-tests:\n", "  db-tests:\n    continue-on-error: ${{ true }}\n", 1),
    )
    mutated(
        "continue-on-error with comment on rust-build",
        rust.replace(
            "  rust-build:\n",
            "  rust-build:\n    continue-on-error: true # temporary\n",
            1,
        ),
    )
    mutated(
        "widened save-if on rust-build",
        rust.replace(
            EXPECTED_SAVE_IF,
            "save-if: ${{ github.ref == 'refs/heads/main' || github.ref == 'refs/heads/dev' }}",
            1,
        ),
    )
    mutated(
        "workflow-level paths filter",
        rust.replace(
            "  pull_request:\n",
            "  pull_request:\n    paths:\n      - '**.rs'\n",
            1,
        ),
    )
    mutated(
        "schedule only in comments",
        rust.replace(
            "  schedule:\n    - cron: '17 3 * * *'",
            "  # schedule: disabled\n  # - cron: '17 3 * * *'",
            1,
        ),
    )
    mutated(
        "step-level if: false in rust-build",
        rust.replace(
            "      - name: Format check\n",
            "      - name: Format check\n        if: false\n",
            1,
        ),
    )
    mutated(
        "workflow paths flow form",
        rust.replace(
            "  pull_request:\n",
            "  pull_request:\n    paths: ['**.rs']\n",
            1,
        ),
    )
    mutated(
        "workflow paths-ignore block",
        rust.replace(
            "  pull_request:\n",
            "  pull_request:\n    paths-ignore:\n      - '**.md'\n",
            1,
        ),
    )
    mutated(
        "multiline needs item with comment on rust-build",
        rust.replace(
            "  rust-build:\n    runs-on:",
            "  rust-build:\n    needs:\n      - changes # gated\n    runs-on:",
            1,
        ),
    )
    mutated(
        "continue-on-error quoted on db-tests",
        rust.replace("  db-tests:\n", '  db-tests:\n    continue-on-error: "true"\n', 1),
    )
    marker = "  supply-chain-vet:\n"
    head, sep, tail = rust.partition(marker)
    mutated(
        "advisory needs removed (supply-chain-vet)",
        head + sep + tail.replace("    needs: changes\n", "", 1),
    )
    mutated(
        "rust-gate needs dropped db-tests (227)",
        rust.replace(
            "needs: [rust-build, db-tests, dependency-review]",
            "needs: [rust-build, dependency-review]",
            1,
        ),
    )
    mutations.append(
        (
            "ci-gate shell neutered to exit 0 (227)",
            {
                "rust.yml": rust,
                "ci.yml": ci.replace(
                    'echo "::error::frontend-build result: $FRONTEND_BUILD_RESULT"\n            exit 1',
                    'echo "::error::frontend-build result: $FRONTEND_BUILD_RESULT"\n            exit 0',
                    1,
                ),
            },
        )
    )
    mutated(
        "rust-gate dependency-review failure accepted (227)",
        rust.replace(
            'case "$DEPENDENCY_REVIEW_RESULT" in\n              success|skipped) ;;',
            'case "$DEPENDENCY_REVIEW_RESULT" in\n              success|skipped|failure) ;;',
            1,
        ),
    )

    failures = 0
    clean = collect(texts, roadmap)
    if clean:
        print("ERR self-test clean tree must pass:")
        for failure in clean:
            print(f"  {failure}")
        failures += 1
    else:
        print("ok  clean tree passes")
    for name, mutated_texts in mutations:
        detected = collect(mutated_texts, roadmap)
        if detected:
            print(f"ok  mutation detected: {name}")
        else:
            print(f"ERR mutation NOT detected: {name}")
            failures += 1
    return 1 if failures else 0


def main() -> int:
    argv = sys.argv[1:]
    if "--self-test" in argv:
        texts = {
            name: (WORKFLOWS / name).read_text()
            for name in ("rust.yml", "ci.yml")
            if (WORKFLOWS / name).is_file()
        }
        roadmap = ROADMAP.read_text() if ROADMAP.is_file() else ""
        return self_test(texts, roadmap)

    failures: list[str] = []
    texts: dict[str, str] = {}
    for name in ("rust.yml", "ci.yml"):
        path = WORKFLOWS / name
        if not path.is_file():
            failures.append(f"{name}: missing workflow")
            continue
        texts[name] = path.read_text()
    roadmap = ROADMAP.read_text() if ROADMAP.is_file() else ""
    if not roadmap:
        failures.append("ROADMAP.md: missing")
    failures.extend(collect(texts, roadmap))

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
