# Release record — 214 RLS runtime activation

## Changelog
- Optional `FLORA_DATABASE__MIGRATION_URL`: startup migrations run on a dedicated privileged pool (closed after boot), enabling the ADR-0006 step-2 app-pool role (`flora_app`, NOBYPASSRLS) under FORCE RLS (spec 214, FR-001…FR-004).
- Session writes are FORCE-safe: preselection session creation inside a nil-bound `TenantTx`; revocations and the password-change lookup/CAS via new `SECURITY DEFINER` functions (migration `20261213000001`, FR-008…FR-010).
- Startup readiness probe now requires all 11 secdef functions owned by `flora_secdef` for non-bypass pools; default superuser profile unchanged.

## SemVer
Opt-in feature with no default-behavior change → **MINOR** proposed at tag time. No version bump in this PR: the tag act (`v0.39.0` decided in B6, or the bumped successor) remains the SWE's release decision on `main`.

## Rollback
Unset `FLORA_DATABASE__MIGRATION_URL` and restore the superuser `DATABASE_URL` (previous default). The migration is additive (new functions/grants only); reverting the PR leaves the functions harmless in `dev` builds. No data migration to undo.

## Communication
Operator-facing change is limited to the activation procedure in the `scripts/db/bootstrap_tenant_roles.sql` header and the `AGENTS.md` tenant bullet. Staging/production flips remain SWE-gated (B2); nothing deploys from this record by itself.
