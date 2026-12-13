# Validation — 215 Coolify pull-only guarantee

**Approved** (2026-12-13, autonomous cycle under assessment 215 `Verdict: go`).

| FR | Verdict | Evidence |
|---|---|---|
| FR-001 audit table in runbook | PASS | table per app (UUIDs from runbook §3) with `[NV]` states + decision rule; operator fill-in is the recorded next step |
| FR-002 registry cache in 4 workflows | PASS | `check_deploy_workflows.py` PASS + self-test PASS; diff limited to two cache lines per workflow |
| FR-003 BuildKit cache mounts | PASS | local builds: cold build executes mounts correctly (binary copied out of mount, present in final image); identical rebuild is layer-CACHED — warm-mount-on-changed-sources remains `[NV]` until CI |
| FR-004 no contract weakening | PASS | validators green; tags/gate-proof/webhook/concurrency lines untouched (diff audit) |
| FR-005 local cache proof | PASS | API 14m48s → 8.5s; web 10m43s → 15s (local x86_64 venue, declared) |
| FR-006 runbook `[NV]` honesty | PASS | audit table explicitly `[NV] — auditoria pendente (NC-3)` |

`[NV]` Remote CI on the PR head and ACR (tríade, collected on the PR); live Coolify configuration and the app-source reconfiguration (operator act); arm64 cache benefit (mechanism proved locally, durations not transferable).
