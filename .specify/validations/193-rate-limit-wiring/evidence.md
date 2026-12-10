# Evidence — 193 rate-limit wiring

- **Head verified:** `feature/193-rate-limit-wiring` @ `557610e35` (final head for the PR; base `github/dev@501407e20`).
- **Host:** local Linux; `cargo +1.98.1` (repo/CI pin) for the final run, Valkey 8 (`floraaudit012-valkey-1`, `127.0.0.1:16379`).
- **Date:** 2026-12-10.

| Step | Command / action | Observed | Result |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | `fmt_rc=0` | PASS |
| 2 | `cargo +1.98.1 clippy --workspace --all-targets -- -D warnings` | `clippy_1981_rc=0` (7m09s, cold 1.98.1 artifacts) | PASS |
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

- Unit coverage: `cargo +1.98.1 test -p flora-api middleware::rate_limit --lib` → `24 passed, 0 failed` (adds cleanup/window, prune-threshold and cooldown regression tests).
- ACR round 1: `CORRECT`, C0/H1/M3/L5 (H1 = unbounded Valkey latency on outage).
  Remediated with `VALKEY_CHECK_TIMEOUT` (100 ms) + `VALKEY_COOLDOWN` (5 s).
- ACR round 2 on `557610e35`: `CORRECT`, C0/H0/M3/L7; remaining findings are
  advisory (cooldown not exercised through `check_rate_limit`; no degraded
  metric; wiring test absent; slow-Valkey threshold). Fixed the doc claims it
  flagged; the rest is recorded as follow-up, per the advisory rule.
- The new CI leg runs in the existing `db-tests` job with a `valkey/valkey:8-alpine` service; the `run_leg` helper fails closed when `VALKEY_URL` is missing.
- No migration, no schema change, no change to limits or windows.
