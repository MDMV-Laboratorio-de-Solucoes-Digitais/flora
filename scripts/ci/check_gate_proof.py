#!/usr/bin/env python3
"""Fail-closed verifier for the gate proof consumed before a deploy.

Cycle 181 (T4-181a): a required CI job publishes a commit status
``gate-proof/<tree>/<job>`` only after the whole job succeeded, on the exact
``GITHUB_SHA`` it ran for. A deploy workflow must run this script after a
full checkout and before GHCR login, image build or Coolify webhook.

The script fails when the checked-out HEAD differs from ``--sha``, when the
tree cannot be derived from that SHA, when the combined status for that SHA is
missing/not success for the exact tree context, when the matching check-run is
not ``completed/success`` with ``head_sha == sha``, or when its own step is
placed after login/build/webhook in the versioned workflow.

Stdlib only: no PyYAML, no network client library, no GitHub API in the unit
self-test. Live mode shells out to ``git`` and ``gh`` (already available on the
runner); any API or parse error is a failure, never a pass.

Run from the repo root:
    python3 scripts/ci/check_gate_proof.py --sha "$GITHUB_SHA" \
      --repo "$GITHUB_REPOSITORY" --event "$GITHUB_EVENT_NAME"
    python3 scripts/ci/check_gate_proof.py --self-test
"""
from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WORKFLOWS = ROOT / ".github" / "workflows"

# Contexts installed as required on dev/main (check_gate_integrity.py REQUIRED).
REQUIRED_JOBS = ("frontend-build", "rust-build", "db-tests", "dependency-review")
# Versioned contract: dependency-review has `if: github.event_name == 'pull_request'`
# in rust.yml, so it cannot publish a proof on push/manual runs.
PR_ONLY_JOBS = frozenset({"dependency-review"})
PR_EVENTS = frozenset({"pull_request", "merge_group"})
TREE_RE = re.compile(r"^[0-9a-f]{40,64}$")
SHA_RE = re.compile(r"^[0-9a-f]{40,64}$")
WORKFLOW_REF_RE = re.compile(r"\.github/workflows/([A-Za-z0-9_.-]+\.yml)@")


class ProofError(Exception):
    """A precondition, API call or parse failed; the verifier must fail closed."""


def applicable_jobs(event: str) -> tuple[str, ...]:
    """Jobs whose proof is required for this event (push/manual excludes PR-only)."""
    if event in PR_EVENTS:
        return REQUIRED_JOBS
    return tuple(job for job in REQUIRED_JOBS if job not in PR_ONLY_JOBS)


def _command(argv: list[str]) -> tuple[int, str, str]:
    proc = subprocess.run(argv, cwd=ROOT, capture_output=True, text=True, check=False)
    return proc.returncode, proc.stdout, proc.stderr


def git_rev(arg: str) -> str:
    rc, out, err = _command(["git", "rev-parse", arg])
    if rc != 0:
        raise ProofError(f"git rev-parse {arg} failed: {err.strip() or 'no stderr'}")
    value = out.strip()
    if not SHA_RE.fullmatch(value):
        raise ProofError(f"git rev-parse {arg} returned a non-SHA: {value!r}")
    return value


def gh_object(endpoint: str) -> dict:
    """Read a single GitHub API object; errors are fatal."""
    rc, out, err = _command(["gh", "api", endpoint])
    if rc != 0:
        raise ProofError(f"gh api {endpoint} failed: {err.strip() or 'no stderr'}")
    try:
        payload = json.loads(out)
    except json.JSONDecodeError as exc:
        raise ProofError(f"gh api {endpoint} returned invalid JSON: {exc}") from exc
    if not isinstance(payload, dict):
        raise ProofError(f"gh api {endpoint} did not return an object")
    return payload


def gh_pages(endpoint: str) -> list[dict]:
    """Read all pages of a GitHub API list endpoint; errors are fatal."""
    rc, out, err = _command(["gh", "api", endpoint, "--paginate", "--slurp"])
    if rc != 0:
        raise ProofError(f"gh api {endpoint} failed: {err.strip() or 'no stderr'}")
    try:
        payload = json.loads(out)
    except json.JSONDecodeError as exc:
        raise ProofError(f"gh api {endpoint} returned invalid JSON: {exc}") from exc
    pages = payload if isinstance(payload, list) else [payload]
    items: list[dict] = []
    for page in pages:
        if isinstance(page, list):
            items.extend(item for item in page if isinstance(item, dict))
        elif isinstance(page, dict):
            nested = page.get("check_runs")
            if isinstance(nested, list):
                items.extend(item for item in nested if isinstance(item, dict))
            else:
                items.append(page)
    return items


