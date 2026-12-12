# Intake — 190 workspace export (P1)

- **Pedido:** fatia P1 do `OBJETIVO.md` §2 ("import/export") — exportação completa de um workspace.
- **Estado atual:** só existe export de **tarefas** em CSV (`GET /api/v1/tasks/export`, ciclo anterior, com import). Não há como um admin/membro preservar canais, mensagens, notas e metadados de arquivos de um workspace de uma vez (portabilidade, backup lógico, saída de provedor).
- **Consumidor nomeado:** membros da organização via API (scripts/admins), mesmo perímetro do export de tarefas existente.
- **Fora de escopo v1:** UI (follow-up registrada), bytes de arquivos (metadados apenas), DMs 1:1 (não pertencem ao workspace), streaming (memória do processo, escala Seed).
