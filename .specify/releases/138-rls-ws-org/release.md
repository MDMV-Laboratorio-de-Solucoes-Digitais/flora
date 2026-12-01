# Release — 138: Fechamento da Fase 0 de RLS (`org`, `websocket`, `select_organization`)

**Data**: 2026-12-01 · **Status**: proposto (tag e bump de manifests ficam com o SWE)

## SemVer

`0.23.0 → 0.24.0` — MINOR na linha documental de releases (os manifests permanecem em `0.1.0` até o SWE decidir o bump/tag). Encerra 100% da Fase 0 de `RLS-01` sem migrations SQL nem alteração de contratos HTTP públicos.

## Changelog

- `T-001` (`#474`): `PgOrganizationRepository::{find_by_id_in_tx, create_in_tx}` e migração de `org.rs` (`create_org` atômico, `get_org`, enriquecimento em `list_user_orgs`), `websocket.rs` (`validate_channel_ownership`, `persist_ws_message_in_tx`) e `auth.rs::select_organization` para `TenantTx`.
- `T-002` (`#475`): `assert_tenant_guc_bound_and_not_leaked` em `contract::websocket` (`9/9`) e `contract::auth` (`25/25`) + prova PG18 descartável nas 9 tabelas tenant diretas + `organizations`.

## Evidência de aceite

Ver `.specify/validations/138-rls-ws-org/evidence.md` e `validate.md`.

## Rollback

1. Reverter os commits do PR do ciclo `138-rls-ws-org` em `dev` via `git revert` explícito (sem force-push).
