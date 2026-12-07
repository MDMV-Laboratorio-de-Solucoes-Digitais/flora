# Intake - 172

- **Gap**: `OBJETIVO.md` P1 lista "notas/docs markdown leves (sem CRDT pesado)". Não existe módulo de notas: nenhuma tabela, rota ou página.
- **Consumidor**: usuários de um workspace que precisam registrar conhecimento junto às tarefas e mensagens.
- **Evidência [EV]**: `flora-api/src/routes/` não tem `notes.rs`; `apps/frontend/src/routes/(app)/` não tem `/notes`; a Fase 7 (Documents) nunca foi implementada.
- **Escopo**: nota com título e conteúdo markdown, escopada a workspace/org, CRUD REST, página `/notes` com editor e preview seguro, exclusão suave.
- **Fora de escopo**: CRDT, colaboração em tempo real, histórico de versões, anexos, pastas.
