# Fix - 156

- Extrair `applyDmMessageBuffers`/`mergeDmMessages` para `apps/frontend/src/lib/utils/dmMessages.ts` (puro, sem mutar entrada).
- `didLoadMessages` usa `mergeDmMessages` com resultado + pendentes + updates/deletes.
- `sendMessage`, ao invalidar um fetch em voo, aplica os buffers ao estado atual e limpa os buffers antes de incrementar `messageRequest`.
- Testes unitários cobrem update/delete, não mutação e merge de pendentes.
- Rollback: reverter commit; sem dados.