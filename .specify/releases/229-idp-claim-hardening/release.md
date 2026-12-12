# Release — 229 IdP claim hardening (spec 211)

- Slug: `229-idp-claim-hardening`
- SemVer (documental): PATCH — correções de advisories sem mudança de comportamento bem-sucedido; no bump in this PR.
- Changelog:
  - `feat(oidc)`: startup validation now rejects configuring a reserved ID-token field name (`sub`, `iss`, `aud`, `exp`, `nonce`, `email`, `email_verified`, `name`) as `FLORA_OIDC__IDP_ORG_CLAIM` — previously that silently disabled tenant resolution because flattened extras can never shadow typed fields.
  - `fix(frontend)`: `AuthState.login()` now clears `workspaceId`, so a fresh authentication never inherits the previous session's workspace (mirrors `setOrganization`/`logout`; the server already rejected cross-org selectors with 422, so impact was UX-only).
  - `test`: absent-claim callback contract now asserts the persisted nil-org session row and gains an unmapped-organization phase (claim present, no such org in DB ⇒ identical nil fallback); config validation units; `AuthState` login-clears-workspace unit. No floor changes (166 total).
- Rollback: revert the merge commit (validation rejection and workspace clearing are the only behavior deltas; both are strictly fail-closed).
- Communication: PR body (screenshots N/A — no visual surface change; stale-workspace behavior proven by unit); STATE/PROGRESSO notes.
