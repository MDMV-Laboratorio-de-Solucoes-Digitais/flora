# Evidence - 171

Ambiente: worktree `.specify/queue/worktrees/171-tasks-import-export`; PostgreSQL 18 descartável em `127.0.0.1:15435` (container `flora171-postgres`). Nenhum banco compartilhado foi tocado.

| Passo | Comando / ação | Saída observada | PASS/FAIL | Captura |
|---|---|---|---|---|
| E1 | `cargo fmt --all -- --check` | sem diff | PASS | terminal |
| E2 | `cargo clippy --workspace --all-targets -- -D warnings` | sem erros | PASS | terminal |
| E3 | `cargo test --workspace` | 185 passed / 127 ignored (13 suites) | PASS | terminal |
| E4 | `cargo test -p flora-tests 'contract::tasks::db::db_task_' -- --ignored --test-threads=1` (PG18) | 11 passed / 0 failed (2 novos: export CSV escopado; import cria válidas e reporta inválidas) | PASS | terminal |
| E5 | `python3 scripts/ci/check_gate_integrity.py` | PASS, 12 legs / 126 contratos | PASS | terminal |
| E6 | `bun run check` / `bun run lint` / `bun run test:unit -- --run --project server` | 0/0; exit 0; 132 testes | PASS | terminal |
| E7 | `e2e-browser` remoto nos dois eventos do PR | pendente | - | - |

## Notas

- O export foi provado escopado ao workspace/org (tarefa de outro workspace ausente) e com campo contendo vírgula citado corretamente.
- O import provou `imported=2`, `skipped=2`, status persistido e erros por linha.
- O parser CSV tem testes unitários de quoting, CRLF/BOM e aspas não fechadas.
