# Plan — 205 responsável no import pela UI

## Arquivos

- `apps/frontend/src/routes/(app)/tasks/+page.svelte`:
  - estado `importAssigneeId`; `<select id="task-import-assignee">` no cabeçalho (só `canWriteTasks`), reusando `assigneeOptions`;
  - helper puro `withImportAssignee(items, assigneeId)` aplicado em `importTasksJson` antes do POST (exportado p/ teste quando o harness de página não existir).
- `apps/frontend/src/lib/i18n/pt-BR.ts`: chaves `tasks.importAssignee` e `tasks.importAssigneeNone`.
- Teste unitário do helper (projeto server) — injeta só onde a chave está ausente; preserva explícito e `null`; sem seleção = identidade.
- `apps/frontend/tests/e2e/workspace-import-json.e2e.ts`: seleciona o responsável (usuário smoke), importa JSON sem o campo e assevera a tarefa com o responsável via API/lista.
- Capturas antes (reuso versionado do 217, mesma superfície) / depois (stack local real) em `.specify/validations/223-import-assignee-ui/captures/`.

## Notas

- Sem backend, sem migração, sem piso de contrato alterado.
- Helper puro mantém a regra testável sem montar a página inteira.
