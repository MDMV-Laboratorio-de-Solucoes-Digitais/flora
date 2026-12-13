# Research — 214 RLS runtime activation

## Findings (tree-verified, 2026-12-13)
- Pre-tenant lookups already run through secdef functions owned by `flora_secdef` (`BYPASSRLS`, NOLOGIN), granted EXECUTE to `flora_app`: migration `20261212000001` + bootstrap section; contract `db_secdef_lookups_without_guc` proves no-GUC behavior under a non-owner role (spec 213, in the 167 floors).
- Remaining coupling is only at process startup: (a) `run_migrations(&pool)` runs DDL through the app pool; (b) `ensure_runtime_role_bypasses_rls` rejects any non-bypass pool role.
- `DatabaseConfig` has 8 figment sections; `database` holds `postgres_url` (+ legacy `DATABASE_URL` default). A sibling optional field fits the existing pattern (`sqlite_path: Option<String>`).

## Options considered
- **A. Optional `migration_url` (chosen):** when `FLORA_DATABASE__MIGRATION_URL` is set, migrations run on a dedicated pool built from it and then close; the app pool may then be `flora_app`. Startup accepts a non-bypass pool only after probing that all 7 `flora_lookup_*` functions exist owned by `flora_secdef` in `public`. Default (unset) behavior is byte-for-byte today's: migrate via app pool, bypass required.
- **B. Skip migrations when pool is `flora_app`:** rejected — breaks fresh-install auto-migration (Seed VPS test: API must boot a new database unaided under the default superuser profile; a skipped-migration boot would serve against an empty schema).
- **C. `SET ROLE flora_owner` from the app pool:** rejected — `flora_owner` is NOLOGIN and not a member-granted role of `flora_app`; runtime DDL from the app pool also violates the least-privilege split documented in the bootstrap header.

## Sources
- PostgreSQL docs, Row Security Policies: superusers/`BYPASSRLS` always bypass; FORCE subjects owners; security-definer functions can access data unavailable to the caller. https://www.postgresql.org/docs/current/ddl-rowsecurity.html
- ADR-0004/0005/0006 (role separation, RLS fail-closed, two-step promotion), spec 213 artifacts in tree.
