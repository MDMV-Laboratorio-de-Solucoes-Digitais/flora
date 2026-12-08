# Evidence — 177 fine-grained permissions

Executed 2026-12-08 in worktree `.specify/queue/worktrees/177-fine-grained-permissions`
(feature/177-fine-grained-permissions) against disposable PostgreSQL 18
database `flora177` at 127.0.0.1:5432 (created and dropped for this cycle;
shared `flora` DB untouched).

| Step | Command / action | Observed | PASS/FAIL | Capture |
|---|---|---|---|---|
| 1 static | `cargo fmt --all -- --check` | FMT_OK | PASS | terminal (this file) |
| 1 clippy | `cargo clippy -p flora-api -p flora-tests --all-targets -- -D warnings` | exit 0 | PASS | terminal |
| 1 oracle | `python3 scripts/ci/check_gate_integrity.py` | PASS, 13 legs / 131 contracts (tasks 12, notes 3) | PASS | terminal |
| 2 tasks contracts | `cargo test -p flora-tests contract::tasks -- --ignored --test-threads=1` | 12 passed (incl. new `db_viewer_cannot_write_or_delete_tasks`: Viewer 403 on POST/PATCH/DELETE/import, GET 200; Owner `*` unaffected) | PASS | terminal |
| 3 notes contracts | `cargo test -p flora-tests contract::notes -- --ignored --test-threads=1` | 3 passed (incl. new `db_viewer_cannot_write_or_delete_notes`) | PASS | terminal |
| 3b notifications regression | `cargo test -p flora-tests contract::notifications -- --ignored --test-threads=1` (fixture Member ganha `task:write` canônico, espelhando o papel Member de produção; correção pós-ACR C1) | 6 passed | PASS | terminal |
| 5 remote | required checks on PR head + independent ACR | recorded on the PR | see PR | GitHub URL in STATE.md |

No UI surface changes: browser capture dispensed per test-roadmap (no
observable UI behavior change; 403s surface through the existing
`apiErrorMessage` path).

Fixture note: pre-existing notes/tasks contract fixtures used `Role::new`
with empty permissions (semantically "no access"); they now grant the
wildcard `*` to the Owner role, matching production bootstrap semantics.
The new Viewer fixtures use read-only permission lists. The new contracts also prove the Member matrix (write succeeds, delete 403) for both tasks and notes, and that a forbidden import creates no rows.
