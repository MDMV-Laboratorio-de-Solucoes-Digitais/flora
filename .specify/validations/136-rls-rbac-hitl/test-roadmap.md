# Test Roadmap — 136: rbac e hitl na transação tenant (RLS Fase 0h)

1. `cargo fmt --all -- --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo deny check bans licenses sources`
4. `cargo test --workspace`
5. `python3 scripts/ci/check_gate_integrity.py` (`11 legs / 93 total`)
6. `cargo test -p flora-tests 'contract::rbac::db::db_' -- --ignored --test-threads=1` (`6 passed`)
7. `cargo test -p flora-tests 'contract::hitl::db::db_' -- --ignored --test-threads=1` (`3 passed`)
8. Prova RLS + mutação em PG18 descartável (`roles` e `memberships`: cenários i–vi).
