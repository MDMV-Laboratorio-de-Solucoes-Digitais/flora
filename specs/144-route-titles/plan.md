# Plan - 144: Título por rota e mailto com destinatário

1. `apps/frontend/src/app.html`: remover o fallback `<title>`.
2. Rotas: inserir `<svelte:head><title>…</title></svelte:head>` em `(app)/*`, `(auth)/login|callback`, `demo`, `demo/playwright`.
3. Landing: `mailto:contato@mdmv.com.br?...` nos três componentes.
4. `tests/e2e/seed-flow.e2e.ts`: `toHaveTitle` nas navegações já existentes + bloco final `/login` -> `/`.
5. Evidência: `bun run check/lint/test:unit/build`, sonda Playwright (navegação client-side entre rotas + mailto), captura, `evidence.md`, `validate.md`, `release` `0.26.1 -> 0.26.2`.
