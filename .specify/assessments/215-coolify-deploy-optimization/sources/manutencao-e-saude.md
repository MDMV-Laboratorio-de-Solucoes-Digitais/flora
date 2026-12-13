# 215 — Manutenção e saúde: live deploy history (Coolify workflows)

- **Scope:** evidence only — what the live GitHub Actions history shows for the
  four Coolify deploy workflows: how often they run, how long they take, and
  what fails. No decision, recommendation, or score.
- **Legend:** `[NV]` = not obtained in this axis. Every count/duration below
  is derived from the JSON outputs of the commands in "Provenance", aggregated
  locally with `python3`. Duration = `updatedAt − createdAt` per run (includes
  any queue/wait time; not a job-execution-only measurement).

## Provenance (commands + dates)

Working directory: `/home/luis/development/MDMV/projetos/flora`.

```bash
date -u +"%Y-%m-%dT%H:%M:%SZ"
# -> 2026-12-13T01:49:44Z
gh workflow list --limit 50
# at 2026-12-13T01:49:50Z, for each id in 428537241 419553504 425539625 428537244:
gh run list -w "<workflow-id>" --limit 50 \
  --json databaseId,createdAt,updatedAt,conclusion,status,event,headBranch,displayTitle,workflowName
# failure inspection, session window 2026-12-13T01:49:44Z-01:50:40Z UTC:
gh run view "<run-id>" \
  --json databaseId,workflowName,conclusion,status,createdAt,updatedAt,event,headBranch,url,jobs
gh run view "<run-id>" --log-failed
```

Workflow identification (`gh workflow list --limit 50`, 2026-12-13T01:49:44Z):

| Workflow | ID in list output | State |
|---|---|---|
| Build & Deploy Flora API — Production (GHCR -> Coolify) | 428537241 | active |
| Build & Deploy Flora API — Staging (GHCR -> Coolify) | 419553504 | active |
| Build & Deploy Flora Web — Production (GHCR -> Coolify) | 425539625 | active |
| Build & Deploy Flora Web — Staging (GHCR -> Coolify) | 428537244 | active |

All numbers in the next three sections come from the four
`gh run list --limit 50` outputs at 2026-12-13T01:49:50Z (50 runs returned per
workflow). Total historical runs beyond the most recent 50 per workflow: `[NV]`
(not queried with a larger limit / pagination).

## Sample summary (50 most recent runs per workflow)

| Workflow | n | success | failure | cancelled | other conclusion | status | event | headBranch |
|---|---:|---:|---:|---:|---:|---|---|---|
| API — Staging (419553504) | 50 | 50 | 0 | 0 | 0 | completed 50 | push 50 | dev 50 |
| Web — Staging (428537244) | 50 | 48 | 2 | 0 | 0 | completed 50 | push 50 | dev 50 |
| API — Production (428537241) | 50 | 48 | 2 | 0 | 0 | completed 50 | push 50 | main 50 |
| Web — Production (425539625) | 50 | 49 | 1 | 0 | 0 | completed 50 | push 50 | main 50 |

Aggregate over the 200 sampled runs (4 × 50): 195 success, 5 failure,
0 cancelled, 0 other conclusions observed; all 200 `status=completed`.
Runs after the 2026-12-13T01:49:50Z query cutoff: `[NV]`.

## How often they run (within the truncated 50-run sample)

Window = newest to oldest `createdAt` in each 50-run sample; "runs/24h of
span" = 50 ÷ (span in days), an arithmetic[^1] rate over that truncated window,
not a total-history rate. Left edge is the `--limit 50` cutoff, not the
workflow start (`[NV]`).

| Workflow | Newest createdAt | Oldest createdAt in sample | Span (first→last created) | Runs/24h of span | Median gap between consecutive createdAt |
|---|---|---|---:|---:|---:|
| API — Staging | 2026-12-13T01:36:08Z | 2026-12-11T11:33:46Z | 38.0 h | 31.5 | 2254 s (0:37:34) |
| Web — Staging | 2026-12-13T01:36:08Z | 2026-12-11T11:33:46Z | 38.0 h | 31.5 | 2254 s (0:37:34) |
| API — Production | 2026-12-12T23:34:43Z | 2026-12-07T08:19:15Z | 135.3 h | 8.9 | 5967 s (1:39:27) |
| Web — Production | 2026-12-12T23:34:43Z | 2026-12-07T08:19:15Z | 135.3 h | 8.9 | 5967 s (1:39:27) |

Runs per UTC date of `createdAt` in each sample (2026-12-13 is partial at the
01:49:50Z query; 2026-12-07 for production and 2026-12-11 for staging are
left-truncated by `--limit 50`):

- API — Staging: 2026-12-11: 22, 2026-12-12: 25, 2026-12-13: 3.
- Web — Staging: 2026-12-11: 22, 2026-12-12: 25, 2026-12-13: 3.
- API — Production: 2026-12-07: 4, 2026-12-08: 6, 2026-12-09: 8,
  2026-12-10: 8, 2026-12-11: 12, 2026-12-12: 12.
