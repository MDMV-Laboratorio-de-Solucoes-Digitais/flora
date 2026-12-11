# Test roadmap — 213 401 de sessão expirada no form de senha (spec 195, bugfix)

- Escopo/IDs: spec 195 FR-001…005 (comportamento preservado declarado no intake: 401 `invalid_credentials` segue "senha atual incorreta") + abertura §3 sem drenagem dev (0 PRs; #806 já mergeado pelo SWE).
- Pré-condições: worktree própria de `github/dev@e42ff6052`; Chromium p/ projeto client.
- Superfícies: browser (componentes) — form compartilhado nas duas superfícies + mensagem no login.
- Rollback: revert do merge (só frontend; nenhum formato de fio muda).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `bun install --frozen-lockfile && bun run check && bun run lint` | 0 erros; lint PASS | sim |
| 2 | `bun run test:unit -- --run --project server` | 153 passed | sim |
| 3 | `bun run test:unit -- --run --project client` | 32 passed (29 anteriores intactos + 3 novos: sessão texto-puro nas 2 superfícies, mensagem no login) | sim |
| 4 | `bun run build` | build OK | sim |
| 5 | `python3 scripts/ci/check_gate_integrity.py` | PASS (161 pisos intactos) | sim |
| 6 | Sondas read-only prod | `ok=true` 7/7 | sim |
| 7 | Tríade no PR: CI head exato + ACR | required SUCCESS; sem blocker | parcial (ACR) |
