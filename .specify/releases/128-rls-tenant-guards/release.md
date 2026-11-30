# Release — 128: guards BOLA na transação tenant

**Data**: 2026-11-30 · **Status**: proposto (tag e bump de manifests ficam com o SWE)

## SemVer

`0.14.0 → 0.15.0` — MINOR. A behavior change é interna e restrita ao slice de tarefas: os guards BOLA passam a consultar `workspaces`/`memberships` dentro da transação tenant, eliminando o último caminho `state.db_pool` fora do GUC nos handlers migrados. APIs HTTP, DTO e status codes permanecem idênticos.

## Changelog

- `FR-001..FR-004` (equivalentes do incremento 127, spec `.specify/validations/127-rls-tenant-tx/`): `TenantTx` com `set_config(..., true)` como primeira instrução, `executor`, `reassert` antes do commit e rollback com erro preservado.
- **ACR-P2 / PR 446**: novos `ensure_workspace_in_org_in_tx` e `ensure_user_in_org_in_tx`, com `PgWorkspaceRepository::find_by_id_in_tx` e `PgMembershipRepository::find_by_user_and_organization_in_tx`; call sites de `tasks.rs` passam `tenant.executor()`.
- **Contratos DB**: `db_task_cross_org_workspace_rejected` e `db_task_patch_status_and_assignee_tristate` estendidos com asserts concretos de cross-org sob GUC ativo; helpers alinhados a `NULLIF(..., '')::uuid`.
- **Documentação (subproduto)**: `specs/127-rls-tenant-tx/spec.md` preenchido; `db-proof-plan.md` §4/§7 anotados com as correções de §9; `test-roadmap.md` atualizado para 11 legs / 92 pisos.
- Nenhuma migration, policy, role, credencial, workflow de deploy ou proteção de branch foi alterada.

## Evidência de aceite

Ver `.specify/validations/128-rls-tenant-guards/validate.md`: fmt RC 0, clippy RC 0, 7 contratos DB passed, gate PASS 11 legs / 92 pisos, diff-check RC 0. `[NV]`: CI remoto e ACR no head do PR.

## Rollback

Reverter os commits do incremento 128 em `dev` com commit reverso explícito; nenhuma policy/`FORCE` precisa ser desativada porque nada foi aplicado em runtime. Se o rollback do canário da Fase 4 for necessário no futuro: `NO FORCE`, `DISABLE ROW LEVEL SECURITY`, `DROP POLICY`, manter os filtros `WHERE organization_id = ?` da aplicação — sem `DELETE`/`UPDATE`/`TRUNCATE` de dado.

## Comunicação

Promoção `dev→main` e tag `v0.15.0` são decisões do SWE. Nenhum agente mesclou `main`, publicou tag, disparou deploy ou alterou proteção.
