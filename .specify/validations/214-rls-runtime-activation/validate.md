# Validation — 214 RLS runtime activation

**Approved** (2026-12-13, autonomous cycle under SWE authorization B2 recorded in the clarify interview).

| FR | Verdict | Evidence |
|---|---|---|
| FR-001 migration_url config + validate | PASS | `config::database::tests` 3/3 (unset ok, empty/blank rejected, set ok) |
| FR-002 dedicated migration pool | PASS | rehearsal step 4 (restart migrates via migration URL, pool closed) |
| FR-003 legacy default preserved | PASS | rehearsal step 1 (superuser boot + auto-migration); workspace suite green |
| FR-004 readiness probe (11/11, fail-closed) | PASS | rehearsal steps 4 (pass) and 8 (fail-closed naming the env) |
| FR-005 no schema/policy/handler behavior change; no new deps | PASS | diff audit: additive migration only; `cargo deny` surface unchanged (no new crates) |
| FR-006 bootstrap header + AGENTS.md procedure | PASS | docs in diff (T004) |
| FR-007 rehearsal on disposable PG18 | PASS | evidence.md steps 1–8 |
| FR-008 session writes under FORCE | PASS | rehearsal steps 5–7; contract `db_secdef_session_writes_without_guc` |
| FR-009 probe=11 + contract floor 10→11 | PASS | oracle PASS at 168; tenant leg 11/11 |
| FR-010 password-change definer path | PASS | rehearsal step 7 (200 + revoke-others); contract CAS assertions |

Gates: fmt OK · clippy `-D warnings` RC 0 · `cargo test --workspace` RC 0 (218 passed) · `check_gate_integrity.py` PASS (15/168) · DB legs auth 34/34 + tenant_isolation 11/11 on disposable PG18.

`[NV]` Remote CI on the PR head and ACR (tríade, collected on the PR); staging/production flip is the SWE's B2 act, not this validation.
