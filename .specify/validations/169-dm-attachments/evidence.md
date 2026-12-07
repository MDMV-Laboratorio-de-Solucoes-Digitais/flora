# Evidence - 169

Ambiente: worktree `.specify/queue/worktrees/169-dm-attachments`; PostgreSQL 18 descartável em `127.0.0.1:15435` (container `flora169-postgres`); storage em `/tmp/opencode/flora-contract-storage`. Nenhum banco compartilhado foi tocado.

| Passo | Comando / ação | Saída observada | PASS/FAIL | Captura |
|---|---|---|---|---|
| E1 | `cargo fmt --all -- --check` | sem diff | PASS | terminal |
| E2 | `cargo clippy --workspace --all-targets -- -D warnings` | sem erros | PASS | terminal |
| E3 | `cargo test --workspace` | 180 passed / 124 ignored (13 suites) | PASS | terminal |
| E4 | `cargo test -p flora-tests 'contract::dms::db_' -- --ignored --test-threads=1` (PG18) | 22 passed / 0 failed (2 novos de anexo) | PASS | terminal |
| E5 | `python3 scripts/ci/check_gate_integrity.py` | PASS, 12 legs / 123 contratos | PASS | terminal |
| E6 | `bun run check` / `bun run lint` / `bun run test:unit -- --run --project server` | 0/0; exit 0; 27 arquivos / 132 testes | PASS | terminal |
| E7 | `e2e-browser` remoto nos dois eventos do PR | pendente | - | - |

## Notas

- Os dois contratos novos cobrem upload/listagem/download com autorização e substituição + limpeza no delete.
- O e2e local não foi reexecutado neste ciclo; o fluxo `/dms` existente é coberto pelo job remoto advisory e não foi alterado.
