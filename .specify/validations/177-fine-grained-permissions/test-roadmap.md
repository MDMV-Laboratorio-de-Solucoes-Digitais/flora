# Test Roadmap — 177 fine-grained permissions (tasks & notes)

Scope: FR-001..FR-005 (specs/177-fine-grained-permissions/spec.md). Surfaces: HTTP API (DB contracts) + local gates. No UI change this cycle; frontend error surfacing already exists (`apiErrorMessage`).

## Preconditions

- PostgreSQL 18 test DB via `FLORA_DATABASE__POSTGRES_URL` + `DATABASE_URL`.
- Worktree `.specify/queue/worktrees/177-fine-grained-permissions` at PR head.

## Steps

1. Static gates: `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `python3 scripts/ci/check_gate_integrity.py` (expect floors tasks 11->12, notes 2->3; total 129->131). automatizável: sim.
2. DB contracts tasks: `cargo test -p flora-tests contract::tasks -- --ignored --test-threads=1` — all pass incl. new `db_viewer_cannot_write_tasks` (Viewer 403 on create/update/delete/import; Admin still succeeds). automatizável: sim.
3. DB contracts notes: `cargo test -p flora-tests contract::notes -- --ignored --test-threads=1` — all pass incl. new `db_viewer_cannot_write_notes`. automatizável: sim.
4. Regression spot-check: existing tasks/notes contracts unchanged-green (steps 2-3 cover full modules). automatizável: sim.
5. Remote required checks on PR head: frontend-build, rust-build, db-tests, dependency-review SUCCESS observed live; ACR independent CORRECT. automatizável: sim (babysit).

## Capture plan

CLI/HTTP-only change: terminal output is the capture (recorded in evidence.md); no browser surface to screenshot. Justification per 0.3: no observable UI behavior change.

## Rollback

Revert the PR merge on dev (single feature branch; no schema migration).
