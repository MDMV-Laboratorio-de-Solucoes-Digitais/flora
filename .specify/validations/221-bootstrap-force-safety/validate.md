# Validation — 221 bootstrap FORCE-safe

**Approved** (2026-12-13, ciclo autônomo sob assessment 221 `Verdict: go`).

| FR | Verdict | Evidence |
|---|---|---|
| FR-001 migration com 3 funções secdef | PASS | ensaio: donos flora_secdef (14 no catálogo); funções executam sob flora_app |
| FR-002 handler via função, 409 preservado | PASS | leg bootstrap 13/13 (cria, rejeita 2ª, concorrência, status) em PG18 |
| FR-003 status via contagem secdef | PASS | ensaio count 0→1; leg status verde |
| FR-004 startup via replace incondicional | PASS | ensaio replace true/false; leg db_startup_password_* verde |
| FR-005 probe 14 + grants 2 superfícies | PASS | catálogo 14×flora_secdef; probe lê 14 no código |
| FR-006 contratos/pisos inalterados | PASS | oráculo 170; leg 13 exato |

`[NV]` Remote CI no head exato do PR e ACR (tríade); o flip em si (ato do SWE, staging primeiro).
