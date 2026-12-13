# Problem — 215 Coolify deploy overload

## Inputs used
- `intake.md` (operator report + NC-1…NC-3)
- `research.md` (claims C1–C7, axes evidence in `sources/`)

## Problem statement (observable, solution-free)
Deploys of Flora saturate the Coolify server: dated operational records show Rust builds of 30–50 minutes executing on that server with a slow deployment queue, while the versioned CI already builds and publishes the same images from GitHub runners on every push — so the host pays compilation work (when its apps rebuild from Git) on top of serving the running applications, and every push to `dev`/`main` fans out to two deploy workflows whose builds queue without cancellation.

## Affected users & stakeholders
- **Operator/SWE** — server saturation during deploy windows; queue delays on every merge.
- **Application users (staging/production)** — runtime contention on the same small host while builds execute.
- **Developers** — deploy wall time and flaky buildx failures surface in every PR cycle's tail.

## Evidence of the problem
- Dated runbook: on-server Rust builds of 30–50 min and a slow deployment queue (2026-12-06); apps configured with Git origins (2026-11-23); `Flora Web` reconfigured to build directly from Git after a GHCR pull `401` (2026-11-20). `[EV dated records]` (research C3)
- Live sample 2026-12-13: ~63 staging deploy workflow runs/day (API+web pairs per push), median wall 9:00/7:32; production ≈8.9/day/workflow. `[EV gh]` (C4)
- No build cache exists anywhere in the Docker path, so wherever a build executes it starts cold. `[EV]` (C5)
- Open: the live Coolify app configuration (pull vs rebuild) is `[NV]` (NC-3); the host's resource signature during deploys is `[NV]` (NC-1/NC-2 remainder).

## Goals
- Compilation work for Flora images executes off the Coolify host (or is proven already to), so deploys stop competing with the running applications for CPU/RAM.
- Deploy wall time and queueing visibly decrease on the same merge cadence.
- The deploy security contract (gate proof before publish, distinct webhooks, env+SHA tags, fail-closed, no queue abortion) is fully preserved.

## Non-Goals
- Replacing Coolify or migrating providers/hosts.
- Weakening any required check, gate-proof step, or fail-closed guard for speed.
- Changing the branch→environment model (`dev`→staging, `main`→production) or the release/tag process.
- Runtime capacity changes unrelated to deploys (app autoscaling, runtime tuning).

## Success metrics
- Zero Dockerfile build executions on the Coolify host per deploy (verified in Coolify deployment logs / app config audit) — or, if already pull-only, a measured explanation of the remaining load with the next bottleneck named.
- Median deploy wall time (GitHub-side) reduced or unchanged with cold builds eliminated via cache where the build remains.
- `check_deploy_workflows.py` and gate-proof validators PASS unchanged in spirit: no required property weakened (diff-audited).

## Cost of inaction
Every merge continues to pay full cold builds (433-crate Rust release + 318-package frontend) potentially on the production host itself, builds queue behind each other (`cancel-in-progress: false`), and the small host's runtime contends with its own deployments — the exact failure mode the Seed VPS profile exists to avoid.

## Constraints
- Constitution/ADR-0003/ADR-0006: required checks are never gated by `if:`/skips; credential/protection changes are SE-gated; deploys from `main` are SWE/E2E-gated acts. Coolify-side configuration changes require the operator — the specify must treat the live-config audit as a first-class step with operator-supplied exports.
- The deploy contract validator (`check_deploy_workflows.py`) pins workflow text; any workflow change must keep it green without weakening its rules.

## "Done" looks like
On the next deploy after the change, the Coolify host only pulls and runs the prebuilt image (no `docker build` in its deployment log), the GitHub-side build reuses cache instead of compiling cold, and an operator-visible before/after measurement (deploy wall time + host load during deploy) is recorded.

## Open questions inherited (unchanged destinations)
- NC-1 host specification/co-residents — `[NV]`, non-load-bearing (separate-builder trigger).
- NC-2 host resource signature — partially `[EV]` via `gh`; CPU/RAM signature `[NV]`, instrument in specify.
- NC-3 live Coolify source/tag/`force` per app — `[NV]`, resolved by the audit-first step of the recommended concept.
