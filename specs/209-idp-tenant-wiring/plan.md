# Plan 209 — IdP→tenant wiring

Base `github/dev@726a3d7273`. Sem migração, sem dependência nova.

1. `flora-core/src/config/oidc.rs`: campo `idp_org_claim: Option<String>` + Default `None` + validação (branco ⇒ `Configuration`) + `idp_org_claim_name()`.
2. `flora-api/src/oidc.rs`: flatten `extra` em `IdTokenClaims`; `idp_org_id` em `VerifiedOidcIdentity`; helper puro `extract_idp_org_id`; exchange popula a identity. Units no `mod tests` existente.
3. `flora-api/src/tenant.rs`: `resolve_idp_tenant_org` ( org repo + membership repo; `None` sem vazar; erro propaga).
4. `flora-api/src/routes/auth.rs` (callback): resolver após usuário ativo; sessão org-scoped quando resolvida; resposta condicional (`organization_id` só quando resolvida; `next_step` conforme).
5. `flora-tests/src/oidc_mock.rs`: `extra_claims` por grant (flatten no token). `flora-tests/src/holdout/oidc.rs`: campo `extra` no literal de claims.
6. `flora-tests/src/contract/auth.rs`: helpers aceitam claim configurada + extras por grant; 3 contratos novos no callback; pisos `auth` 28→31 (`rust.yml` + `FLOORS`).
7. Frontend: `apps/frontend/src/routes/(auth)/callback/+page.svelte` persiste `organization_id` quando presente.
8. Docs: `.env.example` (variável comentada) + `AGENTS.md` (bullet de identidade).
9. Verificação: leg `auth` em PG18 fresco, fmt/clippy/workspace, frontend check/lint/unit/build, oráculo; captura de tela: N/A justificado (superfície visual inalterada; consequência de navegação provada por contrato HTTP — dispensa registrada na evidence).
