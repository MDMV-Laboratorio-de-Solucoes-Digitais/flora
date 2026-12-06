# Plan - 167

- **Âncora**: `github/dev@fb5723caf`; arquivo único de produto: `apps/frontend/src/routes/(app)/dms/+page.svelte`.
- **Mudança**: no `$effect` de `wsClient.onDmCatchup`, após `catchUpConversation(conversationId)`, chamar `void refreshPresence(conversationId)` (função existente, já guardada por seleção e best-effort).
- **Por que no catchup**: o cliente dispara `dmCatchupListeners` no `open` do WS (`websocket.ts`), exatamente o ponto em que eventos best-effort podem ter sido perdidos; a presença é parte do estado a ressincronizar, como as mensagens.
- **Riscos**: 1 request REST extra por reconexão da conversa selecionada (desprezível); nenhum caminho de erro novo.
