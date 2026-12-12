# Plan — 202 axe do login público e do dark mode das rotas de senha

## Arquivos

- `apps/frontend/tests/e2e/password-routes-a11y.e2e.ts` — único arquivo: helper `enableDarkMode` (cópia do seed-flow) + 3 casos novos (`login` público via `browser.newContext()`, forçada dark, settings dark).

## Notas

- Aceite de cor no dark é medido nas condições reais do tema (tokens `dark:`), não simulado.
- Ordem no arquivo: light existentes primeiro, depois login público e dark — nenhum caso rotaciona sessão (login público não tem storage; dark cases reusam merges client-side já existentes).
