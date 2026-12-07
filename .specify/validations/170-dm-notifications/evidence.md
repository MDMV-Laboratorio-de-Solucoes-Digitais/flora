# Evidence - 170

Ambiente: worktree `.specify/queue/worktrees/170-dm-notifications`; PostgreSQL 18 descartável em `127.0.0.1:15435` (container `flora170-postgres`). Nenhum banco compartilhado foi tocado.

| Passo | Comando / ação | Saída observada | PASS/FAIL | Captura |
|---|---|---|---|---|
| E1 | `cargo fmt --all -- --check` | sem diff | PASS | terminal |
| E2 | `cargo clippy --workspace --all-targets -- -D warnings` | sem erros | PASS | terminal |
| E3 | `cargo test --workspace` | 180 passed / 125 ignored (13 suites) | PASS | terminal |
| E4 | `cargo test -p flora-tests 'contract::dms::db_' -- --ignored --test-threads=1` (PG18) | 23 passed / 0 failed (contrato novo incluso) | PASS | terminal |
| E5 | `python3 scripts/ci/check_gate_integrity.py` | PASS, 12 legs / 124 contratos | PASS | terminal |
| E6 | `bun run check` / `bun run lint` / `bun run test:unit -- --run --project server` | 0/0; exit 0; 132 testes | PASS | terminal |
| E7 | `e2e-browser` remoto nos dois eventos do PR | pendente | - | - |

## Notas

- O contrato novo prova: uma não lida `DirectMessage` com `target_id = conversation_id` e `target_url = /dms`; dedup na segunda mensagem; nenhuma para o autor; nova não lida depois de marcar lidas.
- O teste unitário de `notifications.ts` foi atualizado porque `/dms` passou a ser um prefixo interno seguro.
