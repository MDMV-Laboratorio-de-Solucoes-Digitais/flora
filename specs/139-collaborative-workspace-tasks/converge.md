# Converge — 139: Quadro colaborativo de tarefas por workspace (append-only)

## 2026-12-01 — convergência inicial

- `T001` (`#480`): `GET /api/v1/tasks?workspace_id=` lista todas as tarefas ativas do workspace; `assignee_id` opcional validado na org; `assignee_name` enriquecido em `TenantTx`; `find_by_assignee_id_in_tx` filtra por `organization_id`; `require_member_in_tx` nos 5 handlers. Contrato `db_task_workspace_list_includes_unassigned_and_teammate_tasks` (RED observado `expected 3 workspace tasks, got 1`, depois GREEN). Piso `tasks 7 -> 8` (94 total) em `rust.yml`, `check_gate_integrity.py` e `AGENTS.md`.
- `T002` (`#481`): `KanbanBoard.svelte` e `/tasks` com `role="group"` no cartão arrastável, seletor de status sem arraste (WCAG 2.2 SC 2.5.7), seletor/filtro de responsável e exclusão com confirmação inline.
- `T003` (`#482`): testes Vitest (`tasks-query`, `kanban`), E2E Playwright colaborativo, capturas em Gist, artefatos R4/R7.
- Divergências: nenhuma de escopo. Ver `evidence.md` para os ajustes de ambiente local do E2E.
