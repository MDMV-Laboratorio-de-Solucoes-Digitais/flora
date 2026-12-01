# Idea Intake: rbac e hitl na transação tenant (RLS Fase 0h)

- **Slug**: `136-rls-rbac-hitl`
- **Created**: 2026-12-01
- **Source**: `.specify/memory/STATE.md` / `docs/adr/0005-rls-multi-tenant-fail-closed.md`
- **Type**: improvement

## Idea (as captured)

> Migrar todos os 9 handlers de `flora-api/src/routes/rbac.rs` e `require_hitl_operator` em `flora-api/src/routes/hitl.rs` para `TenantTx` única por requisição (`begin_tenant` + `finish_tenant_tx`).

## Restated

Garantir que todas as leituras e escritas tenant-scoped em `rbac.rs` e a guarda de operador em `hitl.rs` executem dentro de uma transação explícita com `app.current_organization_id` vinculado.

## Origin & Context

- **Raised by**: Orquestração autônoma 80/20 (RLS-01 Fase 0h).
- **Trigger**: Após a migração de `channels`, `workspaces`, `search`, `notifications` e `files`, `rbac.rs` e `hitl.rs` ainda utilizavam `db_pool` diretamente.

## First-Glance Unknowns

- [NEEDS CLARIFICATION: Como preservar precedência HTTP 403/422/404/409 em `add_member` sem segurar conexão durante hashing Argon2id?]
