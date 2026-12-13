# Test roadmap — 214 RLS runtime activation

Scope: FR-001…FR-010. Venue: disposable PostgreSQL 18.7 (tmpfs container, fresh DB) + local API binary; headless HTTP via curl. No production/staging environment is touched.

| # | Step | Expected | Automatable |
|---|---|---|---|
| 1 | Boot API on fresh DB with superuser pool | `/health` 200; migrations applied by app pool (legacy path) | yes |
| 2 | `POST /api/v1/bootstrap` (org+admin) | 201-equivalent payload with org/workspace ids | yes |
| 3 | Apply `scripts/db/bootstrap_tenant_roles.sql` as superuser (`-v app_password=...`) | roles `flora_app`/`flora_owner` NOBYPASSRLS, `flora_secdef` BYPASSRLS; 11 secdef functions owned by `flora_secdef` | yes |
| 4 | Restart API with `DATABASE_URL=flora_app` + `FLORA_DATABASE__MIGRATION_URL=<superuser>` | `/health` 200 (probe 11/11 passed) | yes |
| 5 | Password login → organizations → select-organization → tasks GET/POST | 200 / 200 / 200 / 201 (secdef lookups + nil-org session insert) | yes |
| 6 | Refresh rotation | new token works; old token 401 (revoke-by-id secdef) | yes |
| 7 | Second login + select-org, then change-password on first session | 200; other session 401 afterwards; current session stays valid (revoke-others secdef + CAS definer) | yes |
| 8 | Negative: fresh DB, `flora_app` pool, no `MIGRATION_URL` | startup exits nonzero naming the missing env (fail closed) | yes |
| 9 | DB legs `auth` (34) + `tenant_isolation` (11) on the disposable PG | all pass at floors | yes |
| 10 | `cargo fmt/clippy -D warnings/test --workspace` + `check_gate_integrity.py` | PASS, floors 15/168 | yes |

Rollback: unset `FLORA_DATABASE__MIGRATION_URL` and point `DATABASE_URL` back at the superuser (pre-214 default); no data migration involved.
