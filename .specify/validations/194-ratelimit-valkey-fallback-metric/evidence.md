# Evidence — 194 rate-limit degraded-mode metric

- Worktree: `.specify/queue/worktrees/194-ratelimit-metric`
- Branch: `feature/194-ratelimit-valkey-fallback-metric`
- Base: `github/dev` `34f5cec58`
- Head at execution: code commit `e2e79005f` (evidence recorded after the gate run on that tree)
- Date: 2026-12-10

| # | Command / action | Observed output | Result |
|---|---|---|---|
| 1 | `cargo test -p flora-api middleware::metrics` | `7 passed, 86 filtered out (2 suites, 0.00s)` | PASS |
| 2 | `cargo test -p flora-api middleware::rate_limit` | `26 passed, 67 filtered out (2 suites, 0.01s)` | PASS |
| 3 | `cargo fmt --all -- --check` | exit 0 | PASS |
| 4 | `python3 scripts/ci/check_gate_integrity.py` | `gate-integrity: PASS ... all 14 db contract floors intact (145 total)` | PASS |
| 5 | `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 (CLIPPY_RC:0) | PASS |
| 6 | `cargo test --workspace` | `201 passed, 158 ignored (13 suites, 10.52s)` | PASS |
| 7 | Render probe via unit test (`# TYPE flora_ratelimit_valkey_fallbacks_total counter` + exact sample) | covered by #1 (`ratelimit_fallback_counter_increments_and_renders_exact_value`) | PASS |

## Notes
- First run of the new tests failed with `this functionality requires a Tokio context` because `PgPool::connect_lazy` was called from sync `#[test]`; converted both to `#[tokio::test]` and re-ran green. This is a test-harness fix, not a production path change.
- No Valkey/DB was required for these unit tests; the existing `db-tests` ratelimit leg keeps covering the healthy Valkey path.
- `[NV]`: real Prometheus scrape of a deployed instance; triggering a real Valkey outage in CI.
