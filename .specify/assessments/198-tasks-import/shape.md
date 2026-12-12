# Shape — 198 importação de tarefas em JSON

1. **Validação compartilhada:** extrair do handler CSV a validação por linha para `validate_import_row(title, description, status_raw) -> Result<ValidatedImportRow, String>` com mensagens idênticas; CSV e JSON chamam a mesma função (pré-processamentos específicos ficam nos chamadores: CSV faz restore+trim, JSON só trim).
2. **Rota:** `POST /import/json` com `DefaultBodyLimit::max(MAX_IMPORT_BYTES)`; structs `ImportTasksJsonRequest{workspace_id, tasks}` / `ImportTaskItem{title, description?, status?}`.
3. **Handler JSON:** mesmos guardas do CSV (org/membro/workspace/permissão TASK_WRITE) na mesma `TenantTx` (`finish_tenant_tx`); por item: valida (erro ⇒ skip com `line = índice+1`), cria com `Task::new` + descrição/status validados; resumo no mesmo shape.
4. **Docs dos tipos:** `TaskImportError.line`/`TaskImportSummary` passam a descrever os dois formatos.
5. **Contrato:** `db_task_import_json_creates_valid_items_and_reports_invalid` espelhando o do CSV (2 válidas com status, título vazio e status inválido pulados nas posições 2 e 4, workspace cross-org ⇒ 422); piso tasks 13→14 lockstep (162 total).
