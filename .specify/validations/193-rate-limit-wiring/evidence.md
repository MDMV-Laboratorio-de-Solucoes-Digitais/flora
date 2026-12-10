# Evidence — 193 rate-limit wiring

- **Head verified:** `feature/193-rate-limit-wiring` @ `501407e20` + working tree (commit SHAs below as each file lands; PR records the final head).
- **Host:** local Linux, Rust 1.100.0 toolchain, Valkey 8 (`floraaudit012-valkey-1`, `127.0.0.1:16379`).
- **Date:** 2026-12-10.

| Step | Command / action | Observed | Result |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | `fmt_rc=0` | PASS |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` | `CLIPPY_RC=0` | PASS |
| 3 | `cargo test --workspace` | `TEST_RC=0`; flora-tests: `40 passed; 0 failed; 157 ignored` | PASS |
| 4 | `cargo deny check bans licenses sources` | `bans ok, licenses ok, sources ok` (`DENY_RC=0`) | PASS |
| 5 | `VALKEY_URL=redis://127.0.0.1:16379 cargo test -p flora-tests 'contract::ratelimit::db_' -- --ignored --test-threads=1` | `3 passed; 0 failed` in 1.22s | PASS |
| 6 | Same filter without `VALKEY_URL` | `NOENV_RC=101`, `Error: VALKEY_URL must be set for contract::ratelimit` | PASS (fail-closed) |
| 7 | `python3 scripts/ci/check_gate_integrity.py` | `gate-integrity: PASS`, `all 14 db contract floors intact (145 total)` | PASS |
| 8 | `python3 scripts/ci/check_deploy_workflows.py` + `--self-test` | both `PASS` | PASS |
| 9 | `docker exec floraaudit012-valkey-1 valkey-cli --scan --pattern 'ratelimit:test:*'` after step 5 | `0` leftover keys; TTL assertions inside the test (`TTL in 1..=60`) | PASS |
| 10 | API end-to-end with Valkey enabled (manual start) | `[NV]` in this session — CI leg covers the Redis path; live API smoke with `FLORA_MESSAGING__ENABLED=true` left to the PR babysitter | NV |
| 11 | ACR round 1 (independent) | Verdict `CORRECT`, H1: no timeout/breaker on the Valkey path | Fixed: 100 ms timeout + 5 s cooldown + degraded test |
| 12 | `cargo test -p flora-api middleware::rate_limit --lib` after the fix | unit suite green (includes the cooldown test) | PASS |

## Notes

- Unit coverage: `cargo test -p flora-api middleware::rate_limit --lib` → `23 passed, 0 failed` (adds cleanup/window and bucket-cap regression tests).
- ACR round 1 high finding (unbounded Valkey latency during an outage) is
  addressed by `VALKEY_CHECK_TIMEOUT` + `VALKEY_COOLDOWN`; the fixed-vs-sliding
  window difference and the prune-threshold wording are documented in ADR-0009.
- The new CI leg runs in the existing `db-tests` job with a `valkey/valkey:8-alpine` service; the `run_leg` helper fails closed when `VALKEY_URL` is missing.
- No migration, no schema change, no change to limits or windows.
