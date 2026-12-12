# Test roadmap — 221 aviso de sessões encerradas na troca de senha (spec 203)

- Escopo/IDs: spec 203 FR-001…004 (follow-up da spec 197) + abertura §3: item novo de INBOX (tirateima flake/logs) classificado dono alheio/SWE com adendo na triagem da Autonoma; zero PRs abertos.
- Pré-condições: worktree própria de `github/dev@ead96c25c`; PG18 descartável (db `flora`), API+preview locais, Chromium.
- Superfícies: browser real — settings com troca voluntária encerrando outra sessão.
- Rollback: revert do merge (só frontend; contrato inalterado).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | `bun run check && bun run lint` | 0 erros; lint PASS | sim |
| 2 | unit client+server | 33 / 153 passed (caso novo com contagem; sem contagem segue mensagem atual) | sim |
| 3 | `bun run test:e2e -- workspace-revoked-notice` (stack local) | 2 passed; aviso com `revoked: 1` visível + screenshot | sim |
| 4 | Sondas read-only prod | `ok=true` 7/7 | sim |
| 5 | Tríade no PR: CI head exato + ACR + screenshots antes/depois embutidos | required SUCCESS; sem blocker | parcial (ACR) |
