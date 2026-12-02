# Concept - 145: Validação do pai de thread

- Em `post_message`, após validar `content` e antes do insert: se `thread_id` presente, carregar o pai via `PgMessageRepository::find_by_id_in_tx` e exigir `organization_id == org`, `channel_id == channel`, `thread_id.is_none()` e `!is_deleted`; caso contrário `Error::Validation { field: "thread_id" }` (422) com a mesma mensagem para não vazar existência.
- Contratos DB: 3 testes novos em `contract::messaging` (cross-org, outro canal, resposta aninhada), com verificação de que nenhuma linha foi criada.
- Piso do leg `messaging` e `FLOORS` sobem de 6 para 9; contagem total de contratos 93 -> 96 nos docs normativos.
