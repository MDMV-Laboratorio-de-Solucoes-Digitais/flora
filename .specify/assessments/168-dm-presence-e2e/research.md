# Research - 168

## Causa raiz

1. `bobContext.close()` encerra o socket de Bob; o servidor detecta e chama `presence.leave`, publicando `PresenceChanged { online: false }` no hub da organização (`flora-api/src/routes/websocket.rs:900`).
2. O hub é `broadcast` in-process, best-effort, sem replay (`flora-api/src/realtime.rs`). Se o socket de Alice ainda não estiver aberto no momento do publish, o evento é perdido.
3. Após `page.reload()`, o teste espera apenas o heading da conversa e `Online`. Esse `Online` pode vir do snapshot REST (`GET /dms/{id}/presence`) disparado pela seleção da conversa, antes de o WS terminar o handshake. Logo, o teste não garante que Alice está inscrita no hub quando Bob fecha.

## Alternativas consideradas

- **Esperar o `GET /presence`**: ambíguo. A seleção inicial da conversa também dispara esse GET; a primeira resposta não prova WS aberto.
- **Polling do REST até offline**: prova o estado do servidor, mas não que o evento foi entregue ao cliente; a asserção de UI continuaria sujeita à mesma corrida.
- **Aumentar timeout / retries**: mascara a corrida; retries são proibidos porque `select-organization` revoga o `jti` one-shot (`playwright.config.ts:21-24`).
- **Esperar o catchup de mensagens do WS (escolhida)**: no open do socket, o catchup chama `listDmMessages(id, after, 100)`, cujo URL contém o cursor `after` (`apps/frontend/src/lib/api/dms.ts:112-115`, `dms/+page.svelte:422-430`). A carga inicial chama `listDmMessages(id)` sem `after`. Portanto, uma resposta `GET /api/v1/dms/.../messages?...after=...` prova que o socket abriu e o catchup rodou.

## Conclusão

A correção é de teste, determinística e não altera o produto: aguardar a resposta de catchup antes de fechar o contexto de Bob.
