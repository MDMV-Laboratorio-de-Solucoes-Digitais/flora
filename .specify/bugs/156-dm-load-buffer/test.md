# Test - 156

- `bun run test:unit -- --run --project server`: `dmMessages.test.ts` passa; suíte 123.
- `bun run check`, ESLint, `bun run build`.
- Caso: `mergeDmMessages` aplica update, remove delete, mantém pendente novo e não muta `result`.
- Sem backend/schema; e2e existente permanece.