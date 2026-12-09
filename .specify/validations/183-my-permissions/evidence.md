# Evidence — 183 my-permissions

Executed 2026-12-09 in worktree `.specify/queue/worktrees/183-my-permissions`
(feature/183-my-permissions) against disposable PostgreSQL 18 database
`flora183` (created and dropped for this cycle; shared `flora` DB untouched).

| Step | Command / action | Observed | PASS/FAIL | Capture |
|---|---|---|---|---|
| 1 static (Rust) | `cargo fmt --all -- --check`; `cargo clippy -p flora-api -p flora-tests --all-targets -- -D warnings`; `check_gate_integrity.py` | FMT_OK; clippy 0; oracle PASS 13 legs/136 (rbac 7) | PASS | terminal |
| 2 contract | `cargo test -p flora-tests contract::rbac -- --ignored --test-threads=1` | 7 passed (incl. new `db_my_role_permissions_canonicalizes_and_isolates`: canonical, wildcard→27, legacy→canonical+drop unknown, no-org:read→200, non-member→403, cross-org isolation) | PASS | terminal |
| 3 frontend static | `bun run check`; `bun run lint` | svelte-check 0/0; prettier+eslint clean | PASS | terminal |
| 3b frontend tests | `bun run test:unit -- --run --project server` | 142 passed (incl. 8 new permissions.spec cases) | PASS | terminal |
| 3c frontend build | `bun run build` | adapter-node build done | PASS | terminal |
| 4 UI behavior | code inspection of gated affordances + unit tests | Viewer: no task create/import, no note save/delete/new, no channel create, composer disabled, no upload/file-delete; Member/Admin unchanged. Visual E2E not re-run this cycle | PASS (unit+inspection) / [NV] visual E2E | terminal |
| 5 remote | required checks on PR head + independent ACR | recorded on the PR | see PR | GitHub URL in STATE.md |

Drain note: promotion PR #703 was CLEAN/GREEN awaiting SWE at cycle
start (re-verified before escalation) — preserved untouched; no other
open PRs existed. Frontend env per `apps/frontend/AGENTS.md`
(`DISABLE_TELEMETRY=1 DO_NOT_TRACK=1`, Bun local/CI).
