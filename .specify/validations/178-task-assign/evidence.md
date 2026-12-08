# Evidence — 178 task:assign enforcement

Executed 2026-12-08 in worktree `.specify/queue/worktrees/178-task-assign`
(feature/178-task-assign) against disposable PostgreSQL 18 database
`flora180` at 127.0.0.1:5432 on the final head (created and dropped for this cycle; shared
`flora` DB untouched). Earlier pre-restart run used `flora178`.

| Step | Command / action | Observed | PASS/FAIL | Capture |
|---|---|---|---|---|
| 1 static | `cargo fmt --all -- --check` (via cargo fmt) | clean | PASS | terminal (this file) |
| 1 clippy | `cargo clippy -p flora-api -p flora-tests --all-targets -- -D warnings` | exit 0 | PASS | terminal |
| 1 oracle | `python3 scripts/ci/check_gate_integrity.py` | PASS, 13 legs / 132 contracts (tasks 13) | PASS | terminal |
| 2 tasks | `cargo test -p flora-tests contract::tasks -- --ignored --test-threads=1` | 13 passed (incl. new `db_task_assign_requires_permission`) | PASS | terminal |
| 3 notifications | `cargo test -p flora-tests contract::notifications -- --ignored --test-threads=1` | 6 passed | PASS | terminal |
| notes regression | `cargo test -p flora-tests contract::notes -- --ignored --test-threads=1` | 3 passed (helper refactor) | PASS | terminal |
| 4 remote (head 82cbeb1) | required checks on PR head | frontend-build/rust-build/db-tests/dependency-review SUCCESS (observed pre-restart) | PASS | PR #697 checks |
| 4b rerun merged head | merge github/dev (dc1f5d405: #689 + reconcile #698) + migration commit; contracts on flora180 | tasks 13/13, notifications 6/6, notes 3/3; oracle PASS 132; clippy 0; fmt OK | PASS | terminal |
| 4c migration backfill proof | inserted builtin Member without task:assign into flora180, applied 20261208000001 twice | 1st: UPDATE 1 -> ["task:write","task:assign","TaskAssign"]; 2nd: UPDATE 0 (idempotent) | PASS | psql terminal |
| 5 remote final | required checks on final head + independent ACR r2 | recorded on the PR | see PR | GitHub URL in STATE.md |

No UI change: browser capture dispensed per test-roadmap (no observable UI
behavior change; enforcement is server-side).

Drain note: PRs #689-#692 (parallel session, active heartbeat) were GREEN
but BEHIND `dev` at cycle start and remain owned by that session —
preserved untouched, not merged or inherited here.
