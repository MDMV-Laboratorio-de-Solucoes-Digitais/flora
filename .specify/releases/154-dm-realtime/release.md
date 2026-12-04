# Release - 154: realtime de DMs

**Versão proposta:** `0.29.0 -> 0.30.0` (minor; novo comportamento observável, sem quebra).

## Changelog

### Added

- Entrega ao vivo de novas DMs via WebSocket: `SubscribeDm`/`UnsubscribeDm`, `DmSubscribed`/`DmUnsubscribed`, `NewDirectMessage`.
- `HubTarget::Conversation` e `RealtimeEvent::NewDirectMessage` no hub em processo.
- Publicação best-effort após o commit do `POST /api/v1/dms/{conversation_id}/messages`.
- Cliente WS com assinaturas de conversa, reenvio no reconnect e listeners de DM.
- Página `/dms` aplica a mensagem recebida sem reload, atualiza preview e marca leitura.
- Infra de e2e com sessão de Bob (`dev-mint`) e prova de dois contextos.

### Changed

- `HubEnvelope` passa a carregar `target` em vez de `channel_id`; `HubEnvelope::new` preserva o comportamento de canal.

### Fixed

- Nenhum bug de produção alterado; o REST continua autoritativo.

## Referências

FR-001..FR-008, T001..T008, `.specify/validations/154-dm-realtime/evidence.md`.

## Riscos residuais

- Hub single-node; múltiplas instâncias exigem pub/sub externo (non-goal).
- Evento perdido por lag exige recarga; REST é a recuperação.
- Edição/exclusão em tempo real não entra nesta versão.

## Rollback

Reverter o merge em `dev`; sem migration/dados. O cliente antigo ignora os tipos novos e o servidor antigo não publica DM; REST inalterado.