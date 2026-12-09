#!/usr/bin/env python3
"""Fail-closed verifier for the gate proof consumed before a deploy.

Cycle 181 (T4-181a): a required CI job publishes a commit status
``gate-proof/<tree>/<job>`` only after the whole job succeeded, on the exact
``GITHUB_SHA`` it ran for. A deploy workflow must run this script after a
full checkout and before GHCR login, image build or Coolify webhook.

On a deploy event (``push``/``workflow_dispatch`` with a token in the
environment — ``GITHUB_TOKEN`` or ``GH_TOKEN``) the verifier waits up to
``--wait-seconds`` (default 1800) for the proofs, polling every 15 s with
bounded exponential backoff. The token is inherited by ``gh`` from the
environment and is never printed. Without a token, on a PR event, or in
``--self-test``, waiting is zero and behaviour is immediate/deterministic.

A proof is accepted only when the status is the latest decision for its
context on that SHA, the latest check-run for the job has ``head_sha == sha``
and ``conclusion == success``, and a later ``failure`` for the same SHA/context
is absent. The ``target_url`` carries the publishing run id; it is checked
against the repository and the check-run's run URL when both are available.
Legacy proofs without a numeric run id are never silently marked validated:
the verifier emits an explicit ``[NV]`` note instead (documented policy).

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
import time
from collections.abc import Callable
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WORKFLOWS = ROOT / ".github" / "workflows"

# Contexts installed as required on dev/main (check_gate_integrity.py REQUIRED).
REQUIRED_JOBS = ("frontend-build", "rust-build", "db-tests", "dependency-review")
# Versioned contract: dependency-review has `if: github.event_name == 'pull_request'`
# in rust.yml, so it cannot publish a proof on push/manual runs.
PR_ONLY_JOBS = frozenset({"dependency-review"})
PR_EVENTS = frozenset({"pull_request", "merge_group"})
DEPLOY_EVENTS = frozenset({"push", "workflow_dispatch"})
TREE_RE = re.compile(r"^[0-9a-f]{40,64}$")
SHA_RE = re.compile(r"^[0-9a-f]{40,64}$")
WORKFLOW_REF_RE = re.compile(r"\.github/workflows/([A-Za-z0-9_.-]+\.yml)@")
JOB_RE = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
RUN_URL_RE = re.compile(r"/(?:actions/)?runs/(\d+)")

DEFAULT_WAIT_SECONDS = 1800
POLL_INTERVAL_SECONDS = 15.0
POLL_BACKOFF = 1.5
MAX_POLL_INTERVAL_SECONDS = 30.0
BAD_STATES = frozenset({"failure", "error"})
# Pending = the proof cannot exist yet: no proof status at all, no completed
# check-run, or the latest check-run is still undecided (in_progress/queued/
# pending with no failure conclusion). A completed failure is NEVER pending.
PENDING_MARKERS = (
    "missing proof status",
    "no completed/success check-run",
    "status='in_progress'",
    "status='queued'",
    "status='pending'",
    "not yet decidable",
)


class ProofError(Exception):
    """A precondition, API call or parse failed; the verifier must fail closed."""


def applicable_jobs(event: str) -> tuple[str, ...]:
    """Jobs whose proof is required for this event (push/manual excludes PR-only)."""
    if event in PR_EVENTS:
        return REQUIRED_JOBS
    return tuple(job for job in REQUIRED_JOBS if job not in PR_ONLY_JOBS)


def has_api_token() -> bool:
    """True when either token variable the deploy workflows export is present."""
    return bool(
        os.environ.get("GITHUB_TOKEN")
        or os.environ.get("GH_TOKEN")
        or os.environ.get("GH_ENTERPRISE_TOKEN")
    )


def default_wait_seconds(event: str) -> int:
    """Deploy events (push/manual) with a token wait; PR/local runs stay immediate.

    182: the default deadline is 1800s — the slowest required proof
    (rust-build/db-tests) takes ~4-5 min of runtime plus queue time, and a
    600s ceiling raced it when runners queued. The workflows export the
    token as ``GH_TOKEN``, so both variable names must count here.
    """
    return DEFAULT_WAIT_SECONDS if event in DEPLOY_EVENTS and has_api_token() else 0


def _tokens() -> list[str]:
    return [
        value
        for value in (
            os.environ.get("GITHUB_TOKEN"),
            os.environ.get("GH_TOKEN"),
            os.environ.get("GH_ENTERPRISE_TOKEN"),
        )
        if value
    ]


def _redact(text: object) -> str:
    """Never echo a credential from a subprocess error into the log."""
    result = str(text)
    for token in _tokens():
        result = result.replace(token, "[REDACTED]")
    return result


def _command(argv: list[str]) -> tuple[int, str, str]:
    proc = subprocess.run(argv, cwd=ROOT, capture_output=True, text=True, check=False)
    return proc.returncode, proc.stdout, proc.stderr


def git_rev(arg: str) -> str:
    rc, out, err = _command(["git", "rev-parse", arg])
    if rc != 0:
        raise ProofError(f"git rev-parse {arg} failed: {_redact(err.strip() or 'no stderr')}")
    value = out.strip()
    if not SHA_RE.fullmatch(value):
        raise ProofError(f"git rev-parse {arg} returned a non-SHA: {value!r}")
    return value


def gh_object(endpoint: str) -> dict:
    """Read a single GitHub API object; errors are fatal."""
    rc, out, err = _command(["gh", "api", endpoint])
    if rc != 0:
        raise ProofError(f"gh api {endpoint} failed: {_redact(err.strip() or 'no stderr')}")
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
        raise ProofError(f"gh api {endpoint} failed: {_redact(err.strip() or 'no stderr')}")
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


def decision_key(item: dict) -> str:
    """Chronological key for statuses and check-runs (newest wins)."""
    return str(
        item.get("created_at")
        or item.get("completed_at")
        or item.get("started_at")
        or item.get("updated_at")
        or ""
    )


def proof_run_id(target: str) -> str | None:
    match = RUN_URL_RE.search(target)
    return match.group(1) if match else None


def check_run_ids(run: dict | None) -> set[str]:
    if run is None:
        return set()
    found: set[str] = set()
    for key in ("html_url", "details_url"):
        match = RUN_URL_RE.search(str(run.get(key) or ""))
        if match:
            found.add(match.group(1))
    return found


def evaluate(
    event: str,
    sha: str,
    tree: str,
    statuses: list[dict],
    check_runs: list[dict],
    *,
    repo: str | None = None,
) -> tuple[list[str], list[str]]:
    """Pure decision function: (failures, notes), shared with --self-test."""
    failures: list[str] = []
    notes: list[str] = []
    latest: dict[str, dict] = {}
    for status in statuses:
        context = status.get("context")
        if not isinstance(context, str):
            continue
        current = latest.get(context)
        if current is None or decision_key(status) >= decision_key(current):
            latest[context] = status

    for job in applicable_jobs(event):
        context = f"gate-proof/{tree}/{job}"
        status = latest.get(context)
        same_sha_runs = [
            run
            for run in check_runs
            if run.get("name") == job and run.get("head_sha") == sha
        ]
        latest_run = (
            max(same_sha_runs, key=lambda run: (decision_key(run), str(run.get("id", ""))))
            if same_sha_runs
            else None
        )

        if status is None:
            failures.append(f"{job}: missing proof status {context}")
        else:
            if status.get("state") != "success":
                failures.append(f"{job}: proof {context} state={status.get('state')!r} != success")
            else:
                later_bad = [
                    item
                    for item in statuses
                    if item.get("context") == context
                    and item.get("state") in BAD_STATES
                    and decision_key(item) >= decision_key(status)
                ]
                if later_bad:
                    failures.append(f"{job}: later failing status for {context} invalidates the proof")

            # The combined-status endpoint binds entries to `sha` (checked in main);
            # individual Status objects do not carry a `sha` field.
            target = str(status.get("target_url") or "")
            if "/actions/runs/" not in target:
                failures.append(f"{job}: proof target_url {target!r} does not point at a run")
            else:
                if repo and f"/{repo.lower()}/actions/runs/" not in target.lower():
                    failures.append(
                        f"{job}: proof target_url {target!r} is not for repository {repo}"
                    )
                published_run = proof_run_id(target)
                # 182b: the proof is bound to the run that published it, which
                # for a merge push is the push run — a later PR-triggered run
                # for the same SHA must not make a valid proof "mismatch".
                # Accept the proof when its run id belongs to ANY completed/
                # success run of this job on this SHA (still fail-closed:
                # the publishing run must be a real successful run).
                expected_runs: set[str] = set()
                for run in same_sha_runs:
                    if run.get("status") == "completed" and run.get("conclusion") == "success":
                        expected_runs |= check_run_ids(run)
                if published_run is None:
                    notes.append(f"{job}: legacy proof has no run id in target_url [NV]")
                elif not expected_runs:
                    notes.append(f"{job}: check-run exposes no run URL; run id not cross-checked [NV]")
                elif published_run not in expected_runs:
                    # 182c: a mismatch can be transient in the same snapshot
                    # the proof was just published — the publishing run's
                    # check-run may not read completed/success yet while a
                    # newer run already does. Such a mismatch is pending
                    # (the poll re-checks); a stable mismatch (publishing
                    # run completed and absent) still fails immediately.
                    if any(
                        run.get("status") != "completed"
                        and published_run in check_run_ids(run)
                        for run in same_sha_runs
                    ) and not any(
                        run.get("status") == "completed"
                        and published_run in check_run_ids(run)
                        for run in same_sha_runs
                    ):
                        failures.append(
                            f"{job}: proof run {published_run} not yet completed/success "
                            f"in check-runs; not yet decidable"
                        )
                    else:
                        failures.append(
                            f"{job}: proof target_url run {published_run} does not match "
                            f"check-run run(s) {sorted(expected_runs)}"
                        )

        if latest_run is None:
            failures.append(
                f"{job}: no completed/success check-run with head_sha == {sha} (no decision yet)"
            )
        elif latest_run.get("status") != "completed" or latest_run.get("conclusion") != "success":
            failures.append(
                f"{job}: latest check-run for head_sha {sha} has "
                f"status={latest_run.get('status')!r} conclusion={latest_run.get('conclusion')!r}; "
                "a later failure invalidates the proof"
            )
        later_failed = [
            run
            for run in same_sha_runs
            if run.get("conclusion") in BAD_STATES
            and latest_run is not None
            and (decision_key(run), str(run.get("id", "")))
            > (decision_key(latest_run), str(latest_run.get("id", "")))
        ]
        if later_failed:
            failures.append(f"{job}: later failed check-run for {context} invalidates the proof")
    return failures, notes


def failing_contexts(event: str, tree: str, failures: list[str]) -> list[str]:
    """Only the gate-proof contexts still failing; no payload, URL or token."""
    return sorted(
        f"gate-proof/{tree}/{job}"
        for job in applicable_jobs(event)
        if any(line.startswith(f"{job}:") for line in failures)
    )


def format_timeout(wait_seconds: int, failures: list[str], event: str, tree: str) -> str:
    contexts = ", ".join(failing_contexts(event, tree, failures)) or "unknown"
    return f"gate proof not available after {wait_seconds}s; missing contexts: {contexts}"


def is_pending(failures: list[str]) -> bool:
    """Only absent/not-yet-decided proofs are worth waiting for.

    182: a still-running check-run line (`status='in_progress'`) is pending
    only while its job has no failure-conclusion line; once any job shows a
    completed failure the whole poll stops immediately (fail fast).

    Structural rule (ACR r2 L1/L2): a check-run line is undecided when its
    status is not `completed` — any non-completed status counts, not just
    the enumerated ones. Terminal non-success conclusions
    (failure/error/timed_out/cancelled/skipped/action_required) veto
    pending for the whole poll, so this can never wait on a decided run.
    """
    if not failures:
        return False
    terminal_lower = " ".join(failures).lower()
    if any(
        f"conclusion='{conclusion}'" in terminal_lower
        for conclusion in ("failure", "error", "timed_out", "cancelled", "skipped", "action_required")
    ):
        return False
    if any("state='failure'" in line or "state='error'" in line for line in failures):
        return False

    def line_is_pending(line: str) -> bool:
        if any(marker in line for marker in PENDING_MARKERS):
            return True
        if "latest check-run" in line and "status='completed'" not in line:
            return True
        return False

    return all(line_is_pending(line) for line in failures)


def poll_for_proof(
    fetch: Callable[[], tuple[list[dict], list[dict]]],
    check: Callable[[list[dict], list[dict]], tuple[list[str], list[str]]],
    wait_seconds: int,
    *,
    sleep: Callable[[float], None] = time.sleep,
    clock: Callable[[], float] = time.monotonic,
    interval: float = POLL_INTERVAL_SECONDS,
) -> tuple[list[str], list[str], int, bool]:
    """Poll at most `wait_seconds`; returns (failures, notes, attempts, timed_out)."""
    deadline = clock() + max(0, wait_seconds)
    attempts = 0
    while True:
        attempts += 1
        statuses, runs = fetch()
        failures, notes = check(statuses, runs)
        if not failures or not is_pending(failures) or clock() >= deadline:
            timed_out = bool(failures) and clock() >= deadline
            return failures, notes, attempts, timed_out
        remaining = max(0.0, deadline - clock())
        sleep(min(interval, remaining))
        interval = min(interval * POLL_BACKOFF, MAX_POLL_INTERVAL_SECONDS)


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


def required_permissions_failures(text: str) -> list[str]:
    """Each required job in rust.yml/ci.yml must be able to publish its proof."""
    lines = text.splitlines()
    starts = [(i, match.group(1)) for i, line in enumerate(lines) if (match := JOB_RE.match(line))]
    blocks: dict[str, list[str]] = {}
    for index, (start, name) in enumerate(starts):
        end = starts[index + 1][0] if index + 1 < len(starts) else len(lines)
        blocks[name] = lines[start:end]
    return [
        f"{job}: missing statuses: write permission"
        for job in REQUIRED_JOBS
        if job in blocks and not any(line.strip() == "statuses: write" for line in blocks[job])
    ]


def workflow_file() -> Path | None:
    """Resolve the running deploy workflow from GITHUB_WORKFLOW_REF, if present."""
    ref = os.environ.get("GITHUB_WORKFLOW_REF", "")
    match = WORKFLOW_REF_RE.search(ref)
    if match is None:
        return None
    path = WORKFLOWS / match.group(1)
    return path if path.is_file() else None


RUST_FIXTURE = """jobs:
  frontend-build:
    permissions:
      contents: read
      statuses: write
  rust-build:
    permissions:
      contents: read
      statuses: write
  db-tests:
    permissions:
      contents: read
      statuses: write
  dependency-review:
    permissions:
      contents: read
      statuses: write
