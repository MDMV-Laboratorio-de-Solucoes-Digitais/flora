# Test Roadmap - 145: Validação do pai de thread

- **Escopo**: FR-001..FR-004. **Superfície**: HTTP (sem UI nova).
- **Pré-condições**: Postgres 18 em `127.0.0.1:15442`; `FLORA_DATABASE__POSTGRES_URL` + `DATABASE_URL`; toolchain 1.98.1.

| # | Ação | Esperado | Automatizável |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | limpo | sim |
| 2 | `cargo clippy -p flora-api -p flora-tests --all-targets -- -D warnings` | limpo | sim |
| 3 | `cargo test -p flora-tests 'db_reply_thread_id' -- --ignored --test-threads=1` | 5/5 passam | sim |
| 4 | `python3 scripts/ci/check_gate_integrity.py` | PASS, messaging 11/101 | sim |
| 5 | Sonda HTTP: reply inexistente/soft-deleted/cross-org/outro canal/aninhada | 422 e sem linha | sim (contratos) |
| 6 | Regressão: reply válido | 201 | sim (contrato existente) |

- **Rollback**: revert do merge em `dev`.
