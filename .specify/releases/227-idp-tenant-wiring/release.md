# Release — 227 fiação IdP→tenant (spec 209)

- Slug: `227-idp-tenant-wiring`
- SemVer (documental): MINOR — resolução opcional de tenant no login OIDC; no bump in this PR.
- Changelog:
  - `feat(oidc)`: `FLORA_OIDC__IDP_ORG_CLAIM` names the ID-token claim carrying the provider organization id. The verified claim is extracted (`IdTokenClaims` flatten extras → `VerifiedOidcIdentity.idp_org_id`) only as a trimmed non-blank string; unset/blank/absent/non-string resolves to none.
  - `feat(auth)`: at callback, a mapped IdP org resolves to a Flora tenant only with a DB membership row (`resolve_idp_tenant_org` — the IdP id remains a selector, never proof); the session is then born org-scoped, the response gains `organization_id` and `next_step=authenticated`. Every other case keeps the current pre-selection nil session byte-identically (no `organization_id` key). Password login/refresh/select-organization unchanged. The callback's user resolution was extracted verbatim into `resolve_oidc_user` (pedantic line cap, no behavior change).
  - `feat(frontend)`: the OIDC callback page persists `organization_id` from the response into `AuthState` when present; no visual change.
  - `test`: extractor unit cases + 3 DB contracts (mapped+member resolves, mapped non-member falls back, configured-but-absent falls back) with the mock IdP emitting per-grant extra claims; `auth` floor 31→34 in lockstep.
- Rollback: revert the merge commit — or simply unset `FLORA_OIDC__IDP_ORG_CLAIM`, which restores the pre-selection flow with no code deploy.
- Communication: PR body (screenshots N/A — no visual surface change; navigation consequence proven by HTTP contracts); STATE/PROGRESSO notes.
