# Assessment - 155: realtime de edição/exclusão de DMs

## Problema

O ciclo 154 entrega novas DMs ao vivo, mas edição e exclusão continuam só via REST: Alice com a conversa aberta não vê Bob editar (o conteúdo muda só após reload) nem excluir (a linha permanece até recarregar). O hub já tem alvo de conversa e o cliente já tem listeners de DM; falta o par de eventos e a aplicação na página.

## Evidência

`[EV]` 2026-12-04, HEAD `bfdfba613b`:

- `flora-api/src/realtime.rs` tem `NewDirectMessage` mas nenhum evento de update/delete.
- `flora-api/src/routes/dms.rs` faz `update_message_in_tx`/`delete_message_in_tx` e responde 200/204 sem publicar.
- `flora-api/src/routes/websocket.rs` encaminha apenas `NewDirectMessage` no alvo `Conversation`.
- `apps/frontend/src/lib/api/websocket.ts` tem `onDmMessage` para novas mensagens; não há listeners de update/delete.
- `/dms` faz `messages.map`/`filter` no REST local; não reage a eventos de edição/exclusão.
- E2E 154 cobre envio ao vivo; não cobre editar/excluir.

## Classificação

`IMPLEMENTACAO`: comportamento observável (conteúdo editado e linha removida ao vivo) com consumidor nomeado (participante com conversa aberta), sem migration.

## Fora de escopo

Presença, “digitando…”, notificação de edição, histórico de versões, multi-instância.