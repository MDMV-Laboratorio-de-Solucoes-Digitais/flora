# Research — 139: Quadro colaborativo de tarefas por workspace e controles acessíveis WCAG 2.2 AA

- **Data**: 2026-12-01
- **Fontes primárias locais**:
  - `flora-api/src/routes/tasks.rs:159-209,273-448` (`list_tasks`, `get_task`, `update_task`, `delete_task`)
  - `flora-core/src/repositories/task_repository.rs:58-150` (`find_by_workspace_id_in_tx`, `find_by_assignee_id_in_tx`)
  - `flora-core/src/repositories/user_repository.rs:76-95` (`find_by_ids_in_tx` já existente)
  - `apps/frontend/src/lib/components/tasks/KanbanBoard.svelte:1-92`
  - `apps/frontend/src/routes/(app)/tasks/+page.svelte:1-219`
  - `apps/frontend/src/lib/api/roles.ts:52-55` (`fetchOrganizationMembers`)
  - `dev-seed.sql:268-294` (tarefas de `Bob Builder` e `Carol Viewer` no `Main Workspace`)
- **Padrões primários externos**:
  - W3C WCAG 2.2 SC 2.5.7 (*Dragging Movements*, Level AA): toda funcionalidade que opera por arrastar e soltar deve oferecer alternativa de ponteiro único/teclado sem arraste (ex.: `<select>` de status por card).
  - WAI-ARIA 1.2 (*Interactive Elements*): um elemento ancestral com `role="button"` contendo controles `<select>` ou `<button>` gera violação `nested-interactive` no `axe-core`; o container arrastável deve ser um `<div draggable="true">` sem `role="button"`.
- **Nenhuma pesquisa externa adicional necessária** (Bloco 4a): todas as APIs (`PATCH /api/v1/tasks/{id}`, `DELETE /api/v1/tasks/{id}`, `GET /api/v1/roles/members`) já existem e estão testadas no backend.
