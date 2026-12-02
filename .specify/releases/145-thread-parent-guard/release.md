# Release - 145: Validação do pai de thread

- **Versão**: `0.26.2 -> 0.26.3` (patch)
- **Tipo**: correção (FR-001..FR-004)
- **Changelog**:
  - fix(chat): responder com `thread_id` inválido (ausente, cross-org/canal, excluído, aninhado) retorna 422 no HTTP e `INVALID_THREAD` no WebSocket, sem criar linha.
- **Rollback**: revert do merge em `dev`.
