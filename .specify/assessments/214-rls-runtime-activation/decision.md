# Decision — 214 RLS runtime activation

- **Verdict:** go
- **Decided:** 2026-12-13 (autonomous cycle under SWE authorization B2, recorded in the clarify interview of 2026-12-12: staging first with canary, then production)
- **Artifacts reviewed:** intake.md, research.md, define.md, shape.md; `docs/adr/0006-*.md`; `specs/213-secdef-prep/*`; `scripts/db/bootstrap_tenant_roles.sql`; `flora-api/src/main.rs` startup gate.

## Rationale
Spec 213 completed the data-plane prerequisites (secdef lookups rewired and contract-proven under a non-owner role). The only remaining code coupling is startup migrations plus the bypass-only gate — both explicitly named as the step-2 separation in the bootstrap header and ADR-0006. Option A (optional migration URL + readiness probe) is the smallest change that makes the authorized operational flip executable while keeping the default profile byte-compatible.

## Conditions
- Default behavior unchanged: no `MIGRATION_URL` ⇒ migrate via app pool, bypass required (existing fail-closed preserved).
- Non-bypass pool without migration URL ⇒ startup fails with an actionable message (never a half-boot).
- Probe is catalog-only (no tenant data read) and requires exactly the 7 known function names owned by `flora_secdef`.
- Operational flip in staging/production remains an SWE-authorized act (B2); this spec delivers code + local disposable-DB rehearsal evidence only.

## Definition of done
Rehearsal on a disposable PG18: fresh DB boots via superuser pool → bootstrap applied → restart as `flora_app` + migration URL → authenticated flows pass (password login via secdef, select-organization, tasks) → negative case (flora_app without migration URL on fresh DB) fails closed. Gates: fmt/clippy/workspace tests, `check_gate_integrity.py` PASS (floors unchanged), PR tríade.