def evaluate(
    event: str,
    sha: str,
    tree: str,
    statuses: list[dict],
    check_runs: list[dict],
) -> list[str]:
    """Pure decision function; shared by live verification and --self-test."""
    failures: list[str] = []
    latest: dict[str, dict] = {}
    for status in statuses:
        context = status.get("context")
        if not isinstance(context, str):
            continue
        current = latest.get(context)
        if current is None or str(status.get("created_at", "")) >= str(
            current.get("created_at", "")
        ):
            latest[context] = status

    for job in applicable_jobs(event):
        context = f"gate-proof/{tree}/{job}"
        status = latest.get(context)
        if status is None:
            failures.append(f"{job}: missing proof status {context}")
        else:
            if status.get("state") != "success":
                failures.append(f"{job}: proof {context} state={status.get('state')!r} != success")
            # The combined-status endpoint binds these entries to `sha` (checked
            # in main); individual Status objects do not carry a `sha` field.
            target = str(status.get("target_url") or "")
            if "/actions/runs/" not in target:
                failures.append(f"{job}: proof target_url {target!r} does not point at a run")

        job_runs = [run for run in check_runs if run.get("name") == job]
        good = [
            run
            for run in job_runs
            if run.get("head_sha") == sha
            and run.get("conclusion") == "success"
            and run.get("status") == "completed"
        ]
        if not good:
            detail = "no check-run" if not job_runs else (
                "head_sha=" + repr(job_runs[-1].get("head_sha"))
                + " conclusion=" + repr(job_runs[-1].get("conclusion"))
            )
            failures.append(
                f"{job}: no completed/success check-run with head_sha == {sha} ({detail})"
            )
    return failures


def static_failures(text: str) -> list[str]:
    """Ordering/fetch-depth guard for the workflow that invokes this script."""
    failures: list[str] = []
    proof = text.find("check_gate_proof.py")
    if proof < 0:
        failures.append("gate proof verifier line is missing")
    else:
        for name, marker in (
            ("GHCR login", "uses: docker/login-action"),
            ("image build", "uses: docker/build-push-action"),
            ("Coolify webhook", "- name: Trigger Coolify"),
        ):
            index = text.find(marker)
            if index >= 0 and proof > index:
                failures.append(f"gate proof verifier runs after {name}")
    if not re.search(r"uses: actions/checkout@v4\s*\n\s*with:\s*\n\s*fetch-depth: 0", text):
        failures.append("checkout must use fetch-depth: 0 (full history for SHA/tree)")
    return failures


def workflow_file() -> Path | None:
    """Resolve the running deploy workflow from GITHUB_WORKFLOW_REF, if present."""
    ref = os.environ.get("GITHUB_WORKFLOW_REF", "")
    match = WORKFLOW_REF_RE.search(ref)
    if match is None:
        return None
    path = WORKFLOWS / match.group(1)
    return path if path.is_file() else None


