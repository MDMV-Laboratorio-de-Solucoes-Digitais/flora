# Test roadmap — 216 concurrent quota proof

Scope: FR-001…FR-005. Venue: disposable PostgreSQL 18.7 (tmpfs container, fresh DB `flora_verify_214`, host port 55432), in-process HTTP router (no server process). No production/staging system touched.

| # | Step | Expected | Automatable |
|---|---|---|---|
| 1 | `cargo test -p flora-tests 'contract::files::db_' -- --ignored --test-threads=1` | 10 passed / 0 failed (incl. new `db_quota_concurrent_uploads_serialize`) | yes |
| 2 | In-contract rounds: 4 simultaneous 6-byte uploads vs 10-byte quota, ×3 fresh tenants | exactly one 201 and three 413 `file_too_large` per round; 1 persisted item; 1 blob; 0 `.tmp` orphans | yes |
| 3 | `python3 scripts/ci/check_gate_integrity.py` | PASS (15 legs / 169 floors) | yes |
| 4 | `cargo fmt --check` + clippy `-D warnings` on touched crates | clean | yes |

Rollback: remove the contract and revert both floor edits (9→10) — test-only change, no runtime surface.
