# Test Roadmap — 138: Fechamento Fase 0 RLS (`org`, `websocket`, `select_organization`)

1. `cargo fmt --all -- --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo deny check bans licenses sources`
4. `cargo test --workspace`
5. `python3 scripts/ci/check_gate_integrity.py` (`11 legs / 93 total`)
6. `python3 scripts/ci/check_deploy_workflows.py --self-test`
7. `cargo test -p flora-tests 'contract::websocket::db_' -- --ignored --test-threads=1` (`9 passed`)
8. `cargo test -p flora-tests 'contract::auth::db_' -- --ignored --test-threads=1` (`25 passed`)
9. Prova PG18 descartável (`flora_rls_138`) nas **9 tabelas tenant diretas + `organizations`** (cenários i–vi).
