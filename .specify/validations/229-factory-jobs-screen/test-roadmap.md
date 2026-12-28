# Test roadmap — 229-factory-jobs-screen

**Escopo:** tela read-only `(app)/factory` no Flora Workspace, rota server-side
`GET /api/factory-jobs` com autorização `org:admin`/`*`, consumo do contrato
`factory-jobs/1`, tabela/quadro com URL, checklist do ESTADO FINAL ACEITÁVEL,
prévia de mídia acessível, i18n pt-BR, entrada na sidebar e testes determinísticos
com fixtures. Fora do escopo: escrita/aprovação, DAG/timeline, SSE/WebSocket,
mudanças no hub ou `autonoma-plugin`.

**Pré-condições:** worktree `.specify/queue/worktrees/229-factory-jobs-screen`,
branch `feature/229-factory-jobs-screen` atualizada com `origin/dev`; Node 22+,
Bun 1.4.4, PostgreSQL 18 de teste para E2E/Playwright; `DISABLE_TELEMETRY=1
DO_NOT_TRACK=1`. Fixtures em `apps/frontend/tests/fixtures/factory-jobs/`.

| # | Ação | Resultado esperado | Automatizável? | Superfície |
|---|---|---|---|---|
| 1 | `bun install --frozen-lockfile` | lock em sincronia | Sim | CLI |
| 2 | `bun run test:unit -- --run --project server tests/unit/factory-jobs-types.test.ts tests/unit/factory-jobs-utilities.test.ts tests/unit/factory-jobs-server.test.ts tests/unit/factory-jobs-table.svelte.spec.ts` | parse/fixtures, ordenação, checklist/na, authz 401/403/200/timeout/erro/corpo lento, SSR | Sim | Vitest server |
| 3 | `bun run test:unit -- --run --project server` | suíte server completa sem regressão | Sim | Vitest server |
| 4 | `bun run test:unit -- --run --project client src/lib/components/factory/MediaPreview.svelte.spec.ts` | abre/fecha prévia com Escape e alt/legenda | Sim | Vitest browser |
| 5 | `bun run check` | 0 erros (svelte-check/TS strict) | Sim | CLI |
| 6 | `bun run lint` | prettier + eslint PASS | Sim | CLI |
| 7 | `bun run build` | adapter-node conclui | Sim | build |
| 8 | E2E `tests/e2e/factory-jobs-a11y.e2e.ts` (API/web reais; `/api/factory-jobs` interceptado com fixture no browser) | fluxo tabela/quadro/mídia + axe WCAG 2.2 AA tabela/quadro/diálogo/dark; proxy real coberto por unitários | Sim | Playwright + axe |
| 9 | capturas reais do app em dev | `screenshots/` com tabela, quadro e diálogo de mídia; legenda rota·viewport·comando·commit | Semi (script headless) | browser real |
| 10 | scripts CI (`check_ci_path_policy`, `check_ci_canaries`, `check_gate_integrity`, `check_deploy_workflows`) | PASS | Sim | CLI |
| 11 | CI remoto no head do PR | `ci-gate` e `rust-gate` verdes | Sim | GitHub Actions |
| 12 | ACR independente | revisão advisory registrada sem blockers | Semi | subagente contexto limpo |

**Plano de capturas:** app real em desenvolvimento (adapter-node buildado) com
`/api/factory-jobs` e `/api/v1/roles/me` interceptados com fixtures determinísticos
do contrato `factory-jobs/1` (hub de produção `[NV]`); viewport 1400×900; salvar
em `.specify/validations/229-factory-jobs-screen/screenshots/01-factory-table.png`,
`02-factory-board.png`, `03-factory-media-dialog.png`; nenhuma PII.

**Rollback:** reverter os commits da branch; rota/página/componentes são aditivos e
não alteram schema, dados ou API existente. Sem segredo ou path de outra sessão.
