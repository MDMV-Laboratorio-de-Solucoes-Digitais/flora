# Release - 145: Validação do pai de thread

- **Versão**: `0.26.2 -> 0.26.3` (patch)
- **Tipo**: correção (FR-001..FR-004)
- **Changelog**:
  - fix(chat): responder com `thread_id` de outra organização/canal, de mensagem excluída ou de outra resposta retorna 422 sem criar linha.
- **Rollback**: revert do merge em `dev`.
