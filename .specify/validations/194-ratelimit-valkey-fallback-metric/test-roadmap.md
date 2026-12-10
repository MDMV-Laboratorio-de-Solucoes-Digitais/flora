# Test roadmap — 194 rate-limit degraded-mode metric

- Slug: `194-ratelimit-valkey-fallback-metric`
- Head at execution: to be filled in `evidence.md`
- Scope: expose `flora_ratelimit_valkey_fallbacks_total` at `/metrics`, incremented once per Valkey error/timeout that arms the 5 s cooldown in the rate limiter. No limit, window, config, migration, or gate-floor change.

## Preconditions
- PostgreSQL 18+ available for any workspace test that needs it (not required for the focused unit tests).
- Rust toolchain 1.98.1 (workspace default).
- No Valkey required: the unit test exercises the failure bookkeeping directly; the real Valkey contract leg remains the `db-tests` ratelimit leg unchanged.

## Steps
| # | Action | Expected | Automatable |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | exit 0 | yes |
| 2 | `cargo test -p flora-api metrics` | all pass, including `flora_ratelimit_valkey_fallbacks_total` render and increment tests | yes |
| 3 | `cargo test -p flora-api rate_limit` | all pass, including cooldown+count and no-metrics tests | yes |
| 4 | `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 | yes |
| 5 | `python3 scripts/ci/check_gate_integrity.py` | PASS, 14 legs / 145 contracts (unchanged) | yes |
| 6 | `cargo test --workspace` | exit 0 (no DB contracts; ignored as before) | yes |
| 7 | Probe `/metrics` render unit path | body contains `# TYPE flora_ratelimit_valkey_fallbacks_total counter` and a numeric sample | yes |

## Rollback
Revert the merge commit; the metric is additive and has no runtime path dependency.

## Out of scope (blocked by design)
- Real Prometheus scrape of a deployed instance (`[NV]` — no environment in this cycle).
- Triggering a real Valkey outage in CI: the `ratelimit` DB leg keeps covering the healthy path; failure bookkeeping is unit-tested.
