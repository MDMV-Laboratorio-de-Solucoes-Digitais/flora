# Plan — 206 responsável no import CSV

## Arquivos

- `flora-api/src/routes/tasks.rs`: braço `assignee_id` no multipart + `cell.or(form)` no loop CSV (antes de `validate_import_row`); doc do handler atualizada.
- `apps/frontend/src/routes/(app)/tasks/+page.svelte`: `importTasks` anexa `assignee_id` ao FormData quando `importAssigneeId` está preenchido.
- `flora-tests/src/contract/tasks.rs`: helper `multipart_csv` ganha o campo opcional (3 call-sites existentes intactos); fases novas no fn CSV (form aplicado ⇒ assert no banco; form inválido ⇒ 422 sem criar). Piso `tasks` intacto (14).
- `apps/frontend/tests/e2e/workspace-import-json.e2e.ts`: caso CSV com seletor (assert no banco + captura depois) — arquivo tardio por exigência de ordenação da suíte.
- Capturas em `.specify/validations/224-import-csv-assignee/captures/` (antes = captura do 223, mesma superfície; depois = stack local real).

## Notas

- Sem migração, sem chave i18n nova (o seletor já existe), sem teste novo no contrato (asserts estendidos).
