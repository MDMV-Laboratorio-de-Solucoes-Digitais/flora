# Concept - 157

Reusa o endpoint de listagem com um cursor `after` (UUIDv7 do último id conhecido) e o `open` do WsClient como gatilho de sync. O REST continua autoritativo; o WS só avisa “reconectou”.

1. `GET /dms/{id}/messages?after=<uuid>` retorna mensagens com `id > after` em ordem ascendente, mesmo tenant/participante.
2. `WsClient` mantém listeners de catch-up e os invoca no `open` após re-assinar DMs.
3. A página, se a conversa estiver selecionada e houver último id, busca `after` e faz merge (primeiro o estado atual, depois os perdidos, dedupe por id).
4. Sem polling; falha best-effort; recarga completa continua sendo o fallback.

Alternativas: assinar todas as conversas (fanout maior); polling (custo); catch-up no servidor por usuário (mudança de hub).