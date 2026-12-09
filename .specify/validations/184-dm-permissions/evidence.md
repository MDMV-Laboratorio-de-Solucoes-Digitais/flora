# Evidence — 184 DM permissions

Executed 2026-12-09 in worktree `.specify/queue/worktrees/184-dm-permissions`
(feature/184-dm-permissions) against disposable PostgreSQL 18 database
`flora184` (created and dropped for this cycle; shared `flora` DB untouched).

| Step | Command / action | Observed | PASS/FAIL | Capture |
|---|---|---|---|---|
| 1 static (Rust) | `cargo fmt --all -- --check`; `cargo clippy -p flora-api -p flora-tests --all-targets -- -D warnings`; `check_gate_integrity.py` | FMT_OK; clippy 0; oracle PASS 13 legs/137 (dms 24) | PASS | terminal |
| 2 contracts | `cargo test -p flora-tests contract::dms -- --ignored --test-threads=1` | 24 passed (incl. new `db_viewer_participant_cannot_write_dms`: Viewer post 403, reads 200, member edit ok, member delete w/o message:delete 403, non-participant admin 403, message survives) | PASS | terminal |
| 3 regressions | notifications, search, websocket, tasks, notes modules | 6/6, 9/9, 10/10, 13/13, 3/3 | PASS | terminal |
| 4 frontend | `bun run check`; `bun run lint`; Vitest server; `bun run build` | 0/0; clean; 142 passed; build done | PASS | terminal |
| 5 remote (head db604e887) | required checks + ACR r1 | 4 required SUCCESS; ACR INCORRECT (H1 seeded Bob live-delete breaks in seed-flow; M1 author-side edit/attach denials unproven + admin-author unproven; L1/L2/L3) | fixes applied | PR #713 |
| 6 ACR fixes | seed-flow Bob delete -> absent-affordance assertion (Alice's own delete keeps coverage); SQL-seeded author-side edit/attach denials + admin-author edit; function-level guards in sendMessage/saveEdit/confirmDelete; attach picker hidden without post | dms 24/24; frontend check/lint/142 green | PASS | terminal |
| 7 remote final | required checks + ACR r2 incremental + advisory e2e-browser | recorded on the PR | see PR | GitHub URL in STATE.md |

Fixture note: the shared DM seed role now carries the production Member set
(message:read/write/edit, file:read/write); the two pre-existing
author-delete tests act through a deleter-capable role (message:delete),
mirroring how production Members lost own-delete in channels (181).

Drain note: promotion #712 was CLEAN/GREEN awaiting SWE at cycle start
(re-verified at close) — preserved untouched. Lights-out was refused at
preflight earlier this night (recorded in the ledger); this cycle ran attended.
