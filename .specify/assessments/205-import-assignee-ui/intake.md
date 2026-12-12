# Intake — 205 responsável no import pela UI (follow-up da spec 204)

- **Origem:** follow-up nomeado no ciclo 222: o backend aceita `assignee_id` no import CSV+JSON (spec 204), mas a UI não oferece caminho para informá-lo — importar pela tela exige editar o arquivo JSON à mão ou usar a coluna CSV.
- **Estado:** página de tarefas já carrega `assigneeOptions` via `fetchOrganizationMembers()` (filtro de responsável + board); o handler `importTasksJson` envia os itens verbatim.
