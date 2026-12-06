# Evidence - 167 dm presence resync

Execução 2026-12-06 em worktree dedicada a partir de `github/dev@fb5723caf`. Superfície: UI de DM (Playwright). Sem display interativo nesta máquina: evidência = logs do runner + gates CLI (justificativa de dispensa de screenshot registrada aqui).

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| S1 | `bun run check`; `bun run lint`; `bun run test:unit -- --run --project server` | svelte-check 0/0; prettier+eslint exit 0; unit server 27 files/130 tests | PASS | terminal |
| S2 | seed-flow local porta 3100 | **BLOQUEADO**: a API não sobe contra o DB local `flora` porque ele contém as migrations `20261206000001/2` de sessões `impl/*` ativas (worktrees em `~/.cache/opencode-wt/`), ausentes no checkout. Não repeti a remoção de linhas do DB compartilhado (incidente do ciclo 165 registrado no INBOX da MDMV-Autonoma) e o seed hardcoda o DB `flora`. Venue equivalente: CI remota `e2e-browser` (S3). | BLOCKED (reason) | — |
| S3 | CI remota do PR #604: `e2e-browser` nos eventos push e pull_request no head `66e538249` | SUCCESS nos dois (https://github.com/MDMV-Laboratorio-de-Solucoes-Digitais/flora/actions/runs/47709503585 e .../47709557933); required checks SUCCESS, CLEAN | PASS | gh |

Oportunidade de automação registrada: tornar o DB do seed configurável (env) para permitir e2e local isolado sem disputar o `flora` compartilhado.

## Round ACR 1 (2026-12-06)

Veredito: **sem blockers** (C0/H0/M3/L2). Disposições:

| Achado | Disposição |
|---|---|
| M-1: validate.md dizia e2e provado com S3 pendente | S3 agora registrado com os run IDs acima (PASS). |
| M-2: snapshot REST podia sobrescrever evento live mais novo | Corrigido: `presenceRequestSeq` monotônico — snapshot só aplica se nenhum evento/consulta mais nova chegou (`dms/+page.svelte`); evento live invalida consultas em voo. |
| M-3: e2e não força reconnect real (prova estatística) | Registrado como follow-up nomeado: e2e com `context.setOffline(true/false)` para reconexão real; a emissão do catchup já é coberta por `tests/unit/websocket.test.ts`. |
| L-1: guarda de seleção era pós-request | Corrigido: early return antes da requisição. |
| L-2: `.prettierignore` sem `playwright-report/` | Corrigido: `playwright-report/` e `test-results/` adicionados. |
