# Shape — 204 assignee_id no import de tarefas

1. **Modelo:** `ValidatedImportRow.assignee_id: Option<Uuid>`; `validate_import_row` recebe o campo já parseado (CSV: coluna opcional `assignee_id`, UUID inválido ⇒ skip `invalid assignee_id: {raw}`; JSON: `Option<Uuid>` serde).
2. **Guardas por item (antes de criar, deduplicados por conjunto):** `ensure_user_in_org_in_tx` + `TASK_ASSIGN` quando assignee ≠ criador — espelhando `create_task`; falha propaga e aborta a tx (semântica de autorização documentada no handler).
3. **Criação:** `task.assignee_id` setado; notificação best-effort pós-create idêntica à do create (mesmo helper, mesmo warn).
4. **Contratos:** estender os dois testes de import existentes (sem teste novo, piso intacto): JSON ganha item com assignee=self + fase cross-org assignee ⇒ erro sem criar; CSV ganha coluna com um UUID inválido pulado e um válido criado com assignee persistido.
