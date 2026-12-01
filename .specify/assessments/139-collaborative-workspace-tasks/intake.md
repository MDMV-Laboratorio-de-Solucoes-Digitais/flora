# Intake — 139: Quadro colaborativo de tarefas por workspace e controles acessíveis WCAG 2.2 AA

- **Slug**: `139-collaborative-workspace-tasks`
- **Data**: 2026-12-01
- **Origem**: Auditoria direta do código-fonte no Bloco 2 (`BF-TASK-01`).
- **Problema observado**:
  1. `GET /api/v1/tasks?workspace_id=<uuid>` em `flora-api/src/routes/tasks.rs:189` passa `Some(user_id)` como filtro fixo de `assignee_id`. Tarefas criadas sem responsável desaparecem imediatamente após `loadTasks()`, e tarefas de colegas no mesmo workspace (ex.: `Bob Builder` e `Carol Viewer` em `dev-seed.sql`) ficam invisíveis no quadro Kanban.
  2. `PgTaskRepository::find_by_assignee_id_in_tx` (`task_repository.rs:129-149`) aplica `LIMIT 50` antes de filtrar `organization_id` em Rust, e `get_task`/`update_task`/`delete_task` (`tasks.rs:273,304,415`) não executam `find_membership_in_tx`.
  3. `KanbanBoard.svelte:71-76` declara `role="button" tabindex="0"` em cards arrastáveis sem alternativa acessível por teclado/clique (violação WCAG 2.2 SC 2.5.7 Dragging Movements), sem visibilidade/troca de responsável e sem exclusão de tarefa.
- **Apetite**: `small` — sem novas migrations SQL, sem novas dependências externas.
