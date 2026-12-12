# Evidence — 215 eventos de auditoria de autenticação (spec 197)

- Base: `github/dev@86bcb2b99`; branch `feat/215-auth-audit`; data: 2026-12-11.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | Abertura: `gh pr list` + `gh pr view 812` + inventário git/ledger | 1 PR aberto: #812 (base `main`, required verdes) → fila do SWE, drenado intocado; #809 já mergeado pelo SWE antes (`main=a981a3160`); ledger 214 `done`+escalação; INBOX Autonoma sem delta; `impl/*` + `visual/154-157` preservadas intocadas | PASS |
| 0b | Histórico do job `e2e-browser` (6 runs recentes) | medianas ~11m success; 1 cancelamento por timeout (35m, sem step falho) no #812 — sem base para tuning de timeout (enfraquecimento-adjacente proibido); candidato descartado com dados | PASS |
| 1 | Leg `contract::auth::db_` em PG18 fresco | **31 passed / 0 failed** (assert novo `revoked_sessions == 1` no contrato da spec 193; anti-oracle do login intacto) | PASS |
| 2 | `cargo test --workspace` | exit 0, 0 FAILED | PASS |
| 3 | `cargo fmt --all -- --check`; clippy `-D warnings`; `check_gate_integrity.py` | PASS; PASS (exit 0); PASS — `all 15 db contract floors intact (161 total)` | PASS |
| 4 | `check_endpoints.py` prod (1ª sonda web 0 transitório; retry) | `ok=true` 7/7 na nova tentativa [EV] | PASS |
| 5 | CI remoto + ACR no PR | [NV] até o PR | PENDING |

Nota de evidência: os eventos `tracing::info!` são verificados por inspeção do diff (campos primitivos, sem e-mail/senha/hash); a prova executável do ciclo é o campo `revoked_sessions` asseverado no contrato. Nenhum incidente de implementação nesta rodada.
