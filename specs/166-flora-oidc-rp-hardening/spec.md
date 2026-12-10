# Feature Specification: 166 — Flora OIDC RP Hardening (Z06 / G1–G7)

**Feature Branch**: `impl/flora-rp-hardening`
**Created**: 2026-12-06
**Status**: In progress
**Decision**: `/home/luis/development/MDMV/.specify/assessments/zitadel-iam/decision.md` (ADAPT → SDD `go`, item Z06)
**Evidence**: `.../zitadel-iam/evidence/07-flora-auth.md`, `08-rust-oidc.md`
**Constitution**: Flora v1.4.0 (Trait-Driven Architecture, Code Rigor, Spec-Driven & Test-First)

## Goal

Flora is already a correct OIDC RP in the security core. This slice closes the seven portability and
lifecycle gaps that keep it tied to Zitadel-shaped endpoints and make session lifecycle incomplete, so
any compliant OP can be plugged in without weakening the existing gates:

- **G1** `oidc_subject` uniqueness enforced by the database.
- **G2** RP-initiated logout (`end_session_endpoint` + `id_token_hint`).
- **G3** Refresh rotation: a refresh issues a new `jti` and revokes the previous session.
- **G4** Endpoint discovery: authorize/token/JWKS/end-session come from the discovery document.
- **G5** Explicit asymmetric algorithm allowlist for ID tokens.
- **G6** `state` bound to the browser through an HttpOnly cookie.
- **G7** Documented decision on local password login and bootstrap.

## Scope

### G1 — UNIQUE `oidc_subject`
New forward-only migration: drop the non-unique partial index and create a UNIQUE partial index
(`WHERE oidc_subject IS NOT NULL`). Duplicates abort the migration: identity rows are never merged
automatically. The callback treats a concurrent duplicate insert as a retryable lookup by subject.

### G2 — RP-initiated logout
The callback persists the verified `id_token` as `sessions.id_token_hint`. `POST /auth/logout`
revokes the current `jti` (unchanged) and, when a hint exists and discovery advertises
`end_session_endpoint`, returns `end_session_url` with `id_token_hint` and the optional configured
`post_logout_redirect_uri`. Without a hint/endpoint it keeps the current `204`. The frontend
redirects to the returned URL after clearing local state.

### G3 — Refresh rotation
`POST /auth/refresh` validates the current session, creates a new session with a fresh `jti`
(`refresh_token_id` = previous `jti`, `id_token_hint` carried over), revokes the previous session and
returns a token with the new `jti`. Replaying the previous token fails because its session is
inactive. Concurrent double-refresh can at worst leave one extra active session (single-VPS
accepted risk, documented in plan).

### G4 — Endpoint discovery
A typed discovery document is fetched from `{issuer}/.well-known/openid-configuration` and its
`issuer` must equal the configured issuer. `authorization_endpoint`, `token_endpoint`, `jwks_uri`
and `end_session_endpoint` are used instead of hardcoded `/oauth/v2/...` paths. Every endpoint URL
obeys the existing transport policy: HTTPS, or HTTP only for strict loopback hosts, no userinfo,
no redirects.

### G5 — Algorithm allowlist
ID tokens are accepted only with asymmetric algorithms (`RS256/384/512`, `PS256/384/512`,
`ES256/384`, `EdDSA`). `HS*` is only reachable by the in-module symmetric test fixture; a symmetric
JWK from the provider is still rejected. `none` cannot be represented by `jsonwebtoken`.

### G6 — `state` cookie binding
`GET /auth/login` sets `flora_oidc_state` (HttpOnly, `SameSite=Lax`, `Path=/api/v1/auth`,
`Max-Age=600`, `Secure` when the base URL is HTTPS). `GET /auth/callback` consumes the transaction
first (single use), then requires the cookie to match `state` in constant time; mismatch/missing
cookie is `401`. The cookie is cleared on a successful callback and expires by `Max-Age` otherwise.
CORS enables credentialed requests for the already exact-match origin allowlist, and the frontend
auth calls send `credentials: 'include'`.

### G7 — Local password login and bootstrap decision
- Local Argon2id password login stays enabled for **Seed** (no IdP) and for recovery; the
  `FLORA_BOOTSTRAP__ADMIN_EMAIL=*` wildcard remains one-shot and code-enforced.
- When an external OP is authoritative, the password path bypasses the OP's MFA/passkey policy, so
  it MUST be disabled. This slice adds `FLORA_OIDC__LOCAL_PASSWORD_LOGIN_ENABLED` (default `true`):
  `false` makes `POST /auth/password/login` return `403`.
- Public bootstrap (`POST /api/v1/bootstrap`) stays a one-shot first-seed endpoint; it is not an
  authentication bypass once consumed, and it is not gated by this flag.

## Non-goals

- Zitadel configuration, deployment, cutover, DPA, production credentials (Tier 4).
- Public-client (PKCE without secret) support; the confidential-client decision is unchanged.
- Back-channel logout, token introspection, JWKS caching/rotation drills.
- Multi-tenant IdP, SCIM, passkey implementation in Flora (passkey is Tier 4/OP-side).
- Frontend redesign; only credential mode and logout redirect wiring change.

## Acceptance

1. A second user row with the same non-null `oidc_subject` fails at the database.
2. Logout returns an `end_session_url` containing the mock OP's `end_session_endpoint` and the
   stored `id_token_hint`; without them it returns `204`.
3. Refresh returns a different `jti`, the old session is inactive, and replaying the old token is
   `401`.
4. Login/callback use the endpoints advertised by discovery (mock OP overrides prove it).
5. An ID token with a non-allowlisted algorithm is rejected before signature verification.
6. Callback without the state cookie, or with a different one, is `401`.
7. `local_password_login_enabled = false` makes password login `403`; the decision is recorded here
   and in the plan.

## NV

- Real OP behaviour (Zitadel end-session parameters, `id_token_hint` lifetime after key rotation).
- Cross-site (different registrable domain) cookie delivery: `SameSite=Lax` assumes same-site
  frontend/API (subdomains or localhost). A cross-site deployment needs `SameSite=None; Secure`.
- Remote CI status; only local gates are evidence in this slice.
