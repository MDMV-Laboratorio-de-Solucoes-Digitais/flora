# Intake - 171

- **Gap**: `OBJETIVO.md` P1 lista "import/export"; hoje as tarefas só entram/saem uma a uma pela UI ou API JSON. Não há como levar dados de um workspace para outro, planilha ou backup.
- **Consumidor**: usuários com tarefas em planilha e times que precisam migrar/backup de um workspace.
- **Evidência [EV]**: `flora-api/src/routes/tasks.rs` só tem `GET/POST /`, `GET/PATCH/DELETE /{id}`; o frontend `/tasks` não tem controles de arquivo.
- **Escopo**: exportar as tarefas de um workspace em CSV; importar CSV (`title`, `description`, `status`) criando tarefas.
- **Fora de escopo**: atribuído no import, anexos, import de outros tipos, agendamento, idempotência por id externo.
