# Evidence — 213 401 de sessão expirada no form de senha (spec 195)

- Base: `github/dev@e42ff6052`; branch `fix/213-session-expired-ux`; data: 2026-12-11.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | Abertura: `gh pr list` + `gh pr view 806` + inventário git/ledger | 0 PRs abertos; #806 MERGED pelo SWE 2026-12-11T17:43:44Z (`93b33f926`); ledger 212 `done`+escalação; INBOX Autonoma sem delta; `impl/*` + `visual/154-157` preservadas intocadas | PASS |
| 0b | Pesquisa dos dois 401s no código (error.rs × extractors/auth.rs) | handler ⇒ JSON `invalid_credentials`; extractor ⇒ rejeição `(401, "Invalid or expired session")` texto puro — discriminação sem mudar backend | PASS |
| 1 | `bun install --frozen-lockfile && bun run check && bun run lint` | install OK (270 pacotes); svelte-check **0 errors 0 warnings**; prettier+eslint PASS | PASS |
| 2 | `bun run test:unit -- --run --project server` | **153 passed** (31 arquivos) | PASS |
| 3 | `bun run test:unit -- --run --project client` | **32 passed** (29 anteriores intactos, incl. regressão 401-credencial; +3 novos) | PASS |
| 4 | `bun run build` | adapter-node done | PASS |
| 5 | `python3 scripts/ci/check_gate_integrity.py` | `ok all 15 db contract floors intact (161 total)` | PASS |
| 6 | `check_endpoints.py` prod (1ª sonda web_root 0 transitório; retry) | `ok=true` 7/7 na nova tentativa [EV] | PASS |
| 7 | CI remoto + ACR no PR | [NV] até o PR | PENDING |

Nenhum incidente de implementação nesta rodada (primeira execução client já verde).
