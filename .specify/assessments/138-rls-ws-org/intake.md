# Idea Intake: Fechamento da Fase 0 de RLS (org, websocket e select_organization em TenantTx)

- **Slug**: `138-rls-ws-org`
- **Created**: 2026-12-01
- **Source**: `docs/adr/0005-rls-multi-tenant-fail-closed.md`, `docs/adr/0006-rollout-rls-sem-required-check-condicional.md`
- **Type**: improvement

## Idea (as captured)

> Migrar as superfícies tenant remanescentes (`org.rs`, `websocket.rs` e `auth.rs::select_organization`) para `TenantTx` (`begin_tenant` + `finish_tenant_tx`) e executar prova PG18 completa nas 9 tabelas tenant diretas + `organizations`.

## Restated

Concluir a Fase 0 do `RLS-01` vinculando `app.current_organization_id` via `TenantTx` nas rotas de organizações, WebSocket e troca de organização, preservando fluxos pré-org (`list_user_orgs` discovery e revogação de sessão `Uuid::nil()`).

## Origin & Context

- **Raised by**: Orquestração autônoma 80/20 (fechamento `RLS-01` Fase 0).
- **Trigger**: Após `129..136`, restam apenas `org.rs`, `websocket.rs` e `auth.rs::select_organization` usando `db_pool` em contexto tenant.

## First-Glance Unknowns

- [NEEDS CLARIFICATION: Em `select_organization`, a sessão anterior tem `organization_id = Uuid::nil()`; como garantir que ela só seja revogada após confirmação de membership na nova organização?]
