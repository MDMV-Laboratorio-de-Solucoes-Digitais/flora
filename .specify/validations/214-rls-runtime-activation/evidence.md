# Evidence — 214 RLS runtime activation (2026-12-13)

Roadmap: `test-roadmap.md` (steps 1–10). Venue: disposable PostgreSQL 18.7 containers
(fresh DBs `flora_rehearse_214` on :55433 and `flora_verify_214` on :55432), local
`flora-api` binary, curl HTTP flows. No staging/production environment touched.

| Step | Observed | Result |
|---|---|---|
| 1–2 superuser boot + bootstrap endpoint | `/health` OK; org+workspace created (uuidv7 ids returned) | PASS |
| 3 bootstrap applied | `flora_app`/`flora_owner` NOBYPASSRLS, `flora_secdef` BYPASSRLS; secdef ownership transferred | PASS |
| 4 restart as `flora_app` + migration URL | `/health` OK (probe 11/11) | PASS |
| 5 password login → organizations → select-org → tasks GET/POST | 200 / 200 / 200 / 201 | PASS |
| 6 refresh rotation | old token 401, new token 200 | PASS |
| 7 change-password revokes others | `POST /auth/change-password` 200 (`revoked_sessions: 2`); other session 401; current stays 200 | PASS |
| 8 negative (flora_app, fresh DB, no migration URL) | startup exits 1 naming `FLORA_DATABASE__MIGRATION_URL is not set` | PASS |
| 9 DB legs | `auth` 34/34 PASS; `tenant_isolation` 11/11 PASS (incl. new `db_secdef_session_writes_without_guc`) | PASS |
| 10 gates | `cargo fmt --check` OK; `cargo clippy --workspace --all-targets -D warnings` RC 0 (after 3 pedantic fixes); `cargo test --workspace` RC 0 (218 passed / 178 ignored); `check_gate_integrity.py` PASS (15 legs / **168**) | PASS |

Findings during rehearsal (both fixed in-spec, FR-008/FR-010): preselection session
insert violated the `sessions` policy without a GUC; change-password read/updated
`users` pool-direct (zero rows under FORCE). Residual known gap, out of scope:
non-auth pool-direct reads such as WS author lookup by id degrade to fallbacks —
full pre-flip inventory is future work (see `converge.md`).

`[NV]` Remote CI on the PR head, staging/production flip (SWE B2), and any production state.
