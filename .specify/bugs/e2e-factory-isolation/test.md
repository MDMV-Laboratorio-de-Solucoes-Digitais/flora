# Test — e2e-factory-isolation

- `tests/e2e/factory-read-permission.e2e.ts` precisa continuar cobrindo: papel `factory:read` mostra a entrada Fábrica e carrega tabela; papel só com `org:admin` não vê a entrada e exibe erro 403.
- Verificação direcionada: `npx playwright test tests/e2e/factory-read-permission.e2e.ts --reporter=list` (API/preview ou dev server reais; requests de API interceptados no browser).
- Verificação de regressão: suíte E2E completa no CI (`e2e-browser`, advisory) deve voltar a passar sem 429; required `ci-gate`/`rust-gate` verdes.
- Lint/check: prettier + eslint direcionado no arquivo alterado.
