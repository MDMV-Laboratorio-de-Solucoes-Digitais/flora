# Plan: 166 — Flora OIDC RP Hardening

## Design

### Core (flora-core)
1. `migrations/sql/20261206000001_oidc_subject_unique.sql`: `DROP INDEX IF EXISTS idx_users_oidc_subject;
   CREATE UNIQUE INDEX idx_users_oidc_subject_unique ON users (oidc_subject) WHERE oidc_subject IS NOT NULL;`
   Fail-closed on pre-existing duplicates (operator reconciles; no automatic merge).
2. `migrations/sql/20261206000002_session_id_token_hint.sql`: `ALTER TABLE sessions ADD COLUMN IF NOT EXISTS id_token_hint TEXT;`
3. `models/session.rs`: `Session.id_token_hint: Option<String>` (and `UpdateSessionInput` field).
4. `repositories/session_repository.rs`: include `id_token_hint` in every INSERT/SELECT/RETURNING.
5. `config/oidc.rs`: `post_logout_redirect_uri: Option<String>` and
   `local_password_login_enabled: bool` (default `true`); `validate()` rejects an empty/relative
   post-logout URI when set.

### API (flora-api)
6. `oidc.rs`:
   - `OidcDiscovery { issuer, authorization_endpoint, token_endpoint, jwks_uri, end_session_endpoint }`
     with `fetch_discovery(issuer)`; issuer equality and endpoint transport checks reuse one
     `validate_provider_url(kind, url)` (HTTPS or strict loopback, no userinfo).
   - `fetch_jwks` delegates to discovery.
   - `exchange_code_and_verify_id_token` returns `VerifiedOidcLogin { identity, id_token }`, using
     `discovery.token_endpoint` and `discovery.jwks_uri` from a single discovery fetch.
   - `ALLOWED_ID_TOKEN_ALGORITHMS` checked after header decode and symmetric-JWK rejection;
     `allow_symmetric` (test-only) additionally permits `HS256`.
   - `end_session_url(oidc, id_token_hint)`: discovery → `end_session_endpoint` + `id_token_hint`
     + optional `post_logout_redirect_uri`; error when the OP does not advertise end-session.
7. `routes/auth.rs`:
   - `login`: discovery `authorization_endpoint`; sets the state cookie.
   - `callback`: consumes transaction, constant-time cookie check, persists `id_token_hint`, clears
     the cookie.
   - `logout`: reads the session hint before revoking; returns `{end_session_url}` or `204`.
   - `refresh`: rotation (new `jti`, `refresh_token_id = old jti`, hint carried, old revoked).
   - `password_login`: `403` when `local_password_login_enabled = false`.
8. `middleware/cors.rs`: `allow_credentials(true)` (origin list is exact; no wildcard).
9. Frontend: `credentials: 'include'` on login/callback; logout follows `end_session_url`.

### Tests (flora-tests / unit)
10. `oidc_mock.rs`: advertise `end_session_endpoint`; `GET /oidc/v1/end_session` records query
    params; overrides for `authorization_endpoint` / `token_endpoint` (with a `/custom/token` route)
    and a toggle to hide end-session; `take_end_session_requests()`.
11. `integration/registration.rs`: cookie required for callback (missing/wrong → 401); discovery
    drives the authorize and token URLs; `id_token` returned by the exchange.
12. `contract/auth.rs` (DB-gated): refresh rotates `jti`, revokes the old session and rejects
    replay; logout returns the end-session URL with the hint and `204` without it; UNIQUE subject
    rejects a duplicate. Floors: auth leg 25 → 28 in `rust.yml` + `FLOORS`.
13. Unit tests in `oidc.rs`: discovery validation, algorithm allowlist, end-session URL.

## Verification

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test -p flora-api --lib
cargo test -p flora-core --lib
cargo test -p flora-tests --lib
FLORA_DATABASE__POSTGRES_URL='postgres://postgres:postgres@127.0.0.1:5432/flora' \
DATABASE_URL="$FLORA_DATABASE__POSTGRES_URL" \
  cargo test -p flora-tests 'contract::auth::db_' -- --ignored --test-threads=1
python3 scripts/ci/check_gate_integrity.py
```

## Risks / accepted trade-offs

- **Refresh race**: two concurrent refreshes can both pass `is_active` before revocation and leave
  one extra active session. Accepted on single-VPS Seed; a transactional compare-and-rotate would
  need a new repository method and is deferred.
- **Cookie scope**: `SameSite=Lax` covers same-site frontend/API (subdomains, localhost). A
  cross-site deployment needs `SameSite=None; Secure` and is documented as NV.
- **Discovery per request**: login/callback/logout fetch discovery each time (same as the current
  per-callback JWKS fetch). Caching is deferred.
- **Duplicate subjects**: the migration fails rather than merging identities; the operator must
  reconcile. This is deliberate.
