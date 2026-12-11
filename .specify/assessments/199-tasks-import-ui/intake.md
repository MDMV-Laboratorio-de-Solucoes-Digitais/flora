# Intake — 199 UI de importação de tarefas em JSON (follow-up da spec 198)

- **Origem:** follow-up nomeado no PR #814/ciclo 216: backend JSON entregue (`POST /tasks/import/json`), sem consumidor na UI — o caminho de import na página de tarefas continua só-CSV.
- **Estado:** `/tasks` tem Exportar CSV, Exportar workspace (JSON), Importar CSV (botão + input oculto + resumo) — falta o par do import JSON para o usuário comum, sem precisar de cliente HTTP.
