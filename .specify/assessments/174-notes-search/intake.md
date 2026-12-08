# Intake - 174

- **Gap**: as notas do ciclo 172 não entram na busca. `GET /api/v1/search` cobre mensagens, tarefas e arquivos (`flora-api/src/routes/search.rs`), mas `notes` não tem `search_tsv` nem bloco na união.
- **Consumidor**: usuários que usam o SearchBox para achar conhecimento registrado.
- **Evidência [EV]**: `search.rs` filtra `include_messages/tasks/files`; nenhuma migração cria `notes.search_tsv`.
- **Escopo**: FTS em `notes` (título + conteúdo), tipo `note` na API e label no frontend; contrato DB de busca.
- **Fora de escopo**: ranking semântico, snippets ricos, Meilisearch.
