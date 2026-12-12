# Plan — 199 UI de importação de tarefas em JSON

## Arquivos

- `apps/frontend/src/routes/(app)/tasks/+page.svelte` — estado `importJsonInput`, handler `importTasksJson`, botão + input oculto ao lado dos equivalentes CSV.
- `apps/frontend/src/lib/i18n/pt-BR.ts` — `tasks.importJson`, `error.importTasksJsonInvalid`.
- `apps/frontend/tests/e2e/tasks-import-json.e2e.ts` — NOVO: org auto-seleciona/seleciona, `setInputFiles` com buffer JSON (1 válido + 1 título vazio), asserts de resumo/erros/título no board; screenshot sob `E2E_SCREENSHOT_DIR`.

## Notas

- Aceite de array puro é conveniência do cliente (embrulha no envelope do endpoint); o contrato do servidor não muda.
- Nenhum arquivo backend tocado — endpoint da spec 198 já em produção via promoção #816.
