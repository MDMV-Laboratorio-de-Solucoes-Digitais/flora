# Release — e2e-import-json-assignee

- **Slug:** `e2e-import-json-assignee`
- **SemVer (documental):** PATCH — correção test-only de flake/robustez do e2e sob o limiter mono-IP da suíte; nenhuma mudança de produto, API ou UI; sem bump de versão neste PR.
- **Changelog (bug → entrega):**
  - **Causa raiz** `[EV]` (artefato Playwright do CI): o teste 15 `workspace-import-json.e2e.ts:127` importava 2 tarefas com sucesso (toast visível) mas o `GET /api/v1/tasks` do refresh pós-import caía no 429 do limiter geral (100 req/60 s, compartilhado por toda a suíte no IP 127.0.0.1), deixando o quadro stale; o teste esperava o título por apenas 5 s. Falha idêntica nos jobs 162314053605, 162314179349 (head `16c4ccd90`) e 162298619769 (PR #1002 `c9da8c940`).
  - **Fix:** novo helper `expectTaskTitleVisible(page, title)` em `apps/frontend/tests/e2e/workspace-import-json.e2e.ts` (tenta visível 3 s; em falha aguarda 4 s, recarrega `/tasks` e espera `networkidle`, até 12 tentativas; asserção final de 5 s), aplicado após o toast de sucesso nos 3 cenários do arquivo (JSON simples, JSON com assignee, CSV com assignee). Mesmo padrão de retry já usado em `gotoTasks`; nenhuma asserção removida ou afrouxada.
  - **Prova local:** arquivo isolado `4 passed (32,7 s)`; testes 14–16 passaram sob o limiter nas 2 execuções da suíte completa local; `bun run check` 0 erros; prettier ok; eslint do arquivo rc 0.
- **Fora do escopo:** rate limiter (`rate_limit.rs`), backend/import, UI, `withImportAssignee`, `gotoTasks`, seed-flow local lento e `build-and-push` (webhook Coolify 404, Tier 4/SE).
- **Rollback:** reverter o commit único do teste; nenhum estado persistido, schema ou dependência envolvidos.
- **Comunicação:** PR didático em `dev` com kit MDMV (`docs/media/e2e-import-json-assignee/`, 8 páginas 1400×900; `ui = na` no manifesto e linha exata `N/A — sem superfície de usuário` no corpo do PR), nota append-only em `STATE.md`/`ROADMAP.md`/`OBJETIVO.md`, triade CI+roteiro+ACR, merge em `dev` e re-babysit de `#996` (nunca mesclar `main`).
