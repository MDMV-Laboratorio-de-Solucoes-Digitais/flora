# Test roadmap — 197 BF-06 wildcard expiry

- Slug: `197-bf06-wildcard-expiry`
- Scope: enforce ADR-0007 expiry (2026-11-29) in code. `*` is rejected after that date in config validation and in the password-login wildcard branch; exact-email recovery is unchanged. No floors change (15 legs / 156).
- Preconditions: PostgreSQL 18 for DB contracts; Rust 1.98.1 pinned toolchain for clippy.

| # | Action | Expected | Automatable |
|---|---|---|---|
| 1 | `cargo test -p flora-core config::bootstrap` | pre-expiry wildcard accepted; post-expiry rejected; exact email accepted after expiry | yes |
| 2 | `cargo +1.98.1 clippy --workspace --all-targets -- -D warnings` | exit 0 | yes |
| 3 | `cargo fmt --all -- --check` | exit 0 | yes |
| 4 | `python3 scripts/ci/check_gate_integrity.py` | PASS 15 legs / 156 | yes |
| 5 | DB contracts auth + bootstrap on fresh PG18 | auth 28 passed; bootstrap 13 passed (wildcard cases now assert expired behavior) | yes |
| 6 | `cargo test --workspace` | exit 0 | yes |

Rollback: revert the merge commit; the exact-email recovery path is untouched.
