# Plan — 139: Quadro colaborativo de tarefas por workspace e controles acessíveis WCAG 2.2 AA

## Arquitetura da Mudança

1. **Backend (`flora-core`, `flora-api`, `flora-tests`)**:
   - `flora-core/src/repositories/task_repository.rs`: adicionar parâmetro `organization_id: Uuid` a `find_by_assignee_id_in_tx` e filtrar no SQL.
   - `flora-api/src/routes/tasks.rs`: adicionar `assignee_id: Option<Uuid>` em `ListTasksQuery`, `assignee_name: Option<String>` em `TaskResponse`, helpers `require_member_in_tx`, `enrich_tasks_in_tx`, `enrich_task_in_tx`, corrigir `list_tasks` para não forçar `Some(user_id)` quando `workspace_id` é informado, e validar `query.assignee_id` com `ensure_user_in_org_in_tx`.
   - `flora-tests/src/contract/tasks.rs`: adicionar `db_task_workspace_list_includes_unassigned_and_teammate_tasks`.
   - Lockstep CI/Gate: atualizar piso `tasks` `7 -> 8` (`94 total`) em `.github/workflows/rust.yml`, `scripts/ci/check_gate_integrity.py` e `AGENTS.md`.
2. **Frontend (`apps/frontend`)**:
   - `pt-BR.ts`: novas chaves i18n de filtro, atribuição, status acessível e exclusão.
   - `types.ts`, `tasks-query.ts`, `status-patch.svelte.ts`: tipos e helpers puros testáveis no projeto `server` do Vitest.
   - `KanbanBoard.svelte`: remover `role="button" tabindex="0"` do wrapper arrastável, renderizar responsável e controles acessíveis (status, responsável, exclusão inline).
   - `routes/(app)/tasks/+page.svelte`: carregar membros, filtrar por responsável, wires de `PATCH` assignee e `DELETE` task.
   - `tests/unit/{tasks-query,kanban}.test.ts` e `tests/e2e/seed-flow.e2e.ts`.
