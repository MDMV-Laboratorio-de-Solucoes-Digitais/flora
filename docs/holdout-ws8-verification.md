# Holdout WS8 — IAM / multi-tenancy (zitadel-iam portfolio)

Independent verification suite derived from the portfolio contracts, not from the
implementation. Location: `flora-tests/src/holdout/`.

Contract sources:

- `.specify/assessments/zitadel-iam/decision.md` (Z05, Z06, Z08)
- `.specify/assessments/zitadel-iam/evidence/07-flora-auth.md`
- `.specify/assessments/zitadel-iam/evidence/14-multi-tenancy.md` (V1–V13, §8.4–8.6)

## How to run

```bash
export FLORA_DATABASE__POSTGRES_URL='postgres://postgres:postgres@127.0.0.1:5432/flora_holdout_ws8'
export DATABASE_URL="$FLORA_DATABASE__POSTGRES_URL"
cargo test -p flora-tests holdout -- --test-threads=1
cargo test -p flora-tests holdout -- --ignored --test-threads=1
```

## Scenario registry

| # | Contract scenario | Test | Kind | Observed |
|---|---|---|---|---|
| 1 | cross-tenant object (task, workspace) | `tenant::holdout_tenant_cross_org_object_access_denied` | DB | pass |
| 2 | cross-tenant list + search | `tenant::holdout_tenant_lists_and_search_scoped_to_session_org` | DB | pass |
| 3 | cross-tenant WebSocket authority | `tenant::holdout_tenant_ws_session_org_mismatch_rejected` | DB | pass |
| 4 | cross-tenant role cache | `tenant::holdout_tenant_role_cache_never_crosses_org` | DB | pass |
| 5 | RLS bypass / inert RLS | `rls::holdout_rls_forced_policy_filters_cross_tenant_rows` | DB | **fail** |
| 6 | federated logout (`end_session_endpoint`, `id_token_hint`) | `auth::holdout_auth_logout_returns_federated_end_session_url` | DB | **fail** |
| 7 | refresh rotation + reuse detection | `auth::holdout_auth_refresh_rotates_jti_and_rejects_reuse` | DB | **fail** |
| 8 | `state` bound to browser cookie | `auth::holdout_auth_login_binds_state_to_http_only_cookie` | no DB | **fail** |
| 9 | callback without `state` cookie | `auth::holdout_auth_callback_requires_state_cookie` | no DB | **fail** |
| 10 | `alg: none` | `oidc::holdout_oidc_rejects_alg_none` | no DB | pass |
| 11 | symmetric JWK confusion | `oidc::holdout_oidc_rejects_hs256_with_provider_oct_jwk` | no DB | pass |
| 12 | HS256 with RSA public key | `oidc::holdout_oidc_rejects_hs256_signed_with_rsa_public_key` | no DB | pass |
| 13 | `alg` allowlist (RS512 vs RS256 key) | `oidc::holdout_oidc_rejects_rs512_when_key_advertises_rs256` | no DB | **fail** |
| 14 | membership removed → refresh | `membership::holdout_membership_removed_refresh_rejected` | DB | **fail** |
| 15 | membership removed → tenant route | `membership::holdout_membership_removed_task_list_forbidden` | DB | pass |

"Observed" is the holdout run on `impl/flora-holdout` (PostgreSQL 18): 3
non-ignored tests pass; of the 12 ignored holdouts, 5 pass and 7 fail. The seven
failures are the expected contract gaps. Tests predicted to fail are `#[ignore]`d
so the default suite stays green; run them with `--ignored`.

## Surface mapping notes

- **job**: Flora has no queue/worker (no pgmq or background job table), so the
  "job" surface of the multi-tenancy contract is not applicable. The nearest
  asynchronous surfaces are best-effort notifications and the realtime hub; the
  list/WebSocket rows above cover their tenant scoping.
- **cache**: the only tenant-keyed cache is `RbacService::role_cache` (row 4).
- **WebSocket subscribe**: handshake/session authority is covered (row 3); a full
  subscribe-and-deliver cross-tenant test needs a WS client harness that the
  current test dependencies do not provide.

## Annex — cycle 202 re-execution (2026-12-10)

Re-executed on `github/dev@bb6aa8424` after the 166/167/195 cycles. Baseline was red
(7 passed / 5 failed on the ignored PG18 set): two real gaps and three stale
expectations, all resolved in cycle 202 —

- **Real fixes:** `/auth/refresh` now rechecks membership (removed members get 401
  `SessionExpired` instead of a rotated token; contract regression
  `db_refresh_after_membership_removal_rejected`, `auth` floor 28→29), and ID-token
  verification rejects a header `alg` that diverges from the JWK-declared `alg`.
- **Test adaptations to the delivered 166 contract:** login/callback tests run
  against the mock IdP discovery document; logout asserts the `id_token_hint`
  column and the `end_session_url` response key targeting the advertised
  `end_session_endpoint` path.
- **Equivalence audit:** the preserved `impl/flora-holdout` branch content is
  identical to what merged via #747 (except one adapted line in `support.rs` and
  the evolved mock); the branch remains preserved untouched as a historical
  duplicate — see the concurrency ledger for the updated reason.

Final state: plain holdout 6/6 passed, ignored PG18 holdout 9/9 passed,
`contract::auth` leg 29/29 passed.
