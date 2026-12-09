# Evidence — 187 channel soft-delete

Executed 2026-12-09 in worktree `.specify/queue/worktrees/187-channel-soft-delete`
(feature/187-channel-soft-delete) against disposable PostgreSQL 18 database
`flora187` created from scratch (migration applied fresh; dropped after).

| Step | Command / action | Observed | PASS/FAIL | Capture |
|---|---|---|---|---|
| 1 static | fmt --check; clippy --workspace -D warnings; oracle | FMT_OK; clippy 0; PASS 138 (floors unchanged — assertions extended in the existing case) | PASS | terminal |
| 2 contracts | `cargo test -p flora-tests contract::messaging -- --ignored --test-threads=1` | 13 passed (soft proof: row+message survive with is_deleted/deleted_at; reads 404; re-delete 404; Viewer restore 403; Member restore 200 + messages readable; live restore 404) | PASS | terminal |
| 3 regressions | dms, websocket, notifications, search, tasks, notes, rbac, files modules | 24/10/6/9/13/3/7/9 all ok | PASS | terminal |
| 4 frontend | (no UI change this cycle — restore is API-only, named follow-up) | n/a | PASS (n/a) | — |
| 5 remote | required checks on PR head + independent ACR | recorded on the PR | see PR | GitHub URL in STATE.md |

Note: one assertion initially assumed a `{messages:[...]}` envelope; the
endpoint returns a bare array — corrected in the test (the behavior was
already correct, proven by the passing round-trip).
