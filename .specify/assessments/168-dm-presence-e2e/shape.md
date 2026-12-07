# Shape - 168

## Forma escolhida

Uma espera explícita no teste, antes de fechar o contexto de Bob:

```ts
const wsCatchUp = page.waitForResponse(
  (response) => {
    const url = response.url();
    return response.request().method() === 'GET' &&
      url.includes('/api/v1/dms/') && url.includes('/messages') && url.includes('after=');
  },
  { timeout: 15_000 }
);
await page.reload();
await wsCatchUp;
```

- A resposta só existe depois do open do WS e do catchup, que é o ponto em que Alice passa a receber `PresenceChanged`.
- O timeout de 15s é o mesmo da asserção seguinte; uma falha aqui diagnostica "socket não abriu" em vez de "evento perdido".

## Rejeitadas

- `waitForResponse` no `/presence`: a seleção da conversa também o dispara antes do WS.
- Espera por seletor de status de conexão: não existe indicador de UI para o estado do WS.
- Polling do REST: não prova entrega do evento.

## Blast radius

Um arquivo de teste (`seed-flow.e2e.ts`), sem código de produto, migração, schema ou gate. Rollback: reverter o merge.
