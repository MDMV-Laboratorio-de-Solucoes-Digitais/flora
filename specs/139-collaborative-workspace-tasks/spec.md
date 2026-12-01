# Spec — 139: Quadro colaborativo de tarefas por workspace e controles acessíveis WCAG 2.2 AA

## Contexto

`GET /api/v1/tasks?workspace_id=<uuid>` atualmente força `assignee_id = Some(user_id)` em `flora-api/src/routes/tasks.rs:189`, ocultando tarefas sem responsável e tarefas atribuídas a outros membros do workspace. Além disso, `KanbanBoard.svelte` depende apenas de arrastar e soltar (sem alternativa acessível por teclado conforme WCAG 2.2 SC 2.5.7), usa `role="button"` como ancestral de card (o que causaria `nested-interactive` ao adicionar controles internos) e não expõe atribuição nem exclusão de tarefas.

## Requisitos Funcionais

- **FR-001 (`T001`)**: `GET /api/v1/tasks?workspace_id=<uuid>` deve retornar todas as tarefas ativas (`!is_deleted`) daquele workspace na organização da sessão — incluindo tarefas sem responsável (`assignee_id = NULL`) e atribuídas a colegas —, aceitando `?assignee_id=<uuid>` opcional (validado na organização via `ensure_user_in_org_in_tx`). Sem `workspace_id`, `find_by_assignee_id_in_tx` deve filtrar `organization_id` no SQL antes do `LIMIT`.
- **FR-002 (`T001`)**: Todos os 5 handlers de `flora-api/src/routes/tasks.rs` (`list_tasks`, `create_task`, `get_task`, `update_task`, `delete_task`) devem validar membership ativa via `find_membership_in_tx` dentro da `TenantTx`.
- **FR-003 (`T001`)**: `TaskResponse` deve incluir `assignee_name: Option<String>` enriquecido via `PgUserRepository::find_by_ids_in_tx` / `find_by_id_in_tx` dentro da `TenantTx` (sem alterar contratos de status/erro HTTP).
- **FR-004 (`T002`)**: `KanbanBoard.svelte` e `(app)/tasks/+page.svelte` devem exibir tarefas colaborativas com badge de responsável (`assignee_name` / fallback de opções / `"Sem responsável"`), filtro por responsável (`#task-assignee-filter`), `<select>` de status por card (alternativa sem arraste WCAG 2.2 SC 2.5.7), `<select>` de responsável (`PATCH` tri-state) e botão "Excluir" com confirmação inline (`DELETE`), sem `role="button"` no wrapper arrastável.
- **FR-005 (`T003`)**: Cobertura de regressão em contrato PG18 (`db_task_workspace_list_includes_unassigned_and_teammate_tasks`, piso `tasks: 7 -> 8`, total `94` em lockstep), Vitest `server`, e E2E Playwright (`seed-flow.e2e.ts`) com auditoria WCAG 2.2 AA (`0` violações) e capturas publicadas em Gist público.
