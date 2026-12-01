# Evidência — ciclo 136: rbac e hitl na transação tenant (RLS Fase 0h)

**Data de execução**: 2026-12-01 (UTC) · **Branch**: `feature/136-rls-rbac-hitl` · **DB**: PostgreSQL 18 descartável (`127.0.0.1:15442`), removido ao final.

| # | Ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | RC 0 | PASS |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` | RC 0 (0 warnings/errors) | PASS |
| 3 | `cargo deny check bans licenses sources` | `bans ok, licenses ok, sources ok`; RC 0 | PASS |
| 4 | `cargo test --workspace` | Unit/integration tests passed; RC 0 | PASS |
| 5 | `contract::rbac::db::db_` | **6 passed, 0 failed** | PASS |
| 6 | `contract::hitl::db::db_` | **3 passed, 0 failed** | PASS |
| 7 | `python3 scripts/ci/check_gate_integrity.py` | `PASS` (`11 legs / 93 pisos`) | PASS |
| 8 | Prova RLS PG18 descartável (`flora_rls_136`) | (i) 1/1; (ii) 0/0; (iii) 1/0/0; (iv) 1/1; (v) 0/0; (vi) `EMPTY`; `DROP DATABASE` | PASS |
