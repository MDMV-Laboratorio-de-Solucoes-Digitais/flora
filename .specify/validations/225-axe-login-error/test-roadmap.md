# Test roadmap — 225 axe nas variantes ?error= do login (spec 207, GOV)

- Escopo/IDs: spec 207 FR-001…003 (superfície da spec 213) + teto GOV 1/5 do Anexo F (último GOV = ciclo 220; distância 5).
- Pré-condições: worktree própria de `github/dev@3609a901a`; stack local descartável (PG18 `floraaudit012` :15433, API do worktree em :3000, preview em :4173) — Playwright headless, venue sem tocar a sessão do operador.
- Superfícies: UI real `/login?error=...` em contexto sem sessão; nenhuma mudança de produto.
- Rollback: revert do merge (só teste e2e).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `bun run check` + `bun run lint` | svelte-check 0 erros; prettier/eslint PASS | sim |
| 2 | E2E `workspace-password-routes-a11y` no stack local | 5 passed (setup + 4 casos); as duas variantes `?error=` com "sem achados" | sim |
| 3 | Oráculo `check_gate_integrity.py` | PASS — 15 pisos/162 intactos | sim |
| 4 | Tríade no PR: CI head exato + ACR | required SUCCESS (incl. advisory `e2e-browser`); sem blocker | parcial (ACR) |
