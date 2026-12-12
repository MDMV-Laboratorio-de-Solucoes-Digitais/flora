# Intake — 198 importação de tarefas em JSON (backend v1)

- **Origem:** ROADMAP P1 ("import/export" como gap nomeado, linha 83/411). Exportação fechada nos ciclos 190 (JSON de workspace) e 204 (UI); importação de tarefas existe só em CSV com upload multipart — clientes de API/scripts não têm caminho JSON bulk.
- **Estado:** `POST /tasks/import` (CSV) já entrega a semântica completa: uma `TenantTx`, guardas de membership/workspace/permissão, linhas inválidas puladas com relatório por linha (`TaskImportSummary`), válidas criadas. Falta só a entrada JSON com a mesma semântica.
