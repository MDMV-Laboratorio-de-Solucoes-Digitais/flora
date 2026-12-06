# Shape - 164

- `apps/frontend/tests/e2e/seed-flow.e2e.ts`: `await settleAnimations(page)` como primeira linha de `auditAccessibility`; const `API_ORIGIN` (env `E2E_API_ORIGIN`, default `http://127.0.0.1:3000`) usada na checagem de login.
- Prova local: `E2E_API_ORIGIN=http://127.0.0.1:3100`, `FLORA_APP__PORT=3100`, `VITE_API_URL=http://127.0.0.1:3100` (baked no build do webServer; o `static/config.js` comitado vence em runtime — a prova local repontou só o artefato de build, ver evidence.md), PG host `127.0.0.1:5432` db `flora`, `bunx playwright test tests/e2e/seed-flow.e2e.ts -g 'smoke: select-org'`.
