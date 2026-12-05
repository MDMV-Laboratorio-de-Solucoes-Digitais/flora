# Fix - 158

- `fetchDmCatchUp` pagina até 20 páginas (2000 mensagens), cursor = último id de cada página, merge idempotente; para em página curta/vazia.
- `catchUpConversation` usa o helper; preview/read aplicados ao final.
- Teste unitário com 100 + 1 garante duas páginas e dedupe.
- Rollback: reverter commit; sem dados.