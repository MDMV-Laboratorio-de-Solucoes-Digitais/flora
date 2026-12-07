# Test roadmap - 168

| # | Pré-condição | Ação | Resultado esperado | Superfície | Automatizável? |
|---|---|---|---|---|---|
| 1 | deps instaladas | `bun run check` | 0 erros / 0 warnings | CLI | sim |
| 2 | deps instaladas | `bun run lint` | exit 0 | CLI | sim |
| 3 | deps instaladas | `bun run test:unit -- --run --project server` | todos os testes do projeto server PASS | CLI | sim |
| 4 | PostgreSQL 18 descartável em `127.0.0.1:15434`; portas 3000/4173 livres | `PGPORT=15434 FLORA_DATABASE__POSTGRES_URL=... CI=1 bunx playwright test seed-flow.e2e.ts` | 1 passed, incluindo o passo de presença (Online → Offline ao vivo) | CLI + UI (Chromium headless) | sim |
| 5 | PR aberto | observar `e2e-browser` nos dois eventos do PR | SUCCESS em ambos | CI remota | sim (remoto) |

## Rollback

Reverter o merge do PR (um arquivo de teste).
