# Assessment - 154: realtime de mensagens diretas

## Problema

O ciclo 151 entregou conversas 1:1 com REST e leitura; 152 expôs o total de não lidas; 153 corrigiu o nome ARIA do selo. A tela `/dms` só descobre mensagens novas por recarga ou nova navegação: o `WsClient` só conhece canais (`Subscribe`/`NewMessage`/`MessageStore`). Um par que envia uma DM não vê a mensagem aparecer no outro navegador, e o produto se comporta como um fórum com refresh manual.

## Evidência

`[EV]` 2026-12-04, HEAD `6fcad88096`:

- `flora-api/src/realtime.rs` tem `HubEnvelope { organization_id, channel_id, event }` e eventos só de canal.
- `flora-api/src/routes/websocket.rs` valida assinatura de canal, mantém `HashSet<Uuid>` de canais e encaminha somente `envelope.channel_id`.
- `flora-api/src/routes/dms.rs` persiste DM e responde 201, sem publicar no hub.
- `apps/frontend/src/lib/api/websocket.ts` roteia todo `NewMessage` para `messageStore` (canais) e não tem assinatura de conversa.
- `/dms` carrega por `listDmMessages` e não escuta o socket.
- E2E existente cobre envio REST, edição, exclusão e selo de não lidas; não cobre entrega ao vivo.

## Classificação

`IMPLEMENTACAO`: novo comportamento observável (mensagem do par aparece na conversa aberta sem reload) com consumidor nomeado (membro autenticado em `/dms`) e sem migration.

## Fora de escopo

Edição/exclusão em tempo real, presença, “digitando…”, push, DMs em grupo, anexos, polling e notificação do sistema.
