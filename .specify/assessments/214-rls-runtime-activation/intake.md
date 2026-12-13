# Intake — 214 RLS runtime activation (ADR-0006 step 2, code half)

## Problem
The tenant RLS policies are enabled and FORCEd in the database, but the runtime pool still connects as superuser/`BYPASSRLS`, which always bypasses row security (PostgreSQL docs, Row Security Policies). Effective isolation today is the application-level `WHERE organization_id = ?` filter only. Spec 213 prepared the pre-tenant `SECURITY DEFINER` lookups and explicitly excluded the pool flip from its scope.

## Evidence in tree
- `flora-api/src/main.rs:67-78` — startup fails closed unless the pool role bypasses RLS; doc comment names ADR-0006 step 2 as requiring the secdef lookup separation.
- `scripts/db/bootstrap_tenant_roles.sql:12-16` — header states the pool must remain superuser "until ADR-0006 step 2 separates startup migrations from the app pool"; the secdef section (85–127) is already authoritative and idempotent.
- `specs/213-secdef-prep/spec.md` — non-goal: "Flip de credencial/pool".
- `docs/adr/0006-*.md` decision item 1: promotion is a two-step code change, not a config flip; credential change in production remains SE-authorized (item 3).

## Consumer
The operator executing B2 (authorized by SWE on 2026-12-12: staging first with canary). Without the code half, there is no safe flip: pointing the pool at `flora_app` today fails startup (role check) and would also break startup migrations (no DDL privilege).
