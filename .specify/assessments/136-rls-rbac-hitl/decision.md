# Decision: rbac e hitl na transação tenant (RLS Fase 0h)

- **Slug**: `136-rls-rbac-hitl`
- **Decided**: 2026-12-01
- **Verdict**: go
- **Artifacts reviewed**: intake.md | research.md | problem.md | concept.md

## Scorecard

| Criterion | Rating | Justification |
|---|---|---|
| Problem validity | strong | `rbac.rs` (9 handlers) e `hitl.rs` ainda executam fora de `TenantTx`. |
| Evidence strength | strong | Padrão validado nos ciclos 127–134 + contratos `rbac` (6) e `hitl` (3). |
| Value vs. inaction | strong | Fecha Fase 0h do `RLS-01` sem mudanças públicas ou de schema. |
| Feasibility / appetite | strong | Escopo contido (small) em 4 repositórios, 2 rotas e 2 suítes de contrato. |
| Strategic fit | strong | Alinhado a ADR-0005 e ADR-0006. |
| Risk posture | strong | Argon2id e HITL ficam fora da transação; `finish_tenant_tx` garante `reassert`/rollback. |

## Verdict & Rationale

**go** para a Option B, com implementação validada pelas suítes de contrato e prova PG18 descartável.

## If needs-clarification

N/A.

## If go — Handoff to `/speckit.specify`

- **Problem**: `rbac.rs` e `hitl.rs` fora de `TenantTx`.
- **Chosen approach**: Métodos `*_in_tx` + `begin_tenant`/`finish_tenant_tx` mantendo Argon2id e `HitlReceiptAdapter` fora da transação.
- **In scope / out of scope**: `flora-core` repositories, `rbac.rs`, `hitl.rs`, `contract::{rbac,hitl}`; fora de escopo: runtime RLS policies e frontend.
- **Success metrics**: `rbac` 6/6, `hitl` 3/3, gate 93/93, prova PG18 (i)–(vi) PASS.
