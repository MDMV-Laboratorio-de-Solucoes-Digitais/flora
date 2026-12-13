# Define — 214 RLS runtime activation

## Problem
ADR-0006 step 2 cannot be executed operationally: the binary refuses to start on a non-bypass pool role and couples startup migrations to the app pool, so there is no supported way to run the runtime as `flora_app` while keeping auto-migration.

## Goal
Make the pool flip a *supported, fail-closed configuration* in code: with `FLORA_DATABASE__MIGRATION_URL` set to a privileged URL and `DATABASE_URL` pointing at `flora_app`, the API (1) migrates via the migration pool, (2) starts only after proving the 7 secdef lookup functions exist owned by `flora_secdef`, and (3) serves tenant traffic under FORCE RLS. Default behavior (superuser pool, no migration URL) is unchanged.

## Scope
Config field + validation; pool construction helper; `main.rs` startup restructure (migrations → role readiness probe); bootstrap header procedure text; AGENTS.md trap update; disposable-PostgreSQL rehearsal evidence (fresh DB → superuser boot/seed → bootstrap → restart as `flora_app` → authenticated flows; negative: `flora_app` without migration URL fails closed on a fresh DB).

## Non-goals
- No credential or environment change in staging/production (SWE executes B2 operations; this spec only makes it *possible and safe*).
- No policy changes; no new secdef functions; no write-path rewiring.
- No change to the default (superuser) profile or to Seed fresh-install behavior.
