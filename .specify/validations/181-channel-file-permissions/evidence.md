# Evidence — 181 channel/file permissions

Executed 2026-12-08 in worktree `.specify/queue/worktrees/181-channel-file-permissions`
(feature/181-channel-file-permissions) against disposable PostgreSQL 18
database `flora181` at 127.0.0.1:5432 (created and dropped for this cycle;
shared `flora` DB untouched). Branch fast-forwarded to dev@afc2caed7
(post-#701 reconcile) before the final runs; the merge brought only the
182 docs, no conflicts.

| Step | Command / action | Observed | PASS/FAIL | Capture |
|---|---|---|---|---|
| 1 static | `cargo fmt --all -- --check`; `cargo clippy -p flora-api -p flora-tests --all-targets -- -D warnings`; `check_gate_integrity.py`; `check_ci_path_policy.py` | FMT_OK; clippy exit 0; oracle PASS 13 legs/134; path policy PASS (10) | PASS | terminal (this file) |
| 2 messaging | `cargo test -p flora-tests contract::messaging -- --ignored --test-threads=1` | 12 passed (incl. new `db_viewer_cannot_write_channels_or_messages`) | PASS | terminal |
| 3 files | `cargo test -p flora-tests contract::files -- --ignored --test-threads=1` | 9 passed (incl. new `db_viewer_cannot_upload_and_admin_deletes_file`) | PASS | terminal |
| 4 regressions | notifications, search, websocket, dms, tasks, notes modules | notifications 6/6 (after adding `message:write` to its Member fixture — the reply tests post via channels router); search 9/9; websocket 9/9; dms 23/23; tasks 13/13; notes 3/3 | PASS | terminal |
| 5 remote | required checks on PR head + independent ACR | recorded on the PR | see PR | GitHub URL in STATE.md |

No UI change: browser capture dispensed per test-roadmap (no observable UI
behavior change; enforcement is server-side).

Drain note: PR #701 (post-#699 reconcile) was GREEN/CLEAN with an active
owner (independent ACR posted 18:46Z) at cycle start — preserved
untouched; it merged during this cycle and this branch fast-forwarded
onto it. No paths of that session were edited.
