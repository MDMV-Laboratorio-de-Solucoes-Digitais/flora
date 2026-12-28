# Test roadmap — 232-e2e-factory-isolation

**Escopo:** isolar o spec E2E de permissão da fábrica do bucket de rate limit da API, mantendo os dois cenários e capturas; sem mudança de produto; mock catch-all de `/api/**` e WebSocket stub.

**Pré-condições:** worktree `.specify/queue/worktrees/232-e2e-factory-isolation` (base `github/dev@62775caa3`), Node 22/Bun, PostgreSQL 18 local para seed, API/preview ou dev server local, `DISABLE_TELEMETRY=1 DO_NOT_TRACK=1`.

| # | Ação | Esperado | Superfície |
|---|---|---|---|
| 1 | `prettier --write` + `eslint` no teste alterado | rc 0 | CLI |
| 2 | `npx playwright test tests/e2e/factory-read-permission.e2e.ts --reporter=list` | 3 passed (setup + 2 cenários) e 2 capturas 1400×900 | browser real |
| 3 | suíte `npx playwright test` local ou CI `e2e-browser` | sem 429/seed-flow; 15 chromium + setup passed | browser real |
| 4 | `bun run check` | 0 erros | CLI |
| 5 | CI do PR | `ci-gate`/`rust-gate` verdes; `e2e-browser` advisory verde | GitHub Actions |

**Rollback:** reverter o commit do teste; nenhum estado/schema/API alterado.
