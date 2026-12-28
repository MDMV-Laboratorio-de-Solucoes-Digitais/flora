# Test roadmap — tasks-page-layout

**Escopo:** corrigir layout da página `/tasks` (criação + quadro Kanban) em desktop e larguras menores, preservando funcionalidades e acessibilidade; sem mudança de backend/schema/API.

**Pré-condições:** worktree `.specify/queue/worktrees/tasks-layout` (branch `fix/tasks-page-layout`, base `origin/dev@adadb4b16`), Node 22+/Bun, PostgreSQL 18 local seedado, API `:3000` e preview `:4173` reais, `DISABLE_TELEMETRY=1 DO_NOT_TRACK=1`, `E2E_SCREENSHOT_DIR` no diretório de evidências.

| # | Ação | Esperado | Superfície |
|---|---|---|---|
| 1 | `npx playwright test tests/e2e/tasks-layout.e2e.ts` no build antes do fix | falha de regressão + captura `01-tasks-antes.png` | browser real |
| 2 | após o fix, rebuild + `npx playwright test tests/e2e/tasks-layout.e2e.ts` (1400×900, 1280×800, 1024×768, 900×700) | 2 passed (setup + cenário) + captura `02-tasks-depois.png` | browser real |
| 3 | axe WCAG 2.2 AA na página `/tasks` | 0 achados | browser real |
| 4 | `svelte-check`, `eslint`/`prettier` direcionados | 0 erros | CLI |
| 5 | `npm run build` | adapter-node conclui | build |
| 6 | `bun run test:unit -- --run --project server` | sem regressão na suíte server | Vitest server |
| 7 | suíte E2E completa/CI `e2e-browser` | 15 chromium + setup verdes | browser/CI |
| 8 | capturas reais 1400×900 antes/depois e mídia MDMV | kit `docs/media/tasks-page-layout/*` + legendas rota·viewport·comando·commit | mídia |
| 9 | PR para `dev`, ACR independente, required checks verdes | merge em `dev`; após merge babysitter do PR #996 | GitHub |

**Rollback:** reverter commits da branch; mudança restrita a markup/classes e um teste E2E, sem migração ou estado.
