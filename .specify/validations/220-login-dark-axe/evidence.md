# Evidence — 220 axe do login público e do dark mode (spec 202)

- Base: `github/dev@73ea0be95`; branch `feat/220-login-dark-axe`; data: 2026-12-12.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | Abertura: `gh pr list` + `gh pr view 819` + inventário git/ledger | 0 PRs abertos; #819 MERGED pelo SWE 2026-12-12T00:44:19Z (`8c155dd39` — pacote 217+218+219 em produção); INBOX Autonoma sem delta; `impl/*` + `visual/154-157` preservadas intocadas | PASS |
| 1 | `bun run check && bun run lint` | svelte-check **0 errors 0 warnings**; prettier+eslint PASS | PASS |
| 2 | `bun run test:e2e -- password-routes-a11y` (stack local) | **6 passed** (setup + 5 casos): `sem achados` em `/change-password`, `/settings (seção Senha)`, `/login`, `/change-password (dark mode)`, `/settings (seção Senha, dark mode)` | PASS |
| 3 | unit server + client | **153 passed** / **32 passed** | PASS |
| 4 | `check_endpoints.py` prod (1ª sonda web_root 0 transitório pós-deploy; retry) | `ok=true` 7/7 na nova tentativa [EV] | PASS |
| 5 | CI remoto + ACR no PR | [NV] até o PR (job advisory `e2e-browser` executa o spec estendido) | PENDING |

Nenhum incidente nesta rodada (primeira execução local já verde nas 5 auditorias).
- Rodada remota 1 (CI, job advisory): os 5 casos do spec passaram, mas `seed-flow` (429 no reload de arquivos) e `workspace-export` (preso no select-org) falharam — volume acumulado na janela de 100 req/min/IP com os casos novos antes deles. Correção estrutural: dark fundido nas visitas light (sem reload) e arquivo renomeado para `workspace-password-routes-a11y.e2e.ts` (ordena por último, após seed-flow/workspace-export); reexecução local do arquivo renomeado: **4 passed** com os 5 sumários limpos. Nenhum limite de gate alterado.
- Rodada remota 2 (CI, head `ad1ca829d`): seed-flow/workspace-export/workspace-import passaram, mas o caso settings do nosso spec falhou com color-contrast — o workspace-import (penúltimo) rotaciona o jti mintado ao auto-selecionar, e sem re-seed os managers responderam 401 → overlay de lockSession escureceu a seção no axe. Correção: `reseedAliceSession()` no início do caso settings (padrão workspace-export). Reexecução local da cadeia na ordem do runner (export → import → password): **6 passed**, 5 sumários limpos.
