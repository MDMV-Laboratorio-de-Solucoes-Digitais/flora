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
| 4 UI behavior | code inspection of gated affordances + unit tests + ACR r1 fixes | Viewer: no task create panel/import/status/assignee/delete, no note new/save/delete, no channel create, composer AND thread-reply composer gated, no upload, file delete only own/moderator; admin fallbacks mirror backend lists. Visual E2E not re-run this cycle (advisory e2e-browser failed on PR head at the Carol Viewer DM heading — surface untouched by this diff; rerun pending) | PASS (unit+inspection) / [NV] [NV] visual E2E | terminal |
| 4b ACR r1 fixes | H1 thread composer; M board status; M admin fallbacks; M owner file delete (owner_id exposed + per-file rule); contract set-equality + genuine cross-org (401 at extractor); normalize doc | rbac 7/7 on flora183b; frontend check/lint/142 tests green | PASS | terminal |
| 5 remote | required checks on PR head + independent ACR | #709: 4 required SUCCESS (CLEAN) on final heads; ACR r1 INCORRECT (H1+M4) fixed, r2 CORRECT; advisory `e2e-browser` PASS on final head (9m0s) after identity-cache + bucket-drain fix | PASS | https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/pull/709 |
| 6 live post-merge | push runs on dev@0ca4ef488 | api 48224926546 + web 48224926458 both `gate-proof: PASS` (10/11 attempts) and `completed/success` | PASS | https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/actions/runs/48224926546 |

Drain note: promotion PR #703 was CLEAN/GREEN awaiting SWE at cycle
start (re-verified before escalation) — preserved untouched; no other
open PRs existed. Frontend env per `apps/frontend/AGENTS.md`
(`DISABLE_TELEMETRY=1 DO_NOT_TRACK=1`, Bun local/CI).
