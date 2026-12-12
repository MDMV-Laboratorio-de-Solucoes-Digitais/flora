# Research — 198 importação de tarefas em JSON

Fontes primárias (código em dev@c98030e8f, 2026-12-11):

- Handler CSV (`import_tasks`, tasks.rs:699): parse multipart → `begin_tenant` → `require_member_in_tx` + `ensure_workspace_in_org_in_tx` + `ensure_any_permission_in_tx(TASK_WRITE)` → por linha: título (restore de fórmula + trim, obrigatório, ≤255), descrição (≤5000, vazia ⇒ None), status (`TaskStatus::from_str`, default Todo) → `create_in_tx` → resumo `{imported, skipped, errors[{line, message}]}` commitado na mesma tx.
- `TaskStatus::from_str` devolve `Err(String)` ("invalid task status: X") já no formato das mensagens por linha.
- Rota `/import/json` não colide com `/{id}` (dois segmentos) nem com o multipart `/import`; o body limit de 10MiB do CSV é reutilizável.
- Contrato CSV existente (`db_task_import_csv_creates_valid_rows_and_reports_invalid`) dá o molde de seed (`seed_member`, `raw_request`) e de asserts (contagem no banco por título/status).
- Diferença intencional JSON×CSV: sem `restore_formula` (o escape é do CSV/Excel, não do JSON) — título `=SUM(A1)` importado via JSON fica literal.
