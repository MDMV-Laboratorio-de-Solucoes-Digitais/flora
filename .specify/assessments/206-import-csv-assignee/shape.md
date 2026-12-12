# Shape — 206 responsável no import CSV

1. **Backend** (`flora-api/src/routes/tasks.rs`): braço opcional `assignee_id` no multipart (UUID ou 422 espelhando `workspace_id`); no loop CSV, `assignee_id = cell.or(form)` antes de `validate_import_row` — guardas/notify da spec 204 intactos a jusante.
2. **Frontend**: `importTasks` (CSV) anexa `assignee_id` ao `FormData` quando o seletor da spec 205 está preenchido (mesma variável, nenhuma UI nova).
3. **Contrato**: fases novas no fn CSV existente (sem teste novo, piso intacto): sem coluna + campo ⇒ criado com assignee (assert no banco); campo inválido ⇒ 422 sem criar.
4. **E2E**: caso CSV com seletor no arquivo tardio `workspace-import-json` (ordenação manda; reseed já existe lá), assert no banco + captura depois; antes = captura do ciclo 223 (mesma superfície).