- Web — Production: 2026-12-07: 4, 2026-12-08: 6, 2026-12-09: 8,
  2026-12-10: 8, 2026-12-11: 12, 2026-12-12: 12.

Paired triggering evidence (local set comparison of the same JSON outputs):
production API/Web share 49 of 50 `createdAt` timestamps; staging API/Web
share 48 of 50. Whether each pair is one push fanning out to both workflows
was not separately verified: `[NV]` beyond the timestamp overlap.

[^1]: Computed as `50 / (span_hours / 24)` from the timestamps above.

## How long they take (updatedAt − createdAt, seconds)

| Workflow | Subset | n | min | median | mean | max |
|---|---|---:|---:|---:|---:|---:|
| API — Staging | all (= success) | 50 | 381 (6:21) | 540 (9:00) | 601 (10:01) | 988 (16:28) |
| Web — Staging | all | 50 | 331 (5:31) | 452 (7:32) | 518 (8:38) | 909 (15:09) |
| Web — Staging | success only | 48 | 331 (5:31) | 452 (7:32) | 518 (8:38) | 909 (15:09) |
| API — Production | all | 50 | 70 (1:10) | 328 (5:28) | 326 (5:26) | 577 (9:37) |
| API — Production | success only | 48 | 192 (3:12) | 329 (5:29) | 332 (5:32) | 577 (9:37) |
| Web — Production | all | 50 | 68 (1:08) | 250 (4:10) | 242 (4:02) | 464 (7:44) |
| Web — Production | success only | 49 | 93 (1:33) | 252 (4:12) | 246 (4:06) | 464 (7:44) |

Split of duration into queue/wait vs job execution for successful runs:
`[NV]` (job `startedAt` was inspected only for the 5 failure runs below).

## What fails (5 failure runs in the samples)

Failure-step evidence from `gh run view <id> --json ...,jobs` and
`gh run view <id> --log-failed` (session 2026-12-13T01:49:44Z–01:50:40Z UTC).
All 5 failures are in job `build-and-push`, `status=completed`.

| Run ID | Workflow | createdAt → updatedAt (duration) | Failed step (number, window) | Log-failed evidence |
|---|---|---|---|---|
| 48829953033 | API — Production | 2026-12-11T16:52:52Z → 16:54:02Z (70 s) | Gate proof (same SHA/tree) (#3, 16:53:18Z–16:53:57Z) | `gate-proof: FAIL`; ERR lines report missing proof status and latest check-run `conclusion='failure'` for frontend-build, `status='in_progress'` for rust-build and db-tests at that moment |
| 48829953205 | Web — Production | 2026-12-11T16:52:52Z → 16:54:00Z (68 s) | Gate proof (same SHA/tree) (#3, 16:53:17Z–16:53:57Z) | Same `gate-proof: FAIL` ERR pattern as run 48829953033 (same createdAt) |
| 48915661269 | API — Production | 2026-12-12T01:52:48Z → 01:57:24Z (276 s, 4:36) | Build and push linux/arm64 image (#6, 01:55:22Z–01:57:21Z) | `##[error]buildx failed with: ERROR: failed to build: unknown blob` |
| 48780321140 | Web — Staging | 2026-12-11T12:13:22Z → 12:24:10Z (648 s, 10:48) | Build and push linux/arm64 image (#6, 12:22:45Z–12:24:05Z) | `##[error]buildx failed with: ERROR: failed to build: unknown blob` |
| 49051954706 | Web — Staging | 2026-12-13T01:36:08Z → 01:42:27Z (379 s, 6:19) | Trigger Coolify staging web deploy (#7, 01:41:52Z–01:42:22Z) | `curl: (28) Operation timed out after 30002 milliseconds with 0 bytes received`; process exit code 28 |

Run URLs (from `gh run view ... url`): `https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/actions/runs/<id>`
for each ID above.

Failed-step tally in the 200-run sample: `Gate proof (same SHA/tree)` 2,
`Build and push linux/arm64 image` 2, `Trigger Coolify staging web deploy` 1;
no other failed steps observed. Root cause of the two `unknown blob` buildx
failures: `[NV]` (log shows the error line only). Whether any of these 5 runs
was later re-run/rerun to success on the same SHA: `[NV]` (not queried).

## Not obtained (`[NV]`)

- Total runs per workflow over full history, workflow creation dates, and any
  runs older than the most recent 50 per workflow.
- Queue/wait vs execution split for successful runs (duration here is
  `createdAt→updatedAt` only).
- Coolify-side deploy outcome after the webhook step (only the GitHub
  workflow conclusion was observed).
- Re-run/rerun status of the 5 failure runs; root cause of `unknown blob`.
- Any run created after the 2026-12-13T01:49:50Z sampling query.
