# Plan - 168

## Abordagem

Alterar apenas `apps/frontend/tests/e2e/seed-flow.e2e.ts` no passo de presença:

1. Registrar `page.waitForResponse` para uma resposta `GET` de `/api/v1/dms/.../messages` contendo `after=` antes do `page.reload()`.
2. Aguardar essa resposta depois do reload, antes de fechar o contexto de Bob.
3. Manter as asserções existentes (`Online` via snapshot, `Offline` ao vivo com 15s).

## Por que funciona

O cursor `after` só é usado pelo catchup disparado no open do WS (`dms/+page.svelte:422-430`); a carga inicial usa `listDmMessages(id)` sem `after`. A resposta prova que o socket está aberto e o hub já entrega eventos à Alice.

## Testes

- `bun run check`, `bun run lint`, `bun run test:unit -- --run --project server`.
- `seed-flow.e2e.ts` em PostgreSQL 18 descartável (`127.0.0.1:15434`), com `CI=1` para não reutilizar servidores.
- CI remota `e2e-browser` nos dois eventos do PR.

## Riscos

- Catchup pode não disparar se a DM não estiver subscrita; a conversa está selecionada e tem mensagens, então dispara.
- O timeout de 15s do catchup é o mesmo da asserção; uma falha indica socket, não evento.