def self_test() -> int:
    failures: list[str] = []
    sha = "a" * 40
    tree = "b" * 40

    def status(
        job: str, *, tree_value: str = tree, state: str = "success", target: str | None = None
    ) -> dict:
        return {
            "context": f"gate-proof/{tree_value}/{job}",
            "state": state,
            "target_url": target or "https://github.com/acme/flora/actions/runs/123",
            "created_at": "2026-12-08T18:00:00Z",
        }

    def check_run(job: str, *, head: str = sha, conclusion: str = "success") -> dict:
        return {
            "name": job,
            "head_sha": head,
            "conclusion": conclusion,
            "status": "completed",
        }

    push_statuses = [status(job) for job in ("frontend-build", "rust-build", "db-tests")]
    push_runs = [check_run(job) for job in ("frontend-build", "rust-build", "db-tests")]
    pr_statuses = push_statuses + [status("dependency-review")]
    pr_runs = push_runs + [check_run("dependency-review")]
    cases = {
        "push happy path": ([], "push", push_statuses, push_runs),
        "pull_request happy path": ([], "pull_request", pr_statuses, pr_runs),
        "push excludes PR-only job": ([], "push", push_statuses, push_runs),
    }
    for label, (expected, event, statuses, runs) in cases.items():
        found = evaluate(event, sha, tree, statuses, runs)
        if found != expected:
            failures.append(f"{label}: unexpected findings {found!r}")

    negative = {
        "missing proof": (
            "frontend-build: missing proof",
            [status(j) for j in ("rust-build", "db-tests")],
            push_runs,
        ),
        "failed proof": (
            "frontend-build: proof .* state='failure'",
            [status("frontend-build", state="failure")] + push_statuses[1:],
            push_runs,
        ),
        "divergent tree proof": (
            "frontend-build: missing proof",
            [status("frontend-build", tree_value="c" * 40)] + push_statuses[1:],
            push_runs,
        ),
        "proof without run URL": (
            "frontend-build: proof target_url",
            [status("frontend-build", target="https://example.com/no-run")] + push_statuses[1:],
            push_runs,
        ),
        "check-run other SHA": (
            "rust-build: no completed/success check-run",
            push_statuses,
            [r if r["name"] != "rust-build" else check_run("rust-build", head="d" * 40)
             for r in push_runs],
        ),
        "check-run failed": (
            "db-tests: no completed/success check-run",
            push_statuses,
            [r if r["name"] != "db-tests" else check_run("db-tests", conclusion="failure")
             for r in push_runs],
        ),
        "PR without dependency-review proof": (
            "dependency-review: missing proof",
            pr_statuses[:-1],
            pr_runs,
        ),
    }
    for label, (pattern, statuses, runs) in negative.items():
        found = evaluate("pull_request" if "PR without" in label else "push", sha, tree, statuses, runs)
        if not any(re.search(pattern, line) for line in found):
            failures.append(f"{label}: mutation was not rejected ({found!r})")

    ordered = """      - uses: actions/checkout@v4
        with:
          fetch-depth: 0
      - name: Gate proof
        run: python3 scripts/ci/check_gate_proof.py --sha "$GITHUB_SHA"
      - name: Log in
        uses: docker/login-action@v3
      - name: Build
        uses: docker/build-push-action@v6
      - name: Trigger Coolify
        run: curl
"""
    proof_step = (
        '      - name: Gate proof\n'
        '        run: python3 scripts/ci/check_gate_proof.py --sha "$GITHUB_SHA"\n'
    )
    for label, text, expected in (
        ("valid order", ordered, []),
        ("proof after login", ordered.replace(proof_step, "", 1).replace(
            "        uses: docker/login-action@v3\n",
            "        uses: docker/login-action@v3\n" + proof_step,
            1,
        ), ["gate proof verifier runs after GHCR login"]),
        ("proof removed", ordered.replace("check_gate_proof.py", "echo ok"),
         ["gate proof verifier line is missing"]),
        ("shallow checkout", ordered.replace("fetch-depth: 0", "fetch-depth: 1"),
         ["checkout must use fetch-depth: 0 (full history for SHA/tree)"]),
    ):
        found = static_failures(text)
        if not all(any(item == want for item in found) for want in expected) or (expected and not found):
            failures.append(f"{label}: static guard mismatch {found!r}")

    print("gate-proof-self-test: " + ("PASS" if not failures else "FAIL"))
    for line in failures:
        print(f"  ERR {line}")
    return 1 if failures else 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--sha", default=os.environ.get("GITHUB_SHA", ""), help="commit SHA under verification")
    parser.add_argument("--repo", default=os.environ.get("GITHUB_REPOSITORY", ""), help="owner/repo")
    parser.add_argument("--event", default=os.environ.get("GITHUB_EVENT_NAME", ""), help="GitHub event name")
    parser.add_argument("--self-test", action="store_true", help="run offline decision-function tests")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()

    failures: list[str] = []
    checks: list[str] = []
    try:
        for name, value in (("sha", args.sha), ("repo", args.repo), ("event", args.event)):
            if not value:
                raise ProofError(f"missing --{name} (no GITHUB_* fallback)")
        if not SHA_RE.fullmatch(args.sha):
            raise ProofError(f"invalid SHA {args.sha!r}")
        head = git_rev("HEAD")
        if head != args.sha:
            raise ProofError(f"checked-out HEAD {head} diverges from GITHUB_SHA {args.sha}")
        tree = git_rev(f"{args.sha}^{{tree}}")
        if not TREE_RE.fullmatch(tree):
            raise ProofError(f"invalid tree object {tree!r}")
        checks.append(f"HEAD == GITHUB_SHA == {args.sha}; tree {tree}")

        path = workflow_file()
        if path is None:
            checks.append("workflow ordering checked statically by check_deploy_workflows.py")
        else:
            static = static_failures(path.read_text(encoding="utf-8"))
            if static:
                failures.extend(f"workflow order: {line}" for line in static)
            else:
                checks.append(f"{path.name}: verifier runs before login/build/webhook, full checkout")

        combined = gh_object(f"repos/{args.repo}/commits/{args.sha}/status")
        if combined.get("sha") != args.sha:
            raise ProofError(
                f"combined status for {args.sha} reports sha {combined.get('sha')!r}"
            )
        statuses = [
            item
            for item in combined.get("statuses", [])
            if isinstance(item, dict)
        ]
        runs = gh_pages(f"repos/{args.repo}/commits/{args.sha}/check-runs")
        checks.append(
            f"read {len(statuses)} statuses bound to sha {args.sha} and {len(runs)} check-runs"
        )
        failures.extend(evaluate(args.event, args.sha, tree, statuses, runs))
    except ProofError as exc:
        failures.append(str(exc))

    print("gate-proof: " + ("PASS" if not failures else "FAIL"))
    for line in checks:
        print(f"  ok  {line}")
    for line in failures:
        print(f"  ERR {line}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
