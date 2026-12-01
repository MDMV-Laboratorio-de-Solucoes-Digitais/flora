# Concept: Migração final de org, websocket e select_organization para TenantTx

- **Slug**: `138-rls-ws-org`
- **Created**: 2026-12-01
- **Recommended option**: Option B — `PgOrganizationRepository` `*_in_tx` + `TenantTx` em `org.rs`, `websocket.rs` e `select_organization` mantendo operações pré-org/best-effort fora da transação

## Options

### Option A — Adiar fechamento da Fase 0
- **Sketch**: Deixar `org.rs`/`websocket.rs`/`select_organization` em `db_pool`.
- **Appetite**: small
- **Trade-offs**: Mantém dívida de `RLS-01`.
- **Rabbit holes**: Bloqueia encerramento da Fase 0.

### Option B — `PgOrganizationRepository` `*_in_tx` + `TenantTx` em `org.rs`, `websocket.rs` e `select_organization` (Recommended)
- **Sketch**: Adicionar `find_by_id_in_tx` e `create_in_tx` em `PgOrganizationRepository`; tornar `create_org` atômico em `TenantTx(org.id)`; rodar `get_org` e enriquecimento por org em `list_user_orgs` em `TenantTx`; consolidar `validate_channel_ownership` e `handle_send_message` em `TenantTx`; rodar membership + nova sessão em `select_organization` sob `TenantTx(req.organization_id)`.
- **Appetite**: small
- **Trade-offs**: Fecha 100% da Fase 0 sem alterar contratos HTTP nem migrations SQL.
- **Rabbit holes**: Revogar sessão `Uuid::nil()` antes da checagem de membership (evitado mantendo revogação após sucesso da `TenantTx` de membership+criação ou checagem prévia).

## Recommendation

Adotar **Option B**, encerrando `RLS-01` Fase 0 com prova completa nas 9 tabelas tenant + `organizations`.

## Out of Scope (for the recommended option)

- Runtime DDL/policies/`FORCE`, role `flora_app` sem superuser em produção (`ADR-0004`, Tier 4).

## Assumptions to Validate

- `contract::websocket` (`9/9`) e `contract::auth` (`25/25`) permanecem 100% verdes.
