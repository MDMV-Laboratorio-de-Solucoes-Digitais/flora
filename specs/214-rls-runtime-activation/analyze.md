# Analyze 214 — spec → plan → tasks consistency (read-only gate)

## Coverage
| FR | Plan step | Task | Covered |
|---|---|---|---|
| FR-001 | 1 | T001 | yes |
| FR-002 | 2–3 | T002, T003 | yes |
| FR-003 | 3 | T003 | yes |
| FR-004 | 3 | T003 | yes |
| FR-005 | 3 | T003 | yes (no schema/policy/handler edits in plan) |
| FR-006 | 4 | T004 | yes |
| FR-007 | 5 | T005 | yes |

Every FR maps to ≥1 task; every task maps to an FR or to the delivery gate (T006). No orphan scope.

## Order check
Config (T001) → pool helper (T002) → startup (T003) → docs (T004) → ensaio (T005) → gates/PR (T006). Dependencies are acyclic: T003 needs T001+T002 types; T005 needs T003 binary behavior; T006 closes.

## Ambiguities resolved here (no clarification round needed)
- Probe definition: count of the 7 named functions owned by `flora_secdef` in `public` must equal 7 — catalog-only, no tenant data. (A callable-execute probe was rejected: it would need a real lookup argument and could mask wrong-owner grants.)
- `migration_url = Some("")` is a validation error, not "unset" — silent fallback to the app pool for migrations would defeat the separation.
- Migration pool uses the same pool-sizing options as the app pool (startup-only, closed immediately after).

## Risks
- Fresh-install regression if the default path changes — mitigated by FR-003/T003 preserving the legacy branch byte-for-byte in behavior and by the ensaio's superuser first boot.
- Startup ordering: migrations must run before the secdef probe can pass on a fresh DB (functions are created by migration `20261212000001`), hence migrations-then-probe in T003; the no-URL bail happens before any migration attempt.
- `flora_app` without `migration_url` on an already-migrated DB: bail message must name the missing env (not a sqlx permission error) — covered by T003 branch (c).

## Verdict
Consistent. Proceed to taskstoissues (R6: `214-T001`… keys) and implementation.

## Adendo pós-ensaio (2026-12-13)
O ensaio FR-007 (PG descartável, pool `flora_app`) falhou no password-login: `INSERT` de sessão pré-seleção (`organization_id = nil`, fora de `TenantTx`) viola a policy de `sessions` sob FORCE sem GUC. A migration da spec 213 já delimitava esse boundary ("writes … remain blockers for the credential flip"). O adendo FR-008/FR-009 (acima) fecha exatamente esse boundary com o padrão já provado (funções secdef + `TenantTx`), sem tocar policies/handlers. Cobertura: FR-008→T007, FR-009→T008; ordem acíclica (migration antes do contrato; probe por último).

## Adendo 2 pós-reensaio (2026-12-13)
Com FR-008/009 aplicados, o reensaio avançou login/select-org/tasks/refresh e falhou no `change-password` (401): o handler lê `users` por `find_by_id` pool-direto (zero linhas sem GUC sob FORCE) e o CAS seguinte é UPDATE pool-direto idem; o logout (`revoke_by_jti` pool-direto) tem o mesmo defeito silencioso. FR-010/T009 fecha esses três caminhos com o mesmo padrão secdef, sem tocar policies. Restam leituras pool-diretas não-críticas fora dos fluxos ensaiados (ex.: nome de autor no WS via `find_by_id`) — fora do escopo: degradam para fallback, não quebram auth; inventário completo é trabalho futuro pré-flip.
