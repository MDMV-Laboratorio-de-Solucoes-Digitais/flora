# Test roadmap — 220 axe do login público e do dark mode (spec 202)

- Escopo/IDs: spec 202 FR-001…004 (fecha os `[NV]` de cobertura dos ciclos 214/218) + abertura §3 (0 PRs; #819 já mergeado pelo SWE entre ciclos — drenagem vazia verificada na abertura).
- Pré-condições: worktree própria de `github/dev@73ea0be95`; PG18 descartável (db `flora` via PGPORT), API+preview locais, Chromium.
- Superfícies: browser real — `/login` público, `/change-password` e seção Senha em light e dark.
- Rollback: revert do merge (só teste).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `bun run check && bun run lint` | 0 erros; lint PASS | sim |
| 2 | `bun run test:e2e -- password-routes-a11y` (stack local) | 6 passed (setup + 5 casos); 5 anotações `wcag-axe` limpas | sim |
| 3 | unit server/client (regressão) | 153 / 32 passed | sim |
| 4 | Sondas read-only prod | `ok=true` 7/7 | sim |
| 5 | Tríade no PR: CI head exato + ACR | required SUCCESS; sem blocker | parcial (ACR) |
