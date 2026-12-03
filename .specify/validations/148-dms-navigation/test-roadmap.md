# Test Roadmap - 148: Mensagens diretas na navegação autenticada

- **Escopo**: FR-001..FR-004.
- **Pré-condições**: `bun install` em `apps/frontend`; Rust toolchain para a API do smoke; PostgreSQL 18 limpo; Chromium do Playwright instalado.
- **Portas**: em CI, API `3000` e preview `4173`. Na auditoria local, a porta `4173` estava ocupada por outro workspace; a execução usou API `3000`, preview `4180` e PostgreSQL isolado em `55432`, com config Playwright temporária em `node_modules/.flora-148/` (ignorada, não commitada). O `static/config.js` versionado aponta para `http://localhost:3000`, por isso a API foi mantida em `3000`.

## Passos

| # | Ação | Esperado | Automatizável |
|---|---|---|---|
| 1 | `cd apps/frontend && bun run check` | 0 erros / 0 warnings | sim |
| 2 | `bun run lint` | Prettier + ESLint limpos | sim |
| 3 | `bun run test:unit -- --run --project server` | suíte unitária do server passa | sim |
| 4 | `bun run build` | build de produção conclui | sim |
| 5 | Smoke alvo: `CI=1 PGPORT=<porta> npx playwright test tests/e2e/seed-flow.e2e.ts` | link "Mensagens diretas" visível, `href="/dms"`, clique leva a `/dms`, heading nível 1 visível, colapso mantém nome acessível, axe em `/dms` sem achados; demais passos do smoke verdes | sim |
| 6 | `python3 scripts/ci/check_gate_integrity.py` | 12 legs / 107 contratos intactos | sim |
| 7 | `python3 scripts/ci/check_deploy_workflows.py` | 4 workflows de deploy válidos | sim |
| 8 | Capturas `04-dms-sidebar.png`, `04b-dms-sidebar-collapsed.png`, `05-dms-page.png`, `13-sidebar-collapsed.png` | evidência visual do item, do estado colapsado das DMs e do estado colapsado da sidebar | manual/script |
| 9 | Confirmar diff: somente `+layout.svelte` e `seed-flow.e2e.ts` | nenhum arquivo Rust/API/migration/i18n alterado | manual |

## Critérios de falha

- item ausente, href errado, URL não muda, heading ausente ou axe com achado novo → FAIL e correção antes de T004.
- qualquer arquivo fora dos dois paths de implementação → escopo violado.

## Rollback

Revert do merge em `dev`; a mudança é aditiva e não deixa estado de dados.
