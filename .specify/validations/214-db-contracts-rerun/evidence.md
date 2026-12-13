# Evidence — DB contracts re-run (167) on the definitive head

Date: 2026-12-13. Code head under test: `a826f7c34a` (branch adds docs only).
Environment: disposable PostgreSQL 18.7 container (`flora-verify-214-pg`, tmpfs data,
host 127.0.0.1:55432 — 5432 was occupied by an unrelated service, left untouched),
fresh database `flora_verify_214`, Valkey 8 compose (port 6379).
Both `FLORA_DATABASE__POSTGRES_URL` and `DATABASE_URL` pointed at the fresh DB;
`VALKEY_URL=redis://127.0.0.1:6379`. Per-leg sequential execution mirroring CI
`run_leg`: `cargo test -p flora-tests <filter> -- --ignored --test-threads=1`.

| Leg | Filter | Floor | Passed | Failed | rc |
|---|---|---|---|---|---|
| auth | `contract::auth::db_` | 34 | 34 | 0 | 0 |
| messaging | `contract::messaging::db_` | 14 | 14 | 0 | 0 |
| dms | `contract::dms::db_` | 25 | 25 | 0 | 0 |
| websocket | `contract::websocket::db_` | 12 | 12 | 0 | 0 |
| search | `contract::search::db_` | 9 | 9 | 0 | 0 |
| notifications | `contract::notifications::db_` | 6 | 6 | 0 | 0 |
| files | `contract::files::db_` | 9 | 9 | 0 | 0 |
| tasks | `contract::tasks::db::db_` | 14 | 14 | 0 | 0 |
| workspace | `contract::workspace::db::db_` | 5 | 5 | 0 | 0 |
| rbac | `contract::rbac::db::db_` | 7 | 7 | 0 | 0 |
| bootstrap | `contract::bootstrap::tests::db_` | 13 | 13 | 0 | 0 |
| notes | `contract::notes::db::db_` | 3 | 3 | 0 | 0 |
| hitl | `contract::hitl::db::db_` | 3 | 3 | 0 | 0 |
| ratelimit | `contract::ratelimit::db_` | 3 | 3 | 0 | 0 |
| tenant_isolation | `contract::tenant_isolation::db::db_` | 10 | 10 | 0 | 0 |
| **Total** | | **167** | **167** | **0** | |

Result: **PASS** — all 15 legs at exact floor, zero failures. This closes checklist
item (4) of the Seed completion list in `OBJETIVO.md` for the DB-contracts half
(local execution on the definitive head; remote `db-tests` remains the CI authority).
The authenticated-E2E half remains `[NV]` (advisory `e2e-browser` only).

Teardown: disposable PG container removed and the compose Valkey stopped after the run;
no target database was touched.
