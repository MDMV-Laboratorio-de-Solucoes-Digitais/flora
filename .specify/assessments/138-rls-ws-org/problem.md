# Problem Definition: Superfícies tenant remanescentes fora de TenantTx (`org`, `websocket`, `select_organization`)

- **Slug**: `138-rls-ws-org`
- **Created**: 2026-12-01
- **Inputs used**: intake.md | research.md

## Problem Statement

`org.rs`, `websocket.rs` e `auth.rs::select_organization` ainda executam queries tenant-scoped no `db_pool` fora de `TenantTx`, mantendo aberta a última lacuna da Fase 0 do `RLS-01`.

## Affected Users & Stakeholders

- **Users**: Usuários autenticados criando/listando organizações, enviando mensagens via WebSocket ou trocando de organização.
- **Stakeholders**: SWE e mantenedores de segurança/tenancy.

## Goals

- Migrar `org.rs`, `websocket.rs` e `select_organization` para `TenantTx` (`begin_tenant` + `finish_tenant_tx`) e provar isolamento + `WITH CHECK` + mutação nas 9 tabelas tenant diretas + `organizations` em PG18 descartável.

## Non-Goals

- Ativar policies/`FORCE ROW LEVEL SECURITY` em runtime (`Tier 4`), alterar migrations SQL ou mexer no frontend.

## Success Metrics

- `contract::websocket::db_` (`9/9`), `contract::auth::db_` (`25/25`), `check_gate_integrity.py` (`93 total`) e prova PG18 completa nas 9 tabelas tenant + `organizations` PASS (baseline: 3 rotas remanescentes em `db_pool`).

## Cost of Inaction

- Fase 0 do `RLS-01` permanece incompleta e impede avaliação futura da Fase 4.

## Open Questions

- Nenhuma.