"""


def self_test() -> int:
    failures: list[str] = []
    sha = "a" * 40
    tree = "b" * 40
    t0 = "2026-12-08T18:00:00Z"
    t1 = "2026-12-08T18:01:00Z"

    def status(
        job: str,
        *,
        tree_value: str = tree,
        state: str = "success",
        target: str | None = None,
        created: str = t0,
    ) -> dict:
        return {
            "context": f"gate-proof/{tree_value}/{job}",
            "state": state,
            "target_url": target or f"https://github.com/acme/flora/actions/runs/123",
            "created_at": created,
        }

    def check_run(
        job: str,
        *,
        head: str = sha,
        conclusion: str = "success",
        created: str = t0,
        html_url: str = "https://github.com/acme/flora/actions/runs/123",
        status_value: str = "completed",
    ) -> dict:
        return {
            "name": job,
            "head_sha": head,
            "status": status_value,
            "conclusion": conclusion,
            "created_at": created,
            "html_url": html_url,
            "id": created,
        }

    push_statuses = [status(job) for job in ("frontend-build", "rust-build", "db-tests")]
    push_runs = [check_run(job) for job in ("frontend-build", "rust-build", "db-tests")]
    pr_statuses = push_statuses + [status("dependency-review")]
    pr_runs = push_runs + [check_run("dependency-review")]
    cases = {
        "push happy path": ("push", push_statuses, push_runs, []),
        "pull_request happy path": ("pull_request", pr_statuses, pr_runs, []),
        "push excludes PR-only job": ("push", push_statuses, push_runs, []),
        # 182b (live run 48155718036): the proof was published by the push
        # run, and a later PR-triggered run for the same SHA is the latest
        # check-run. The proof must still validate (its run is a real
        # successful run for this job+SHA).
        "proof from earlier successful run": (
            "push",
            [
                status(
                    "frontend-build",
                    target="https://github.com/acme/flora/actions/runs/123",
                )
            ]
            + push_statuses[1:],
            [
                check_run(
                    "frontend-build",
                    html_url="https://github.com/acme/flora/actions/runs/123/job/1",
                ),
                check_run(
                    "frontend-build",
                    created=t1,
                    html_url="https://github.com/acme/flora/actions/runs/999/job/2",
                ),
            ]
            + push_runs[1:],
            [],
        ),
    }
    for label, (event, statuses, runs, expected) in cases.items():
        found, notes = evaluate(event, sha, tree, statuses, runs, repo="acme/flora")
        if found != expected:
            failures.append(f"{label}: unexpected findings {found!r}")
        if notes:
            failures.append(f"{label}: unexpected notes {notes!r}")

    negative = {
        "missing proof": (
            "push", "frontend-build: missing proof",
            [status(job) for job in ("rust-build", "db-tests")], push_runs,
        ),
        "failed proof": (
            "push", "frontend-build: proof .* state='failure'",
            [status("frontend-build", state="failure")] + push_statuses[1:], push_runs,
        ),
        "divergent tree proof": (
            "push", "frontend-build: missing proof",
            [status("frontend-build", tree_value="c" * 40)] + push_statuses[1:], push_runs,
        ),
        "proof without run URL": (
            "push", "frontend-build: proof target_url",
            [status("frontend-build", target="https://example.com/no-run")] + push_statuses[1:],
            push_runs,
        ),
        "wrong repository in target_url": (
            "push", "frontend-build: proof target_url .* is not for repository",
            [status("frontend-build", target="https://github.com/acme/other/actions/runs/123")]
            + push_statuses[1:], push_runs,
        ),
        "target_url run id from another run": (
            "push", "frontend-build: proof target_url run 999 does not match",
            [status("frontend-build", target="https://github.com/acme/flora/actions/runs/999")]
            + push_statuses[1:], push_runs,
        ),
        # 182b (ACR L1): a proof bound to an earlier FAILED run must stay
        # rejected even when a later different run succeeded — deleting the
        # conclusion filter in the widened set would flip this to PASS.
        "proof bound to earlier failed run": (
            "push", "frontend-build: proof target_url run 123 does not match",
            [status("frontend-build")] + push_statuses[1:],
            [
                check_run(
                    "frontend-build", conclusion="failure",
                    html_url="https://github.com/acme/flora/actions/runs/123/job/1",
                ),
                check_run(
                    "frontend-build", created=t1,
                    html_url="https://github.com/acme/flora/actions/runs/999/job/2",
                ),
            ]
            + push_runs[1:],
        ),
        "later failed status on same context": (
            "push", "frontend-build: (later failing status|proof .* state='failure')",
            push_statuses + [status("frontend-build", state="failure", created=t1)], push_runs,
        ),
        "check-run other SHA": (
            "push", "rust-build: no completed/success check-run",
            push_statuses,
            [r if r["name"] != "rust-build" else check_run("rust-build", head="d" * 40)
             for r in push_runs],
        ),
        "check-run failed": (
            "push", "rust-build: latest check-run .* conclusion='failure'",
            push_statuses,
            [r if r["name"] != "rust-build" else check_run("rust-build", conclusion="failure")
             for r in push_runs],
        ),
        "later failed check-run on same SHA": (
            "push", "frontend-build: latest check-run .* conclusion='failure'",
            push_statuses,
            push_runs + [check_run("frontend-build", conclusion="failure", created=t1)],
        ),
        "PR without dependency-review proof": (
            "pull_request", "dependency-review: missing proof", pr_statuses[:-1], pr_runs,
        ),
    }
    for label, (event, pattern, statuses, runs) in negative.items():
        found, notes = evaluate(event, sha, tree, statuses, runs, repo="acme/flora")
        if not any(re.search(pattern, line) for line in found):
            failures.append(f"{label}: mutation was not rejected ({found!r})")

    legacy_statuses = [status("frontend-build", target="https://github.com/acme/flora/actions/runs/old")]
    legacy_found, legacy_notes = evaluate(
        "push", sha, tree, legacy_statuses + push_statuses[1:], push_runs, repo="acme/flora"
    )
    if legacy_found or not any("[NV]" in note for note in legacy_notes):
        failures.append(f"legacy proof: expected explicit [NV] note ({legacy_found!r}, {legacy_notes!r})")

    class Clock:
        def __init__(self) -> None:
            self.now = 0.0
            self.sleeps: list[float] = []

        def __call__(self) -> float:
            return self.now

        def sleep(self, seconds: float) -> None:
            self.sleeps.append(seconds)
            self.now += seconds

    def sequence(values: list[tuple[list[dict], list[dict]]]):
        calls = 0

        def fetch() -> tuple[list[dict], list[dict]]:
            nonlocal calls
            value = values[min(calls, len(values) - 1)]
            calls += 1
            return value

        return fetch

    missing = ([status(job) for job in ("rust-build", "db-tests")], push_runs)
    complete = (push_statuses, push_runs)
    check = lambda s, r: evaluate("push", sha, tree, s, r, repo="acme/flora")

    late_clock = Clock()
    late_failures, _, late_attempts, late_timeout = poll_for_proof(
        sequence([missing, complete]), check, 1800,
        sleep=late_clock.sleep, clock=late_clock,
    )
    if late_failures or late_timeout or late_attempts != 2 or late_clock.sleeps != [15.0]:
        failures.append(
            f"proof appearing after short wait should PASS ({late_failures!r}, "
            f"attempts={late_attempts}, sleeps={late_clock.sleeps!r}, timeout={late_timeout})"
        )

    # 182 regression (runs 48132530086/48135249548/48148900448, 2026-12-08):
    # the live shape is "proof missing + latest check-run in_progress" for
    # the still-running jobs. The poll must keep waiting for that shape
    # (previously is_pending was false and it exited after 1 attempt).
    running_runs = [
        check_run("frontend-build"),
        check_run("rust-build", status_value="in_progress", conclusion=None),
        check_run("db-tests", status_value="in_progress", conclusion=None),
    ]
    running_statuses = [status("frontend-build")]
    running_failures, _ = evaluate("push", sha, tree, running_statuses, running_runs, repo="acme/flora")
    if not is_pending(running_failures):
        failures.append(
            f"in-progress shape must be pending (regression 182): {running_failures!r}"
        )
    live_clock = Clock()
    live_failures, _, live_attempts, live_timeout = poll_for_proof(
        sequence([(running_statuses, running_runs), complete]), check, 1800,
        sleep=live_clock.sleep, clock=live_clock,
    )
    if live_failures or live_timeout or live_attempts != 2:
        failures.append(
            f"in-progress proofs must PASS after landing ({live_failures!r}, "
            f"attempts={live_attempts}, timeout={live_timeout})"
        )

    # 182c (live run 48199829221): the proof was just published, but its own
    # run's check-run snapshot still reads in_progress while a newer
    # PR-triggered run already completed. The mismatch is transient: the
    # poll must wait (pending), then PASS once the snapshot settles.
    transient_runs = [
        check_run(
            "frontend-build", status_value="in_progress", conclusion=None,
            html_url="https://github.com/acme/flora/actions/runs/123/job/1",
        ),
        check_run(
            "frontend-build", created=t1,
            html_url="https://github.com/acme/flora/actions/runs/999/job/2",
        ),
    ] + push_runs[1:]
    transient_failures, _ = evaluate(
        "push", sha, tree, push_statuses, transient_runs, repo="acme/flora"
    )
    if not is_pending(transient_failures):
        failures.append(
            f"transient proof-run mismatch must be pending (182c): {transient_failures!r}"
        )
    transient_clock = Clock()
    transient_done, _, transient_attempts, transient_timeout = poll_for_proof(
        sequence([(push_statuses, transient_runs), complete]), check, 1800,
        sleep=transient_clock.sleep, clock=transient_clock,
    )
    if transient_done or transient_timeout or transient_attempts != 2:
        failures.append(
            f"transient mismatch must PASS once settled ({transient_done!r}, "
            f"attempts={transient_attempts}, timeout={transient_timeout})"
        )

    # Fail fast: a completed failure anywhere stops the poll immediately.
    failed_runs = [
        check_run("frontend-build"),
        check_run("rust-build", conclusion="failure"),
        check_run("db-tests", status_value="in_progress", conclusion=None),
    ]
    fast_clock = Clock()
    fast_failures, _, fast_attempts, fast_timeout = poll_for_proof(
        sequence([([status("frontend-build")], failed_runs)]), check, 1800,
        sleep=fast_clock.sleep, clock=fast_clock,
    )
    if not fast_failures or fast_timeout or fast_attempts != 1:
        failures.append(
            f"completed failure must stop the poll immediately ({fast_failures!r}, "
            f"attempts={fast_attempts}, timeout={fast_timeout})"
        )
    if is_pending(fast_failures):
        failures.append("completed failure must never be classified pending")

    old_token = os.environ.get("GITHUB_TOKEN")
    old_gh_token = os.environ.get("GH_TOKEN")
    os.environ.pop("GH_TOKEN", None)
    os.environ["GITHUB_TOKEN"] = "SUPER_SECRET_TEST_TOKEN"
    try:
        never_clock = Clock()
        never_failures, _, never_attempts, never_timeout = poll_for_proof(
            sequence([missing]), check, 45,
            sleep=never_clock.sleep, clock=never_clock,
        )
        message = format_timeout(45, never_failures, "push", tree)
        expected_context = f"gate-proof/{tree}/frontend-build"
        if not never_failures or not never_timeout or never_attempts != 4:
            failures.append(
                f"proof that never appears should FAIL at the deadline "
                f"({never_failures!r}, attempts={never_attempts}, timeout={never_timeout})"
            )
        if expected_context not in message or "SUPER_SECRET_TEST_TOKEN" in message:
            failures.append(f"timeout message leaked data or omitted context: {message!r}")
        if _redact("gh failed: SUPER_SECRET_TEST_TOKEN") != "gh failed: [REDACTED]":
            failures.append("token redaction failed")
        if (
            default_wait_seconds("push") != 1800
            or default_wait_seconds("workflow_dispatch") != 1800
            or default_wait_seconds("pull_request") != 0
            or DEFAULT_WAIT_SECONDS != 1800
        ):
            failures.append("default wait policy is wrong when a token is present")
    finally:
        if old_token is None:
            os.environ.pop("GITHUB_TOKEN", None)
        else:
            os.environ["GITHUB_TOKEN"] = old_token
        if old_gh_token is None:
            os.environ.pop("GH_TOKEN", None)
        else:
            os.environ["GH_TOKEN"] = old_gh_token
    if default_wait_seconds("push") != 0:
        failures.append("default wait must be 0 without a token")

    # 182: GH_TOKEN-only must also enable the wait (the deploy workflows
    # export GH_TOKEN, not GITHUB_TOKEN — regression for the dev deploys
    # that failed at 18:37/18:51/20:01Z with a 0s deadline).
    saved_github = os.environ.pop("GITHUB_TOKEN", None)
    saved_gh = os.environ.get("GH_TOKEN")
    os.environ["GH_TOKEN"] = "SUPER_SECRET_TEST_TOKEN"
    try:
        if (
            default_wait_seconds("push") != 1800
            or default_wait_seconds("workflow_dispatch") != 1800
            or not has_api_token()
        ):
            failures.append("GH_TOKEN-only must enable the deploy-event wait")
    finally:
        if saved_github is not None:
            os.environ["GITHUB_TOKEN"] = saved_github
        if saved_gh is None:
            os.environ.pop("GH_TOKEN", None)
        else:
            os.environ["GH_TOKEN"] = saved_gh
    if has_api_token():
        failures.append("token presence check must be false after cleanup")

    if required_permissions_failures(RUST_FIXTURE):
        failures.append("valid required-job permissions fixture was rejected")
    no_statuses = RUST_FIXTURE.replace(
        "  db-tests:\n    permissions:\n      contents: read\n      statuses: write\n",
        "  db-tests:\n    permissions:\n      contents: read\n",
    )
    permission_findings = required_permissions_failures(no_statuses)
    if not any("db-tests: missing statuses: write permission" in line for line in permission_findings):
        failures.append(f"db-tests without statuses: write was not rejected ({permission_findings!r})")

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

    # Live-path regression: the verifier really shells out to git in deploy mode.
    # A missing `import subprocess` made this path raise NameError even while
    # every pure decision test passed (ACR on head 79b068d, 2026-12-08).
    try:
        live_head = git_rev("HEAD")
        live_tree = git_rev("HEAD^{tree}")
        if not SHA_RE.fullmatch(live_head) or not TREE_RE.fullmatch(live_tree):
            failures.append(f"live git path returned invalid objects: {live_head!r} {live_tree!r}")
    except Exception as exc:  # noqa: BLE001 - self-test must surface any crash
        failures.append(f"live git path crashed: {type(exc).__name__}: {exc}")

    print("gate-proof-self-test: " + ("PASS" if not failures else "FAIL"))
    for line in failures:
        print(f"  ERR {line}")
    return 1 if failures else 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--sha", default=os.environ.get("GITHUB_SHA", ""), help="commit SHA under verification")
    parser.add_argument("--repo", default=os.environ.get("GITHUB_REPOSITORY", ""), help="owner/repo")
    parser.add_argument("--event", default=os.environ.get("GITHUB_EVENT_NAME", ""), help="GitHub event name")
    parser.add_argument(
        "--wait-seconds", type=int, default=None,
        help="deadline for proofs (default 1800 on deploy events with a token, else 0)",
    )
    parser.add_argument("--self-test", action="store_true", help="run offline decision-function tests")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    wait_seconds = (
        args.wait_seconds if args.wait_seconds is not None else default_wait_seconds(args.event)
    )

    failures: list[str] = []
    checks: list[str] = []
    notes: list[str] = []
    try:
        for name, value in (("sha", args.sha), ("repo", args.repo), ("event", args.event)):
            if not value:
                raise ProofError(f"missing --{name} (no GITHUB_* fallback)")
        if not SHA_RE.fullmatch(args.sha):
            raise ProofError(f"invalid SHA {args.sha!r}")
        if wait_seconds < 0:
            raise ProofError("--wait-seconds must be >= 0")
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

        from_ci = WORKFLOWS / "rust.yml"
        if from_ci.is_file():
            permission_errors = required_permissions_failures(from_ci.read_text(encoding="utf-8"))
            if permission_errors:
                failures.extend(f"rust.yml permissions: {line}" for line in permission_errors)
            else:
                checks.append("rust.yml: all four required jobs can publish statuses")

        def fetch() -> tuple[list[dict], list[dict]]:
            combined = gh_object(f"repos/{args.repo}/commits/{args.sha}/status")
            if combined.get("sha") != args.sha:
                raise ProofError(
                    f"combined status for {args.sha} reports sha {combined.get('sha')!r}"
                )
            statuses = [
                item for item in combined.get("statuses", []) if isinstance(item, dict)
            ]
            runs = gh_pages(f"repos/{args.repo}/commits/{args.sha}/check-runs")
            return statuses, runs

        def check(statuses: list[dict], runs: list[dict]) -> tuple[list[str], list[str]]:
            return evaluate(args.event, args.sha, tree, statuses, runs, repo=args.repo)

        found, notes, attempts, timed_out = poll_for_proof(fetch, check, wait_seconds)
        checks.append(f"proof poll: {attempts} attempt(s), deadline {wait_seconds}s")
        if timed_out and is_pending(found):
            found = [format_timeout(wait_seconds, found, args.event, tree)]
        failures.extend(found)
    except ProofError as exc:
        failures.append(str(exc))

    print("gate-proof: " + ("PASS" if not failures else "FAIL"))
    for line in checks:
        print(f"  ok  {line}")
    for line in notes:
        print(f"  NV  {line}")
    for line in failures:
        print(f"  ERR {line}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
