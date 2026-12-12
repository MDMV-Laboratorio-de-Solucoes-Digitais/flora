# Plan — 198 importação de tarefas em JSON

## Arquivos

- `flora-api/src/routes/tasks.rs`:
  - `ValidatedImportRow` + `validate_import_row(...)` (extraídos do loop CSV, mensagens intactas).
  - Loop CSV passa a chamar o helper (pré-processamento restore/trim fica no loop).
  - Structs `ImportTasksJsonRequest`/`ImportTaskItem`; handler `import_tasks_json` (guardas espelhados, um `TenantTx`, `finish_tenant_tx`).
  - Rota `POST /import/json` com `DefaultBodyLimit::max(MAX_IMPORT_BYTES)`.
  - Doc comments de `TaskImportError.line`/`TaskImportSummary` generalizados para os dois formatos.
- `flora-tests/src/contract/tasks.rs` — `db_task_import_json_creates_valid_items_and_reports_invalid` espelhando o CSV (seed_member/raw_request).
- Lockstep: piso `tasks` 13→14 (`rust.yml`, `FLOORS`, AGENTS 161→162).

## Notas

- Sem restore de fórmula no JSON (escape é específico do CSV) — diferença intencional documentada no handler.
- Sem `assignee_id` (paridade com o CSV atual); sem migração.
