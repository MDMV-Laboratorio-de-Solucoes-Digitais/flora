# Concept — 139: Quadro colaborativo de tarefas por workspace e controles acessíveis WCAG 2.2 AA

## Opção escolhida (Option B — Incremental Seed 80/20)
- **Backend (`T001`)**:
  - `ListTasksQuery` ganha `assignee_id: Option<Uuid>`. Quando `workspace_id` está presente, `list_tasks` passa `query.assignee_id` (em vez de `Some(user_id)`) para `list_tasks_in_tx`, validando qualquer `assignee_id` informado via `ensure_user_in_org_in_tx`.
  - `find_by_assignee_id_in_tx` passa a filtrar `organization_id = $1` diretamente no SQL antes de `LIMIT`.
  - `require_member_in_tx` é aplicado nos 5 handlers de `tasks.rs`.
  - `TaskResponse` recebe `assignee_name: Option<String>` enriquecido via `PgUserRepository::find_by_ids_in_tx` dentro da mesma `TenantTx`.
  - Novo contrato DB `db_task_workspace_list_includes_unassigned_and_teammate_tasks` eleva o piso `tasks` de `7` para `8` (`94` total) em lockstep (`rust.yml`, `check_gate_integrity.py`, `AGENTS.md`).
- **Frontend (`T002`, `T003`)**:
  - `KanbanBoard.svelte` remove `role="button" tabindex="0"` do wrapper arrastável (evitando `nested-interactive`) e adiciona badge de responsável, `<select>` de status (WCAG 2.2 SC 2.5.7), `<select>` de responsável (incluindo "Sem responsável") e botão "Excluir" com confirmação inline ("Confirmar exclusão" / "Cancelar").
  - `(app)/tasks/+page.svelte` carrega membros da organização em best-effort (`fetchOrganizationMembers().catch(() => [])`, fallback para usuário atual), expõe filtro por responsável (`#task-assignee-filter`) e mantém o checkbox "Atribuir a mim" na criação.
  - Cobertura unitária (Vitest `server`) e E2E (Playwright + `axe-core` WCAG 2.2 AA + Gist screenshots).
