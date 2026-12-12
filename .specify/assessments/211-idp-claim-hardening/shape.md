# Shape — 211 IdP claim hardening

Superfícies (sem migração, sem floor novo):

1. `flora-core/src/config/oidc.rs` — const `RESERVED_IDP_ORG_CLAIM_NAMES` (os 8 campos tipados de `IdTokenClaims`) + branch no `validate()` (match exato após trim via `idp_org_claim_name()`); `#[cfg(test)]` com casos reservado-em-branco/aceito.
2. `flora-tests/src/contract/auth.rs` — no contrato do caso ausente: assert da row da sessão (`organization_id` nil) + segunda fase não-mapeada (claim presente com valor sem org no DB ⇒ fallback nil completo). Piso `auth` inalterado (34) — fase dentro do fn existente.
3. `apps/frontend/src/lib/state/AuthState.svelte.ts` — `login()` atribui `this.workspaceId = null` (espelha `setOrganization`/`logout`).
4. `apps/frontend/tests/unit/AuthState.test.ts` — caso `login` limpa workspace (espelha o teste existente de `setOrganization`).
