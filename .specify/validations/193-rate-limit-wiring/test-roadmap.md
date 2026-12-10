# Test roadmap — 193 rate-limit wiring

- **Slug:** `193-rate-limit-wiring`
- **Type:** IMPLEMENTAÇÃO + CORREÇÃO (rate limiting topology/wiring, `RATE-01`)
- **Base:** `github/dev@501407e20`
- **Contribui para:** fechar Seed v0.1 — "rate-limit topology/wiring definido"

## Preconditions

- Rust 1.98.1 + PostgreSQL 18 not required for the unit slice.
- Valkey 8 reachable for the contract slice:
  `docker compose --profile realtime up -d valkey` (or `VALKEY_URL` pointing at
  any Valkey/Redis 7+ instance).
- Export `VALKEY_URL` (e.g. `redis://127.0.0.1:6379`).

## Steps

| # | Action | Expected result | Automatable |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | exit 0 | yes |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 | yes |
| 3 | `cargo test --workspace` | all suites pass; new unit tests run | yes |
| 4 | `cargo deny check bans licenses sources` | `bans ok, licenses ok, sources ok` | yes |
| 5 | `VALKEY_URL=<url> cargo test -p flora-tests 'contract::ratelimit::db_' -- --ignored --test-threads=1` | 3 passed | yes |
| 6 | Without `VALKEY_URL`, rerun step 5 | exits non-zero with `VALKEY_URL must be set` | yes |
| 7 | `python3 scripts/ci/check_gate_integrity.py` | PASS, 14 legs / 145 contracts | yes |
| 8 | `python3 scripts/ci/check_deploy_workflows.py` and `--self-test` | PASS | yes |
| 9 | Inspect Valkey: after step 5 the `ratelimit:test:*` keys carry TTL in `(0,60]` | TTL present, no unbounded counters | yes |
| 10 | With `FLORA_MESSAGING__ENABLED=true` + reachable Valkey, start API and exceed a bucket | 429 after the limit; counter visible in Valkey | yes (manual) |

## Rollback

Revert the merge commit on `dev`. No migration, no data change; falling back to
the previous build restores pure in-memory limits.
