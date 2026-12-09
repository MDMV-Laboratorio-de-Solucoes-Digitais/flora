# Evidence — 186 permission policy

Executed 2026-12-09 in worktree `.specify/queue/worktrees/186-permission-policy`
(refactor/186-permission-policy) against disposable PostgreSQL 18 database
`flora186` (dropped after; shared DB untouched).

| Step | Command / action | Observed | PASS/FAIL | Capture |
|---|---|---|---|---|
| 1 single-source grep | `grep -rn "const.*PERMISSIONS" flora-api/src/routes/` | only aliases remain (`ALL_PERMISSIONS = Permission::ALL`, WS alias to policy slice); all 18 lists defined once in `flora-core/src/models/role.rs::policy` + `Permission::ALL` | PASS | terminal |
| 2 full contract sweep | `cargo test -p flora-tests -- --ignored --test-threads=1` | **138 passed, 0 failed** (406s) — zero expectation changes | PASS | terminal |
| 3 static | fmt --check; clippy --workspace -D warnings; oracle | FMT_OK; clippy 0; oracle PASS 138 (floors unchanged) | PASS | terminal |
| 4 frontend | bun check / lint / Vitest server / build | 0/0; clean; 142 passed; build done | PASS | terminal |
| 5 touched modules re-run | messaging/dms/files/tasks/notes/websocket/rbac contracts | 13/24/9/13/3/10/7 all ok | PASS | terminal |
| 6 remote | required checks on PR head + independent ACR | recorded on the PR | see PR | GitHub URL in STATE.md |

Equivalence argument: slices were copied 1:1 (same elements, same order)
from the per-route constants; the unchanged 138-contract sweep is the
behavioral proof. Frontend board change: assignee select now requires
task:assign|admins, mirroring TASK_ASSIGN_PERMISSIONS exactly.
