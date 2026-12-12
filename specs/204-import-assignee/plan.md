# Plan — 204 assignee_id no import de tarefas

## Arquivos

- `flora-api/src/routes/tasks.rs`:
  - `ValidatedImportRow.assignee_id: Option<Uuid>` + parâmetro em `validate_import_row`.
  - CSV: coluna `assignee_id` opcional parseada por linha (inválida ⇒ skip).
  - JSON: campo `assignee_id: Option<Uuid>` em `ImportTaskItem`.
  - Loops de criação (CSV/JSON): guardas deduplicados via `HashSet<Uuid>` local + `task.assignee_id` + notify best-effort espelhado do create.
- `flora-tests/src/contract/tasks.rs` — extensão dos dois contratos de import (sem teste novo): JSON com assignee=self persistido + fase assignee cross-org abortando; CSV com coluna nova (válido criado com assignee, UUID inválido pulado).

## Notas

- Sem migração (coluna `tasks.assignee_id` já existe); sem mudança de frontend (payloads atuais omitem o campo).
- Piso do leg `tasks` inalterado (14) — asserts estendidos, contagem de testes igual.
