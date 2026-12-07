# Test roadmap - 172

| # | Pré-condição | Ação | Resultado esperado | Superfície | Automatizável? |
|---|---|---|---|---|---|
| 1 | deps instaladas | `cargo fmt --all -- --check` | exit 0 | CLI | sim |
| 2 | deps instaladas | `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 | CLI | sim |
| 3 | deps instaladas | `cargo test --workspace` | verdes; contratos DB ignorados | CLI | sim |
| 4 | PostgreSQL 18 descartável | `cargo test -p flora-tests 'contract::notes::db::db_' -- --ignored --test-threads=1` | 2/2 | CLI/DB | sim |
| 5 | base | `python3 scripts/ci/check_gate_integrity.py` | PASS, 13 legs / 128 | CLI | sim |
| 6 | deps frontend | `bun run check`, `bun run lint`, `bun run test:unit -- --run --project server` | 0/0, exit 0, 134 testes | CLI | sim |
| 7 | PR aberto | `e2e-browser` nos dois eventos | SUCCESS | CI remota | sim (remoto) |

## Rollback

Reverter o merge; a migração da tabela `notes` pode permanecer sem uso.
