# Bug fix — 182 gate-proof wait window

- `scripts/ci/check_gate_proof.py`: `is_pending` now treats undecided
  check-runs (`in_progress`/`queued`/`pending`) as pending unless any job
  shows a completed failure (fail-fast preserved); `DEFAULT_WAIT_SECONDS`
  600 -> 1800; `DEPLOY_EVENTS = {push, workflow_dispatch}`;
  `has_api_token()` honors `GITHUB_TOKEN`, `GH_TOKEN` **and**
  `GH_ENTERPRISE_TOKEN`; `default_wait_seconds` waits on deploy events
  with any token, PR events stay 0. Self-test: faithful live-shape
  regression (missing proof + in_progress -> poll -> complete PASS),
  fail-fast guard, 1800/`workflow_dispatch` assertions, GH_TOKEN-only
  regression.
- `.github/workflows/docker-*.yml` (all four): canonical verifier line
  pins `--wait-seconds 1800` explicitly, so the deadline no longer depends
  on token-variable detection.
- `scripts/ci/check_deploy_workflows.py`: canonical line/step updated;
  new self-test mutation `wait pin removed` proves the pin is enforced.

- 182b: run-id cross-check widened from latest-run-only to all
  completed/success runs of the job on the SHA (evaluate only; acceptance
  semantics otherwise unchanged).
- 182c: transient mismatch (`not yet decidable`) when the publishing run
  is present but not yet completed/success and has NO completed entry —
  duplicate-entry snapshots with a definitive completed entry fail fast
  (ACR PR #707 L2 hardening).
