# Define — 198 importação de tarefas em JSON

- **Problema:** cliente programático precisa criar N tarefas de uma vez sem montar multipart CSV; hoje só existe o caminho de arquivo.
- **Sucesso verificável:** `POST /api/v1/tasks/import/json` com `{workspace_id, tasks:[{title, description?, status?}]}` cria as válidas na mesma `TenantTx` com os mesmos guardas do CSV, pula inválidas com `{line: posição 1-based, message}` idêntico em espírito, e devolve `TaskImportSummary`; workspace de outra org ⇒ 422 sem criar nada.
- **Não-objetivos:** UI de import (follow-up frontend, como o export teve), `assignee_id` no payload (CSV também não tem), upsert/dedupe por título, migração ou mudança no formato CSV.
