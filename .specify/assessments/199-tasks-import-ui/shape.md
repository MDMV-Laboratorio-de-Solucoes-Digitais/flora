# Shape — 199 UI de importação de tarefas em JSON

1. **UI:** botão `tasks.importJson` ao lado do Importar CSV (mesmo `{#if canWriteTasks}` e `disabled`) + segundo input oculto `accept=".json,application/json"` com `aria-label` homônimo.
2. **Handler `importTasksJson`:** lê o arquivo, `JSON.parse` protegido (erro ⇒ `error.importTasksJsonInvalid`, sem rede); aceita array puro ou `{tasks:[...]}`; envia `{workspace_id: selectedWorkspaceId, tasks}` via `ApiClient.request` POST `/api/v1/tasks/import/json`; resumo/erros idênticos ao CSV (`tasks.imported` + até 3 `L{n}: …`); `loadTasks()` no sucesso; falhas de API via `apiErrorMessage(..., 'error.importTasks')`.
3. **i18n:** `tasks.importJson` e `error.importTasksJsonInvalid`.
4. **Prova:** e2e novo com arquivo JSON em memória (1 válido com status + 1 título vazio) ⇒ resumo pt-BR na página, tarefa visível no board; screenshot opcional via `E2E_SCREENSHOT_DIR` como no seed-flow.
