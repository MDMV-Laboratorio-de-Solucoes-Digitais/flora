# Analyze 216 — spec → plan → tasks consistency (read-only gate)

## Coverage
| FR | Plan step | Task | Covered |
|---|---|---|---|
| FR-001 | 1 | T001 | yes |
| FR-002 | 1 | T001 | yes |
| FR-003 | 2 | T002 | yes |
| FR-004 | 4 | T004 | yes |
| FR-005 | 1 (fallback fix) | T001 (same PR if triggered) | yes |

Every FR maps to a task; no orphan scope.

## Order check
Contract (T001) → floors (T002) → evidence run (T003) → docs corrections (T004) → PR (T005). T003 depends on T001 compiled and T002 floors aligned (oracle discovery needs lockstep); the leg run itself works regardless of floor numbers.

## Determinism analysis
- The quota critical section runs inside the handler's `TenantTx`; `pg_advisory_xact_lock` on identical org key text serializes SUM+INSERT across transactions until commit. Scheduling therefore cannot change the outcome: exactly the first committer wins, the rest observe the committed 6 bytes and reject. `hashtext` collisions only widen contention, never narrow exclusivity for the same key.
- Blob staging outside the tx is the one side channel: rejected uploads may transiently stage blobs, so the contract asserts zero `.tmp` leftovers *after* all responses complete (cleanup handlers run before responses return).
- Flakiness vectors: shared temp storage across the 3 internal rounds — rounds use independent orgs/workspaces (fresh seed per round inside the loop), so blob counts are per-round directories.

## Risks
- If the assertion fails, the likely cause is lock scope (e.g. pool-path `create_with_quota` vs `_in_tx` divergence) — FR-005 confines the fix to `create_with_quota_on`.
- Tokio spawn of router clones: existing sequential test already clones `app` per request; applying the same per task is mechanical.

## Verdict
Consistent. Proceed to taskstoissues (R6: `216-T001`… keys) and implementation.
