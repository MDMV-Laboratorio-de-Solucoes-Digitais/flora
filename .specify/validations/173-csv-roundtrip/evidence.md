# Evidence - 173

Ambiente: worktree `.specify/queue/worktrees/173-csv-roundtrip`; PostgreSQL 18 descartável em `127.0.0.1:15435`. Nenhum banco compartilhado foi tocado.

| Passo | Comando / ação | Saída observada | PASS/FAIL | Captura |
|---|---|---|---|---|
| E1 | `cargo fmt --all -- --check` | sem diff | PASS | terminal |
| E2 | `cargo clippy --workspace --all-targets -- -D warnings` | sem erros | PASS | terminal |
| E3 | `cargo test --workspace` | 187 passed / 129 ignored, 0 failed | PASS | terminal |
| E4 | `cargo test -p flora-tests 'contract::tasks::db::db_task_import_csv' -- --ignored` (PG18) | 1 passed (inclui `'=SUM(A1)` → `=SUM(A1)`) | PASS | terminal |
| E5 | `check_gate_integrity.py` | PASS, 13 legs / 128 (sem mudança de piso) | PASS | terminal |
| E6 | `e2e-browser` remoto no PR | pendente | - | - |

## Notas

- O par `neutralize_formula`/`restore_formula` é simétrico para todos os prefixos tratados; `'texto` permanece `'texto`.
- Limitação documentada: um título legítimo `'=x` é restaurado como `=x`.
