# Research - 155: realtime de edição/exclusão

## Pergunta

É possível reusar o hub/WS do 154 para update/delete sem migration e sem regressão de canal?

## Evidência local

`[EV]` 2026-12-04, HEAD `bfdfba613b`:

- `HubTarget::Conversation` e `dm_subscriptions` já existem e são validados por participante.
- `forward_hub_event` já discrimina alvo; adicionar variantes é aditivo.
- `update_message_in_tx`/`delete_message_in_tx` já persistem; handlers já têm `conversation_id`, `message_id` e `finish_tenant_tx`.
- `WsClient` já tem listeners de DM e `onEnvelope` extensível; página já tem `messages.map`/`filter`.
- E2E 154 já autentica Bob e mantém Alice na conversa.

## Decisão

Sem dependência externa, migration ou mudança de provider. Pesquisa externa não se aplica; a decisão depende do contrato interno observado.

## Cobertura idiomática

Não aplicável.