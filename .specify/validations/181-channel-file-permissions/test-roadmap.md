# Test Roadmap — 181 channel/file permissions

Scope: FR-001..FR-007 (specs/181-channel-file-permissions/spec.md). Surfaces: HTTP API (DB contracts) + local gates. No UI change; browser capture dispensed (no observable UI change).

## Preconditions

- PostgreSQL 18 disposable DB via FLORA_DATABASE__POSTGRES_URL + DATABASE_URL.
- Worktree `.specify/queue/worktrees/181-channel-file-permissions` at PR head (rebased/merged onto latest dev incl. reconcile #701 if merged by then).

## Steps

1. Static gates: `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `python3 scripts/ci/check_gate_integrity.py` (expect messaging 12, files 9, total 134); `check_ci_path_policy.py` PASS. automatizável: sim.
2. `cargo test -p flora-tests contract::messaging -- --ignored --test-threads=1` — all pass incl. new Viewer-denial + admin-moderation contract. automatizável: sim.
3. `cargo test -p flora-tests contract::files -- --ignored --test-threads=1` — all pass incl. new Viewer-upload-denial + admin-delete contract. automatizável: sim.
4. Regression spot-checks: search/websocket/tasks/notifications contract modules still green (shared fixtures). automatizável: sim.
5. Remote required checks SUCCESS on PR head + independent ACR. automatizável: sim.

## Capture plan

CLI/HTTP-only: terminal output recorded in evidence.md.

## Rollback

Revert the PR merge on dev; no schema migration.
