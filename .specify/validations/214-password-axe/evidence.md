# Evidence — 214 axe nas rotas de senha (spec 196)

- Base: `github/dev@a6b9eb620`; branch `feat/214-password-axe`; data: 2026-12-11.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | Abertura: `gh pr list` + `gh pr view 809` + inventário git/ledger | 0 PRs abertos; #809 MERGED pelo SWE 2026-12-11T18:28:23Z (`a981a3160`); ledger 213 `done`+escalação; INBOX Autonoma sem delta; `impl/*` + `visual/154-157` preservadas intocadas | PASS |
| 0b | `grep auditAccessibility` no seed-flow (19 chamadas) | estima-se que nenhuma visita `/change-password` nem vê a seção Senha (authMethod ausente no mint) — falso-negativo confirmado por leitura | PASS |
| 1 | `bun run check && bun run lint` | svelte-check **0 errors 0 warnings**; prettier+eslint PASS | PASS |
| 2 | `bun run test:e2e -- password-routes-a11y` (API+preview locais da worktree, PG18 descartável db `flora`, PGPORT=15433) | **3 passed** (setup + 2 casos, 16.5s); log: `WCAG 2.2 AA em /change-password: sem achados` e `WCAG 2.2 AA em /settings (seção Senha): sem achados` | PASS |
| 3 | unit server + client | **153 passed** / **32 passed** (regressão, código de produto intocado) | PASS |
| 4 | `python3 scripts/ci/check_gate_integrity.py` | `ok all 15 db contract floors intact (161 total)` | PASS |
| 5 | `check_endpoints.py` prod na abertura | `ok=true` 7/7 na 1ª sonda | PASS |
| 6 | CI remoto + ACR no PR | [NV] até o PR (job `e2e-browser` é advisory; resultado dele no PR é a prova remota) | PENDING |

Incidente registrado: a 1ª execução local falhou no caso forçado — `CardTitle` do design system é `div` sem role heading, então o predicado por heading não achou o elemento (o snapshot ARIA do erro mostrava o form renderizado). Predicado trocado para o campo `#currentPassword` visível; reexecução verde nas duas superfícies, zero violações de axe — nenhuma mudança de produto foi necessária.
