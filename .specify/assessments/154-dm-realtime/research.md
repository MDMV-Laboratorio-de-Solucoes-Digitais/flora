# Research - 154: realtime de DMs

## Pergunta decisória

É possível entregar novas DMs ao vivo sem migration nem novo serviço, reutilizando o hub e o WebSocket existentes?

## Evidência local

`[EV]` 2026-12-04, HEAD `6fcad88096`:

- `flora-api/src/realtime.rs`: `broadcast::Sender<HubEnvelope>` com capacidade 256; `publish` ignora ausência de assinantes.
- `flora-api/src/routes/websocket.rs`: um loop `tokio::select!` por socket; `forward_hub_event` filtra organização e assinatura; revalida sessão a cada 30 s; `WsServerMessage` é serializado com `serde` tag/content.
- `flora-core/src/repositories/dm_repository.rs`: `find_for_participant_in_tx` já valida organização + participante, reutilizável para a assinatura.
- `apps/frontend/src/lib/api/websocket.ts`: cliente com reconexão, reenvio de assinatura de canal e `onEnvelope` extensível.
- `apps/frontend/src/routes/(app)/dms/+page.svelte`: estado reativo e append local de mensagens já existentes.

## Decisão

Não há dependência nova, migration ou mudança de provider. O custo é um novo alvo de hub, três variantes de protocolo e uma assinatura por conversa selecionada. Pesquisa externa não é necessária: a decisão depende apenas do contrato interno observado.

## Cobertura idiomática

Não aplicável (nenhuma fonte externa consultada).
