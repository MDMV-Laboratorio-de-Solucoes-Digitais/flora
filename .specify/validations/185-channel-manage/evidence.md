# Evidence — 185 channel manage

Executed 2026-12-09 in worktree `.specify/queue/worktrees/185-channel-manage`
(feature/185-channel-manage) against disposable PostgreSQL 18 database
`flora185` (dropped after; shared DB untouched).

| Step | Command / action | Observed | PASS/FAIL | Capture |
|---|---|---|---|---|
| 1 static | fmt --check; clippy (api/core/tests) -D warnings; oracle | FMT_OK; clippy 0; PASS 13 legs/138 (messaging 13) | PASS | terminal |
| 2 contracts | `cargo test -p flora-tests contract::messaging -- --ignored --test-threads=1` | 13 passed (incl. new `db_channel_rename_and_delete_permissions`) | PASS | terminal |
| 3 regressions | dms, notifications, search, websocket, tasks, notes, rbac, files | 24/24, 6/6, 9/9, 10/10, 13/13, 3/3, 7/7, 9/9 | PASS | terminal |
| 4 frontend | bun check / lint / Vitest server / build | 0/0; clean; 142 passed; build done | PASS | terminal |
| 5 remote | required checks on PR head + independent ACR | recorded on the PR | see PR | GitHub URL in STATE.md |

Drain note: promotion #715 was CLEAN/GREEN awaiting SWE at cycle start
(re-verified at close) — preserved untouched; zero dev PRs at opening.
