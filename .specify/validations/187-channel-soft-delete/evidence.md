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

## ACR round 1 → fix

Round 1 verdict INCORRECT with H1: `/search` (Postgres FTS) still returned
messages from soft-deleted channels (hard-delete cascade had hidden this).
Fix: messages branch now requires `channel_id IS NULL OR EXISTS(live
channel)` (DM messages preserved). Contract proof in
`db_search_tenant_isolation_and_deleted_excluded` (helper
`assert_soft_deleted_channel_hidden`): hidden while flagged, visible again
after clearing. Same round, messaging contract gained: post/rename on
deleted channel → 404, cross-org restore → 404, `deleted_at` cleared on
restore; stale "cascade" comments corrected. Re-verified locally:
messaging 13/13, search 9/9, dms 24/24, websocket 10/10, clippy 0, oracle
138. Round-2 ACR on the new head closes the triad.
EOF\ncat >> .specify/memory/STATE.md <<'EOF'
- `[EV]` ACR r1 do #723 (H1 busca) corrigida: FTS ignora mensagens de canal soft-deletado (DM preservada), provas em search+messaging; suítes verdes, clippy 0.
EOF\ngit add flora-api/src/routes/search.rs flora-api/src/routes/channels.rs flora-core/src/repositories/channel_repository.rs flora-tests/src/contract/messaging.rs flora-tests/src/contract/search.rs .specify/validations/187-channel-soft-delete/evidence.md .specify/memory/STATE.md && git commit -m "fix(187): busca ignora canais soft-deletados (ACR H1)" 2>&1|tail -1; git push github feature/187-channel-soft-delete 2>&1|tail -1; git rev-parse --short HEAD; git status --short; echo "(clean above)"; rm -rf scripts/ci/__pycache__