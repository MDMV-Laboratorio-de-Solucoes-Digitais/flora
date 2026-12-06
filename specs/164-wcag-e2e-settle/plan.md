# Plan - 164

## Âncora

- Base: `github/dev@43c4766ba`. Arquivo único de produto de teste: `apps/frontend/tests/e2e/seed-flow.e2e.ts`.
- Evidência do defeito: run 47620702153 (push, FAILURE `color-contrast` em `button[type="submit"]` /dms) vs 47620742207 (pull_request, SUCCESS), mesmo head `f60e0a64ee` (docs-only). Mecanismo: fill → transição 150ms → audit sem settle no cruzamento ~1,3:1.

## Desenho

1. `auditAccessibility`: primeira linha `await settleAnimations(page);` (helper existente L29–38). Call sites que já estabilizam seguem válidos (idempotente).
2. Constante `API_ORIGIN` no topo do arquivo (padrão de `seed.setup.ts:9`) e uso na checagem de login (L943).

## Prova

Local (venue: máquina do operador, PG18 host já em `:5432`): envs do job CI com `FLORA_APP__PORT=3100`, `E2E_API_ORIGIN/VITE_API_URL=http://127.0.0.1:3100`; `bunx playwright test tests/e2e/seed-flow.e2e.ts -g 'smoke: select-org'`. Remoto: `e2e-browser` advisory nos dois eventos do PR.
