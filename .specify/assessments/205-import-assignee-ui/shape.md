# Shape — 205 responsável no import pela UI

1. **Estado:** `importAssigneeId: string` (`''` = nenhum) na página de tarefas.
2. **UI:** `<select id="task-import-assignee">` rotulado, visível apenas quando `canWriteTasks`, reusando `assigneeOptions` (mesma fonte do filtro); opção vazia = 'Nenhum'.
3. **Transformação:** helper puro de mapeamento sobre os itens parseados — injeta `assignee_id` somente onde a chave está ausente (`assignee_id` presente, mesmo `null`, é preservado); aplicado apenas em `importTasksJson`, antes do POST.
4. **Prova:** unitário do helper (server project) + e2e estendido no spec `workspace-import-json` (seleciona o usuário smoke, importa JSON sem o campo, assevera a tarefa via API/lista com o responsável); screenshots antes/depois versionados em `validations/223-*/captures/`.
