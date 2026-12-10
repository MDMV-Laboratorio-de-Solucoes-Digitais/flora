# Evidence — 197 BF-06 wildcard expiry

- Worktree: `.specify/queue/worktrees/197-bf06`
- Branch: `fix/197-wildcard-expiry`
- Base: `github/dev` `94c0f67e5`
- Date: 2026-12-10

| # | Command / action | Observed output | Result |
|---|---|---|---|
| 1 | `cargo test -p flora-core --lib bootstrap` | `11 passed; 0 failed` (incl. `wildcard_selector_is_rejected_after_adr_expiry`, `exact_email_recovery_remains_valid_after_adr_expiry`) | PASS |
| 2 | `cargo +1.98.1 clippy --workspace --all-targets -- -D warnings` | `Finished dev profile` (exit 0) | PASS |
| 3 | `cargo fmt --all -- --check` | exit 0 | PASS |
| 4 | `python3 scripts/ci/check_gate_integrity.py` | `all 15 db contract floors intact (156 total)` | PASS |
| 5 | DB contracts on fresh PG18 (`flora_197`): `contract::auth::db_` | `28 passed` | PASS |
| 6 | DB contracts: `contract::bootstrap::` | `13 passed` | PASS |
| 7 | `cargo test --workspace` | `208 passed, 169 ignored (13 suites)` | PASS |

## Notes
- The pinned 1.98.1 clippy found an unused import/variable left by the contract rewrite; both removed/renamed and clippy re-ran green.
- `[NV]`: removal of the bootstrap env vars in production/staging (operator action); remote CI on the PR head.
