# Evidence - 167 dm presence resync

Execução 2026-12-06 em worktree dedicada a partir de `github/dev@fb5723caf`. Superfície: UI de DM (Playwright). Sem display interativo nesta máquina: evidência = logs do runner + gates CLI (justificativa de dispensa de screenshot registrada aqui).

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| S1 | `bun run check`; `bun run lint`; `bun run test:unit -- --run --project server` | svelte-check 0/0; prettier+eslint exit 0; unit server 27 files/130 tests | PASS | terminal |
| S2 | seed-flow local porta 3100 | **BLOQUEADO**: a API não sobe contra o DB local `flora` porque ele contém as migrations `20261206000001/2` de sessões `impl/*` ativas (worktrees em `~/.cache/opencode-wt/`), ausentes no checkout. Não repeti a remoção de linhas do DB compartilhado (incidente do ciclo 165 registrado no INBOX da MDMV-Autonoma) e o seed hardcoda o DB `flora`. Venue equivalente: CI remota `e2e-browser` (S3). | BLOCKED (reason) | — |
| S3 | CI remota do PR: `e2e-browser` nos eventos push e pull_request no head exato | (a preencher no PR) | PENDENTE | gh |

Oportunidade de automação registrada: tornar o DB do seed configurável (env) para permitir e2e local isolado sem disputar o `flora` compartilhado.
