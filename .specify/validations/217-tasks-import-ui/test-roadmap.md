# Test roadmap — 217 UI de importação de tarefas em JSON (spec 199)

- Escopo/IDs: spec 199 FR-001…005 (follow-up da spec 198) + abertura §3: #816 já mergeado pelo SWE entre ciclos (verificado na abertura), zero PRs abertos.
- Pré-condições: worktree própria de `github/dev@9f2b96e81`; PG18 descartável (db `flora`), API+preview locais, Chromium.
- Superfícies: browser real (Playwright headless) — página de tarefas com import JSON real via endpoint da spec 198.
- Rollback: revert do merge (só frontend aditivo; endpoint intocado).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `bun run check && bun run lint` | 0 erros; lint PASS | sim |
| 2 | `bun run test:e2e -- import-tasks-json` (stack local) | 2 passed (setup + import); resumo pt-BR + `L2: title is required` + card no board | sim |
| 3 | unit server/client (regressão) | 153 / 32 passed | sim |
| 4 | `bun run build` | build OK | sim |
| 5 | Sondas read-only prod (abertura) | `ok=true` 7/7 | sim |
| 6 | Tríade no PR: CI head exato + ACR | required SUCCESS; sem blocker | parcial (ACR) |
