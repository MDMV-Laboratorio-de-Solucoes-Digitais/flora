# Tasks 209 — IdP→tenant wiring

- [ ] T001 `flora-core`: `OidcConfig.idp_org_claim` + validação + resolvedor
- [ ] T002 `flora-api` oidc: flatten `extra`, `VerifiedOidcIdentity.idp_org_id`, `extract_idp_org_id` + units
- [ ] T003 `flora-api` tenant: `resolve_idp_tenant_org`
- [ ] T004 `flora-api` auth callback: resolução, sessão org-scoped, resposta condicional
- [ ] T005 `flora-tests` mock: `extra_claims` por grant; holdout: campo `extra`
- [ ] T006 `flora-tests` contract: helpers com claim/extras + 3 contratos do callback; pisos `auth` 28→31 (`rust.yml`, `FLOORS`)
- [ ] T007 frontend: callback persiste `organization_id` presente
- [ ] T008 docs: `.env.example` + `AGENTS.md`
- [ ] T009 gates locais (fmt/clippy/test workspace/unit/build + leg auth em PG18) e evidência
- [ ] T010 PR com tríade (CI verde no head, evidência, ACR); screenshots N/A justificado
