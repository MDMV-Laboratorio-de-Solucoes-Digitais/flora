# Assessment - 157: catch-up incremental de DMs

## Problema

O hub é best-effort: um socket que perde eventos por lag/reconexão fica sem novas DMs até recarregar. Os ciclos 154–156 assumem REST autoritativo, mas não oferecem recuperação incremental por conversa. O e2e não consegue derrubar o socket deterministicamente, então a lacuna é operacional.

## Evidência

`[EV]` 2026-12-04, HEAD `8c22b25eed`:

- `GET /dms/{id}/messages` só aceita `limit`; não há cursor `after`.
- `WsClient` re-assina canais/DMs no `open`, mas não pede mensagens perdidas.
- `/dms` carrega a lista no mount/troca; não faz sync incremental.
- `list_messages_in_tx` já ordena `created_at ASC, id ASC` e usa `id` UUIDv7 monotônico.

## Classificação

`IMPLEMENTACAO`: recuperação observável (mensagens perdidas aparecem ao reconectar) com consumidor (participante) e sem migration.

## Fora de escopo

Catch-up cross-device, presença, edição/exclusão em tempo real (já entregues), multi-instância.