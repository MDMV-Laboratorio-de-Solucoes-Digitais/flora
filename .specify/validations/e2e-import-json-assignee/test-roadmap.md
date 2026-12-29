# Test roadmap — e2e-import-json-assignee

**Escopo:** estabilizar o e2e `workspace-import-json.e2e.ts` sob o limiter geral mono-IP da suíte (100 req/60 s), que fazia o teste 15 falhar no job advisory `e2e-browser` após um import JSON bem-sucedido cujo `GET /api/v1/tasks` de refresh recebia 429. Consumidor: job `e2e-browser` e promoção `#996 dev → main`.

**Pré-condições:** worktree `.specify/queue/worktrees/e2e-import-json-assignee`, base `origin/dev@16c4ccd90`; PostgreSQL 18 descartável em `127.0.0.1:55439` (DB `flora`); API real `target/debug/flora-api` em `:3000`; `vite preview` em `:4173` do build do worktree; `PGPORT=55439`, `FLORA_DATABASE__POSTGRES_URL`/`DATABASE_URL`, `DISABLE_TELEMETRY=1 DO_NOT_TRACK=1`.

| # | Ação | Esperado | Superfície | Automatização |
|---|---|---|---|---|
| 1 | Ler artefato `playwright-report` do run 52468416336 | Snapshot com alerta 429, toast de sucesso e quadro sem os títulos → causa raiz | artefato CI | manual |
| 2 | `playwright test tests/e2e/workspace-import-json.e2e.ts` (isolado, pré-fix) | 4 passed — isolado não reproduz a pressão de taxa | e2e | auto |
| 3 | Aplicar helper `expectTaskTitleVisible` nos 3 cenários | Sem mudar `src/` nem asserções | e2e test | manual |
| 4 | `prettier --write` + `eslint tests/e2e/workspace-import-json.e2e.ts` | rc 0 | lint | auto |
| 5 | `bun run check` | 0 erros (1 warning legado) | svelte-check | auto |
| 6 | `playwright test tests/e2e/workspace-import-json.e2e.ts` (isolado, pós-fix) | 4 passed | e2e | auto |
| 7 | `playwright test` (suíte completa local, 21 entradas) | testes 14–16 passam sob o limiter; falhas locais alheias documentadas | e2e completo | auto |
| 8 | CI remoto no PR: `ci-gate`, `rust-gate` e advisory `e2e-browser` | todos verdes no head exato | CI GitHub | auto |
| 9 | ACR independente em contexto limpo | APPROVE sem blocker crítico/high | revisão | manual |
| 10 | Merge em `dev` + re-observação de `#996` (`e2e-browser` no novo head) | required e advisory verdes; man/deploy Tier 4 SWE | CI/PR | babysitter |

**Rollback:** reverter o único commit de teste; nenhum estado, schema ou dependência envolvidos.
