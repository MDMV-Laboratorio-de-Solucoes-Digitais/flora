# Test roadmap - 173

| # | Pré-condição | Ação | Resultado esperado | Superfície | Automatizável? |
|---|---|---|---|---|---|
| 1 | deps instaladas | `cargo fmt --all -- --check` | exit 0 | CLI | sim |
| 2 | deps instaladas | `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 | CLI | sim |
| 3 | deps instaladas | `cargo test --workspace` | 187 passed, 0 failed | CLI | sim |
| 4 | PostgreSQL 18 descartável | `cargo test -p flora-tests 'contract::tasks::db::db_task_import_csv' -- --ignored --test-threads=1` | 1/1 | CLI/DB | sim |
| 5 | base | `python3 scripts/ci/check_gate_integrity.py` | PASS, 128 | CLI | sim |
| 6 | PR aberto | `e2e-browser` nos dois eventos | SUCCESS | CI remota | sim (remoto) |

## Rollback

Reverter o merge.
