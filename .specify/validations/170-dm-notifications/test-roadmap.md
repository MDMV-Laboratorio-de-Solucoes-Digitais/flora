# Test roadmap - 170

| # | Pré-condição | Ação | Resultado esperado | Superfície | Automatizável? |
|---|---|---|---|---|---|
| 1 | deps instaladas | `cargo fmt --all -- --check` | exit 0 | CLI | sim |
| 2 | deps instaladas | `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 | CLI | sim |
| 3 | deps instaladas | `cargo test --workspace` | unit/integração verdes; contratos DB ignorados | CLI | sim |
| 4 | PostgreSQL 18 descartável | `cargo test -p flora-tests 'contract::dms::db_' -- --ignored --test-threads=1` | 23/23 (inclui o contrato novo) | CLI/DB | sim |
| 5 | base | `python3 scripts/ci/check_gate_integrity.py` | PASS, 124 contratos | CLI | sim |
| 6 | deps frontend | `bun run check`, `bun run lint`, `bun run test:unit -- --run --project server` | 0/0, exit 0, 132 testes | CLI | sim |
| 7 | PR aberto | `e2e-browser` nos dois eventos | SUCCESS | CI remota | sim (remoto) |

## Rollback

Reverter o merge; a migração do CHECK pode permanecer aceitando um tipo sem uso.
