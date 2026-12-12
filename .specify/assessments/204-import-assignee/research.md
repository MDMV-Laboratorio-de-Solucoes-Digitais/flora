# Research — 204 assignee_id no import de tarefas

Fontes primárias (código em dev@36bf62a02, 2026-12-12):

- Create unitário (`create_task`): assignee presente ⇒ `ensure_user_in_org_in_tx` (422 `assignee not found`) e, se ≠ criador, permissão `TASK_ASSIGN`; após criar, `maybe_notify_task_assignment_in_tx` best-effort com `tracing::warn!` em falha.
- Import CSV/JSON dividem `validate_import_row` (spec 198) — o campo novo entra no helper como dado validado, sem mudar as mensagens existentes.
- Guards de responsável são de autorização (requisito de request), não de formato: falhar um guard aborta a importação inteira propagando o erro — mesmo comportamento de erro de banco já existente nos loops (`?` → rollback da tx).
