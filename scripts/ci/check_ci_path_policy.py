#!/usr/bin/env python3
"""Valida que a politica de caminhos do CI esta versionada e espelhada no workflow.

O gate e determinístico e local: ele nao substitui o CI remoto. Falha quando:
- o conjunto `shared` de ``ci-path-policy.json`` diverge do filtro `shared` de
  ``.github/workflows/rust.yml``;
- um job advisory deixa de considerar `shared` e `unknown`;
- um check required ganha `if:` ou `continue-on-error` (ja coberto pelo oraculo
  de gate, repetido aqui como defesa em profundidade);
- um workflow que gera required check usa `paths:` no trigger.
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
POLICY = ROOT / "scripts" / "ci" / "ci-path-policy.json"
RUST = ROOT / ".github" / "workflows" / "rust.yml"
CI = ROOT / ".github" / "workflows" / "ci.yml"
ADVISORY = ("supply-chain-vet", "e2e-browser")
REQUIRED = ("frontend-build", "rust-build", "db-tests", "dependency-review")


def parse_yaml_jobs(text: str) -> dict[str, list[str]]:
    """Extrai blocos de jobs por indentacao, sem dependencias externas."""
    jobs: dict[str, list[str]] = {}
    current: str | None = None
    for line in text.splitlines():
        match = re.match(r"^  ([A-Za-z0-9_-]+):\s*$", line)
        if match:
            current = match.group(1)
            jobs[current] = []
            continue
        if current is not None:
            jobs[current].append(line)
    return jobs


def parse_filter_block(text: str, name: str) -> list[str]:
    """Le as entradas `- '...'` de um filtro nomeado dentro de `filters: |`."""
    lines = text.splitlines()
    start = None
    for index, line in enumerate(lines):
        if re.match(rf"^            {re.escape(name)}:\s*$", line):
            start = index + 1
            break
    if start is None:
        return []
    result: list[str] = []
    for line in lines[start:]:
        if re.match(r"^            [A-Za-z0-9_-]+:\s*$", line):
            break
        match = re.match(r"^              - '([^']+)'$", line)
        if match:
            result.append(match.group(1))
    return result


def main() -> int:
    failures: list[str] = []
    checks: list[str] = []

    policy = json.loads(POLICY.read_text(encoding="utf-8"))
    if policy.get("version") != 2:
        failures.append("ci-path-policy: unsupported version (expected 2)")
    else:
        checks.append("policy version 2")

    rust_text = RUST.read_text(encoding="utf-8")
    ci_text = CI.read_text(encoding="utf-8")

    quantifier = policy.get("predicate_quantifier")
    expected_line = "predicate-quantifier: 'some-with-excludes'"
    if quantifier != "some-with-excludes" or expected_line not in rust_text:
        failures.append(
            "unknown exclusions require predicate-quantifier 'some-with-excludes' "
            f"(policy={quantifier!r}, workflow_has_line={expected_line in rust_text})"
        )
    else:
        checks.append("predicate-quantifier some-with-excludes present")

    shared_policy = policy.get("shared", [])
    shared_workflow = parse_filter_block(rust_text, "shared")
    if shared_policy != shared_workflow:
        failures.append(
            "shared set drift: policy=%r workflow=%r" % (shared_policy, shared_workflow)
        )
    else:
        checks.append("shared set mirrored in rust.yml (%d paths)" % len(shared_policy))

    docs_policy = policy.get("docs", [])
    docs_workflow = parse_filter_block(rust_text, "docs")
    if docs_policy != docs_workflow:
        failures.append(
            "docs set drift: policy=%r workflow=%r" % (docs_policy, docs_workflow)
        )
    else:
        checks.append("docs set mirrored in rust.yml (%d paths)" % len(docs_policy))

    unknown = parse_filter_block(rust_text, "unknown")
    if not unknown or unknown[0] != "**":
        failures.append("unknown filter must start with '**' (fail-open to full)")
    else:
        checks.append("unknown fallback present (%d patterns)" % len(unknown))

    missing_exclusions: list[str] = []
    for name in ("ui", "deps", "shared", "docs"):
        for pattern in parse_filter_block(rust_text, name):
            if f"!{pattern}" not in unknown:
                missing_exclusions.append(f"{name}:{pattern}")
    if missing_exclusions:
        failures.append("unknown does not exclude declared domains: %r" % missing_exclusions)
    else:
        checks.append("unknown excludes all declared domains")

    jobs = parse_yaml_jobs(rust_text)
    jobs.update(parse_yaml_jobs(ci_text))
    for job in ADVISORY:
        block = jobs.get(job, [])
        ifs = [line.strip() for line in block if line.strip().startswith("if:")]
        joined = " ".join(ifs)
        for token in ("shared", "unknown"):
            if token not in joined:
                failures.append(f"{job}: advisory if: must consider '{token}'")
        if not ifs:
            failures.append(f"{job}: missing if: guard")
    if not failures:
        checks.append("advisory jobs consider shared and unknown")

    for job in REQUIRED:
        block = jobs.get(job, [])
        ifs = [line.strip() for line in block if line.strip().startswith("if:")]
        if job == "dependency-review":
            if ifs != ["if: github.event_name == 'pull_request'"]:
                failures.append(f"{job}: documented PR-only if: changed")
        elif ifs:
            failures.append(f"{job}: required check gained if: {ifs!r}")
        if any("continue-on-error: true" in line for line in block):
            failures.append(f"{job}: continue-on-error makes the gate vacuous")
    if not any("required check" in item for item in failures):
        checks.append("required checks unchanged")

    for name, text in (("rust.yml", rust_text), ("ci.yml", ci_text)):
        if re.search(r"^    paths:", text, re.M):
            failures.append(f"{name}: workflow-level paths: leaves required checks pending")
    if not any("paths:" in item for item in failures):
        checks.append("no workflow-level paths: filter")

    if "schedule:" not in rust_text or "schedule:" not in ci_text:
        failures.append("nightly full run missing from ci.yml/rust.yml")
    else:
        checks.append("nightly full run present in both workflows")

    for item in checks:
        print(f"  ok  {item}")
    for item in failures:
        print(f"FAIL  {item}", file=sys.stderr)
    if failures:
        print(f"ci-path-policy: FAIL ({len(failures)} findings)", file=sys.stderr)
        return 1
    print(f"ci-path-policy: PASS ({len(checks)} checks)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
