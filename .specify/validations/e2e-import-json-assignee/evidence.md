# Evidence — e2e-import-json-assignee

**Data:** 2026-12-29 · **Worktree:** `.specify/queue/worktrees/e2e-import-json-assignee` · **Branch:** `fix/e2e-import-json-assignee` · **Base:** `origin/dev@16c4ccd90`

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | Leitura do artefato `playwright-report` (id 18124100085) do run 52468416336 | Snapshot da página falha com `alert: Muitas tentativas. Aguarde um momento e tente novamente.`, `status: 2 tarefa(s) importada(s), 0 ignorada(s).` e quadro sem `import assignee e2e 3faa9121`; `getByText` timeout 5 s | CAUSA RAIZ `[EV]` |
| 2 | `playwright test tests/e2e/workspace-import-json.e2e.ts` (isolado, pré-fix) | `4 passed (1.5m)` — isolado não reproduz a taxa da suíte | PASS |
| 3 | `prettier --write` + `eslint tests/e2e/workspace-import-json.e2e.ts` | prettier ok; eslint rc 0 | PASS |
| 4 | `bun run check` | `0 errors and 1 warning` (warning legado `{@const}` em `MemberManager.svelte`) | PASS |
| 5 | `playwright test tests/e2e/workspace-import-json.e2e.ts` (isolado, pós-fix) | `4 passed (32.7s)` | PASS |
| 6 | `playwright test` (suíte completa local, 2 execuções, API+preview reais, PG18 descartável) | Exec. 1: testes 14–16 passaram (teste 15 antes vermelho no CI); 19 passed, 2 falhas locais por backpressure do pipe de log do servidor. Exec. 2 (servidores `nohup` em arquivo): testes 14–16 passaram; 18 passed / 1 failed só `seed-flow.e2e.ts` estourando timeout 600 s em host local lento | PASS (alvo) / falhas locais fora do escopo |
| 7 | `bun run lint` (completo) | prettier ok; `eslint .` expirou 280 s por contenção do host (target do arquivo rc 0; CI roda o lint completo) | `[NV]` local / CI |
| 8 | CI remoto no PR (`ci-gate`, `rust-gate`, `e2e-browser` advisory, `e2e-browser` nos 21 testes) | observado ao vivo após abrir o PR (babysitter) | `[NV]` aqui — ver relatório/ledger/PR |
| 9 | ACR independente (contexto limpo) | parecer registrado no PR/ledger | `[NV]` aqui — ver relatório/ledger/PR |
| 10 | Merge em `dev` + re-babysit de `#996` | head atualizado e checks observados ao vivo | `[NV]` aqui — ver relatório/ledger/PR |

**Arquivo de código alterado:** somente `apps/frontend/tests/e2e/workspace-import-json.e2e.ts` (+22/−3). Sem alteração em `apps/frontend/src`, backend, migrations, workflows, floors ou dependências.
