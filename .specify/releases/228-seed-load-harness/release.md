# Release — 228 Seed load harness (spec 210)

- Slug: `228-seed-load-harness`
- SemVer (documental): PATCH — tooling de validação, sem mudança de comportamento de runtime; no bump in this PR.
- Changelog:
  - `feat(load)`: versioned k6 harness extracted from the approved 031 design (§5.6 script with C2 corrections — `discardResponseBodies`, no `sleep()` pacing; §7 thresholds A1/A2: p95 < 300 ms, p99 < 1000 ms, failures < 1%). Scenarios run against `/health/ready` and `/api/v1/workspaces` with an org-scoped bearer token from env (no `X-Organization-ID` header — org comes from the verified session).
  - `feat(load)`: fail-closed runner (`run-seed-load.sh`) — requires `ALLOW_LOAD=1`, explicit target, refuses production hosts without `ALLOW_PROD_LOAD=1`, hard caps on rate/duration/VUs, token never printed (sha256 fingerprint only), k6 required on the generator host, JSON results under gitignored `scripts/load/results/`, k6 exit code propagated (99 = threshold violation).
  - `docs(load)`: runbook with preconditions (real 2 vCPU/4 GB target with enforced caps, off-box generator, token minting without echo), labeling rule (`[NV]` for any run outside those conditions) and teardown.
- Rollback: delete `scripts/load/` (nothing at runtime or in CI depends on it).
- Communication: PR body (screenshots N/A — no user surface; harness had no UI to capture, refusal/stub probes are the evidence); STATE/PROGRESSO notes.
