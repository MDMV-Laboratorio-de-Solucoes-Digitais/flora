# Decision: Fechamento da Fase 0 de RLS (`org`, `websocket`, `select_organization`)

- **Slug**: `138-rls-ws-org`
- **Decided**: 2026-12-01
- **Verdict**: go
- **Artifacts reviewed**: intake.md | research.md | problem.md | concept.md

## Scorecard

| Criterion | Rating | Justification |
|---|---|---|
| Problem validity | strong | Últimas 3 superfícies tenant fora de `TenantTx`. |
| Evidence strength | strong | Métodos `*_in_tx` já prontos em `channel`/`message`/`role`/`membership`/`session`; contratos `websocket` (9) e `auth` (25). |
| Value vs. inaction | strong | Fecha 100% da Fase 0 do `RLS-01` antes da promoção final `dev -> main`. |
| Feasibility / appetite | strong | Appetite `small`, sem migrations ou mudança de contrato público. |
| Strategic fit | strong | Alinhado a ADR-0005 e ADR-0006. |
| Risk posture | strong | Operações pré-org (`find_by_user_id`, sessão `Uuid::nil()`) e best-effort (Valkey, `users`) isoladas corretamente. |

## Verdict & Rationale

**go** para a Option B, encerrando a Fase 0 de `RLS-01`.

## If needs-clarification

N/A.

## If go — Handoff to `/speckit.specify`

- **Problem**: `org.rs`, `websocket.rs` e `select_organization` fora de `TenantTx`.
- **Chosen approach**: `PgOrganizationRepository::{find_by_id_in_tx, create_in_tx}` + `begin_tenant`/`finish_tenant_tx` em `org.rs`, `websocket.rs` e `select_organization`.
- **In scope / out of scope**: Escopo: `organization_repository.rs`, `org.rs`, `websocket.rs`, `auth.rs`, `contract::{websocket,auth}`; fora de escopo: runtime DDL/policies/`FORCE`.
- **Success metrics**: `websocket` 9/9, `auth` 25/25, gate 93/93, prova PG18 nas 9 tabelas tenant + `organizations`.
