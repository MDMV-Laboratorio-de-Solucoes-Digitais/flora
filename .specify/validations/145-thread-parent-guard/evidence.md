# Evidence - 145: Validação do pai de thread

- **Data**: 2026-12-02 · **Ambiente**: worktree `145-thread-parent-guard` sobre `github/dev` (`f7201449f9`); Postgres 18 descartável em `127.0.0.1:15442`; toolchain 1.98.1.
- **Superfície**: HTTP (sem UI nova); prova determinística por contratos DB-gated.

| Passo | Ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | exit 0 | PASS |
| 2 | `cargo test -p flora-tests 'db_reply_thread_id' -- --ignored --test-threads=1` | `5 passed, 132 filtered out` | PASS |
| 3 | `cargo test -p flora-tests 'contract::messaging::db_' -- --ignored --test-threads=1` | `11 passed, 126 filtered out` (6 antigos + 5 novos) | PASS |
| 4 | `python3 scripts/ci/check_gate_integrity.py` | `PASS`, `all 11 db contract floors intact (101 total)` | PASS |
| 5 | `cargo clippy -p flora-api -p flora-tests --all-targets -- -D warnings` | exit 0 (apenas avisos de manifesto pré-existentes) | ver CI |

Sonda HTTP: os cinco contratos exercitam o router real com JWT e verificam **422** e `COUNT(*) = 0` (cross-org, outro canal, resposta aninhada, pai inexistente, pai soft-deleted). O caminho WebSocket (`persist_ws_message_in_tx`) usa o mesmo helper `validate_thread_parent_in_tx`, com erro WS `INVALID_THREAD`; o harness de contratos WS atual só cobre handshake, então esse caminho é verificado por leitura de código e compartilhamento do helper.

## Limitações

- Sem UI nova; navegador não se aplica.
- CI remoto: `[NV]` até observação ao vivo no PR.
