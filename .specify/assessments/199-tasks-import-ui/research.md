# Research — 199 UI de importação de tarefas em JSON

Fontes primárias (código em dev@9f2b96e81, 2026-12-11):

- Padrão existente na página (`importTasks`): input `type=file` oculto disparado por botão `hidden`/`canWriteTasks`-gated, `ApiClient.request` com `FormData`, resumo via `format('tasks.imported', …)` + até 3 erros `L{n}: msg`, `loadTasks()` ao final, `isImporting` compartilhado desabilita durante a chamada.
- Endpoint novo (spec 198): mesmo shape de resumo; `line` = posição 1-based do item no array.
- `loadWorkspaces` auto-seleciona o primeiro workspace quando nada está persistido — o botão habilita após a seleção de org+workspace (mesmas condições do CSV).
- Aceite client-side tolerante: envelope `{tasks:[...]}` ou array puro embrulhado pelo cliente; JSON inválido ou forma inesperada vira erro pt-BR próprio sem chamar a API.
