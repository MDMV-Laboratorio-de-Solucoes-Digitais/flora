# Concept — 140: Endurecimento do quadro de tarefas

## Opção escolhida (correção localizada, sem migration)

- **Backend (`T001`)**:
  - `flora-core/src/repositories/user_repository.rs`: novo `find_member_names_in_tx(conn, organization_id, ids) -> Result<HashMap<Uuid, String>>` com `JOIN memberships ON memberships.user_id = users.id AND memberships.organization_id = $1`.
  - `flora-api/src/routes/tasks.rs`: `enrich_tasks_in_tx`/`enrich_task_in_tx` recebem `org_id` e passam a usar o novo método; `assignee_name` fica `null` para atribuições fora da organização, preservando `assignee_id`.
  - Contrato PG18 `db_task_list_hides_cross_org_assignee_name` (`tasks 8 -> 9`; total `94 -> 95`) em lockstep: `.github/workflows/rust.yml`, `scripts/ci/check_gate_integrity.py`, `AGENTS.md`.
- **Frontend (`T002`)**:
  - `status-patch.svelte.ts`: `resolveAssigneeLabel(task, options, unassignedLabel, unknownLabel)` nunca devolve UUID; novo `resolveSelectOutcome(ok, persisted, attempted)` puro.
  - `KanbanBoard.svelte`: callbacks viram `Promise<void>` (falha = exceção capturada); `select` é restaurado ao valor persistido quando a chamada falha; foco retorna ao botão "Excluir" após cancelar e para `#task-board`/`#task-list-title` após confirmar (via `id` estável + `tick()`); quadro com `aria-busy={busy}`.
  - `(app)/tasks/+page.svelte`: `changeStatus`/`changeAssignee`/`deleteTask` devolvem `Promise<void>` (throw após exibir a mensagem; recarga com catch próprio) e a flag `isMutating` alimenta `busy`; fallback do usuário atual usa nome/e-mail (nunca UUID) e banners ganham `role="alert"`/`role="status"`.
  - `pt-BR.ts`: `tasks.unknownAssignee`, `tasks.you`.
- **Testes (`T003`)**: Vitest `server` para os dois helpers + `resolveAssigneeLabel`; E2E Playwright mantém auditoria WCAG 2.2 AA; `evidence.md` com capturas.
