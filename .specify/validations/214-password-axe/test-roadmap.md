# Test roadmap — 214 axe nas rotas de senha (spec 196)

- Escopo/IDs: spec 196 FR-001…005 (fecha o `[NV]` de a11y herdado dos ciclos 210/212/213) + abertura §3 sem drenagem dev (0 PRs; #809 já mergeado pelo SWE).
- Pré-condições: worktree própria de `github/dev@a6b9eb620`; PG18 descartável (db `flora` via `PGPORT`), API+preview locais da worktree, Chromium.
- Superfícies: browser real (Playwright headless) — `/change-password` e seção Senha em `/settings`.
- Rollback: revert do merge (só teste novo; nenhum produto tocado).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `bun run check && bun run lint` | 0 erros; lint PASS | sim |
| 2 | `bun run test:e2e -- password-routes-a11y` (stack local) | 3 passed (setup + 2 casos); anotações `wcag-axe` sem achados | sim |
| 3 | `bun run test:unit -- --run --project server` / `--project client` | 153 / 32 passed (regressão) | sim |
| 4 | `python3 scripts/ci/check_gate_integrity.py` | PASS (161 pisos intactos) | sim |
| 5 | Sondas read-only prod (abertura) | `ok=true` 7/7 | sim |
| 6 | Tríade no PR: CI head exato + ACR | required SUCCESS; sem blocker | parcial (ACR) |
