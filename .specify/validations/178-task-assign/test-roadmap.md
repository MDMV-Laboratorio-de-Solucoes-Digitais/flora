# Test Roadmap — 178 task:assign enforcement

Scope: FR-001..FR-003 (specs/178-task-assign/spec.md). Surfaces: HTTP API (DB contracts) + local gates. No UI change; browser capture dispensed (no observable UI change).

## Preconditions

- PostgreSQL 18 disposable DB via FLORA_DATABASE__POSTGRES_URL + DATABASE_URL.
- Worktree `.specify/queue/worktrees/178-task-assign` at PR head.

## Steps

1. Static gates: `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `python3 scripts/ci/check_gate_integrity.py` (expect tasks floor 13, total 132). automatizável: sim.
2. `cargo test -p flora-tests contract::tasks -- --ignored --test-threads=1` — all pass incl. new `db_task_assign_requires_permission` (writer-only 403 on assign-create/reassign; 201 unassigned/self; 200 unassign; assigner succeeds). automatizável: sim.
3. `cargo test -p flora-tests contract::notifications -- --ignored --test-threads=1` — 6/6 (Member fixture with task:assign keeps assignment-notification flows). automatizável: sim.
4. Remote required checks SUCCESS on PR head + independent ACR. automatizável: sim.

## Capture plan

CLI/HTTP-only: terminal output recorded in evidence.md.

## Rollback

Revert the PR merge on dev; no schema migration (role permission lists are data in seed/runtime-created roles — reverting code leaves the added permission string inert).
