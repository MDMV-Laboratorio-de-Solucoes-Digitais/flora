# Shape — 209 IdP→tenant wiring

Superfícies (sem migração):

1. `flora-core` config — `OidcConfig.idp_org_claim: Option<String>` (`#[serde(default)]`, `None` no Default) + validação (branco ⇒ erro de configuração) + resolvedor `idp_org_claim_name()` (trim/filter).
2. `flora-api` oidc — `IdTokenClaims` ganha `#[serde(flatten)] extra: BTreeMap<String, Value>`; `VerifiedOidcIdentity` ganha `idp_org_id: Option<String>`; helper puro `extract_idp_org_id(claims, configured)` (off ⇒ None; ausente/não-string/branco ⇒ None); exchange popula a partir do claim verificado.
3. `flora-api` tenant — `resolve_idp_tenant_org(state, user_id, idp_org_id) -> Result<Option<Uuid>>`: trim/vazio ⇒ None; `find_by_idp_org_id` ⇒ None se não mapeado; membership obrigatória; erros de DB propagam (fail-closed, sem degradação silenciosa de escopo).
4. `flora-api` auth callback — resolve a org **depois** de usuário criado/resolvido e ativo; sessão nasce org-scoped quando resolvida; resposta ganha `organization_id` **só quando resolvida** e `next_step=authenticated` nesse caso (nil mantém `select_or_create_organization`).
5. Testes — units do extractor (off/presente/ausente/não-string/branco); mock IdP com `extra_claims` por grant; 3 contratos DB no callback (mapeado+membro resolve; mapeado sem membership ⇒ nil; claim configurada mas ausente ⇒ nil) com piso `auth` 28→31 em lockstep.
6. Frontend — página de callback persiste `organization_id` presente via `authState.login(..., organizationId)`; sem mudança visual.
