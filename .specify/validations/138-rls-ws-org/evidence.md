# Evidência — ciclo 138: Fechamento Fase 0 RLS (`org`, `websocket`, `select_organization`)

**Data de execução**: 2026-12-01 (UTC) · **Branch**: `feature/138-rls-ws-org` · **DB**: PostgreSQL 18 descartável (`127.0.0.1:15442`), removido ao final.

| # | Ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | RC 0 | PASS |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` | RC 0 | PASS |
| 3 | `cargo deny check bans licenses sources` | `bans ok, licenses ok, sources ok`; RC 0 | PASS |
| 4 | `cargo test --workspace` | Unit/integration tests passed; RC 0 | PASS |
| 5 | `python3 scripts/ci/check_gate_integrity.py` | `PASS` (`11 legs / 93 pisos`) | PASS |
| 6 | `python3 scripts/ci/check_deploy_workflows.py --self-test` | `PASS` | PASS |
| 7 | `contract::websocket::db_` | **9 passed, 0 failed** | PASS |
| 8 | `contract::auth::db_` | **25 passed, 0 failed** | PASS |
| 9 | Prova PG18 descartável (`flora_rls_138`, 9 tabelas tenant + `organizations`) | (i) `10`; (ii) `0`; (iii) `0`; (iv) `1`; (v) `0`; (vi) `EMPTY`; `DROP DATABASE` | PASS |
