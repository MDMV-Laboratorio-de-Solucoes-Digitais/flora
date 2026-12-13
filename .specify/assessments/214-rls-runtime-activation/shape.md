# Shape — 214 RLS runtime activation

## Design shape
1. `DatabaseConfig.migration_url: Option<String>` (env `FLORA_DATABASE__MIGRATION_URL` via the existing figment `FLORA_` + `__` split; `None` default). Empty string is a validation error, not a silent fallback.
2. `create_pool_for_url(config, url)` in `flora-core/src/database.rs` sharing the existing pool options; `create_pool` delegates with `postgres_url` (no behavior change for existing callers).
3. `main.rs` startup order becomes: build app pool → resolve bypass flag → migrations (migration pool when URL set; app pool when bypass and URL unset; clear bail when neither) → role readiness: bypass ⇒ warn-and-continue (legacy); non-bypass ⇒ probe counts the 7 named `flora_lookup_*` functions owned by `flora_secdef` in `public` and fails closed unless the count is 7.
4. Docs: bootstrap header rewritten as the activation procedure (apply as superuser → set both URLs → restart → canary → rollback = restore superuser URL); AGENTS.md tenant bullet updated to the opt-in reality.

## Data/config surface
- New optional env `FLORA_DATABASE__MIGRATION_URL` (privileged URL; vault-held like the app password, never versioned).
- No schema/migration changes. `cargo deny` surface unchanged (no new deps).

## Risks addressed in design
- Fresh-install regression: default path untouched (probe only runs for non-bypass pools).
- Half-applied bootstrap: probe fails closed instead of serving zero-row auth.
- Migration privilege creep: migration pool is closed after startup; app pool never gets DDL.
