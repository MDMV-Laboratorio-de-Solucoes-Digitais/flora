# Release - 157

**Versão proposta:** `0.31.1 -> 0.32.0` (minor; catch-up incremental).

### Added
- `GET /dms/{id}/messages?after=<uuid>` cursor.
- `WsClient.onDmCatchup` + fetch no open.
- Página faz merge de mensagens perdidas.

### Changed
- Nenhum DTO/status; canais inalterados.

### Rollback
Reverter merge; sem migration/dados.