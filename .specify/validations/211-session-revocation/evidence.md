# Evidence — 211 revogação de sessões na troca de senha (spec 193)

- Base: `github/dev@d464b18b2`; branch `feat/211-session-revocation`; data: 2026-12-11.

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 0 | Abertura: `gh pr list` + `gh pr view 800` + inventário git/ledger | 0 PRs abertos; #800 MERGED pelo SWE 2026-12-11T15:54:52Z (`0192fbae4`); ledger 210 `done`+escalação; INBOX Autonoma sem delta desde o 210; `impl/*` + `visual/154-157` preservados intocados | PASS |
| 1 | Leg `contract::auth::db_` em PG18 fresco | **31 passed / 0 failed** (incl. novo `db_password_change_revokes_other_sessions`: sessão alheia 401 no refresh, atual 200, 1 ativa; CAS velho recusado sem gravar) | PASS |
| 2 | `cargo test --workspace` | exit 0 (todas as suítes não-DB ok, 0 FAILED) | PASS |
| 3 | `cargo fmt --all -- --check`; clippy `-D warnings`; `check_gate_integrity.py` | PASS; PASS (exit 0, 0 errors); PASS — `all 15 db contract floors intact (161 total)` | PASS |
| 4 | `check_endpoints.py` prod (1ª tentativa web_root 0 transitório; retry) | `ok=true` 7/7 na nova tentativa [EV] | PASS |
| 5 | CI remoto + ACR no PR | [NV] até o PR | PENDING |

Incidente de implementação registrado: a 1ª rodada do clippy pegou o teste novo com 118/100 linhas e nome similar a `state` — bloco CAS extraído para helper `assert_replace_password_hash_cas` e `stale`→`stale_swap`; clippy exit 0 e contratos reexecutados verdes (2 passed no filtro `db_password_change`).
