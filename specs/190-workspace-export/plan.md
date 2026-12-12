# Plan — 190 workspace export

## Wiring

- Rota `GET /{workspace_id}/export` em `create_workspace_router()` (`flora-api/src/routes/workspace.rs`), handler `export_workspace(State, AuthExtractor, Path<Uuid>) -> Result<Response>` espelhando `export_tasks` (tasks.rs:619).
- Fluxo: `require_org` → `begin_tenant` → `require_member_in_tx` (helper local do módulo workspace — verificar existência; senão membership lookup inline como em `list_workspaces`) → `ensure_workspace_in_org_in_tx` → coleta → `finish_tenant_tx` → resposta attachment.

## Coleta (uma TenantTx)

| Seção | Fonte |
|---|---|
| workspace | `PgWorkspaceRepository::find_by_id_in_tx` (via guard já validado; buscar a linha para o payload) |
| members | `PgMembershipRepository::find_by_organization_id_in_tx` → `{user_id, role_id, joined_at}` |
| tasks | `PgTaskRepository::list_all_for_export_in_tx` (existente) |
| notes | `PgNoteRepository::list_by_workspace_in_tx` (Vec completa) |
| channels + messages | `PgChannelRepository::find_by_workspace_id_in_tx`; por canal, loop `find_by_channel_id_after_in_tx` (cursor = último id, limit 500) até página vazia |
| files | loop `find_by_workspace_id_in_tx` (trait, org+workspace) com `Pagination{limit:100, offset}` até página curta; metadados apenas |

DTOs `Serialize` privados no handler (campos espelhando os modelos, timestamps RFC3339 via serde de chrono). Sem migration, sem dependência nova.

## Testes

- Contrato novo no leg `workspace` (`flora-tests/src/contract/workspace.rs`): seed org+2 users (membro e não-membro), workspace, task, nota, canal+mensagem, arquivo (row via repo); asserções: membro 200 com conteúdo completo; não-membro 403; workspace cross-org 422. Piso 3→4 em `rust.yml` + `FLOORS` + AGENTS (157→158).
