# Research — 209 IdP→tenant wiring

Diagnóstico read-only em `github/dev@726a3d7273` (código inalterado desde 3609a901 nestas costuras):

- `VerifiedOidcIdentity` (`flora-api/src/oidc.rs:21-28`) e `IdTokenClaims` (`:32-52`) não carregam claim de organização; `exchange_code_and_verify_id_token` descarta extras (`:493-500`). O `organization_id` da sessão nasce nil no callback (`flora-api/src/routes/auth.rs:337,358`) e só vira concreto no `select-organization` (`:547+`), após membership.
- `find_by_idp_org_id` existe (trait `flora-core/src/traits/repository.rs:74-75`, impl `organization_repository.rs:101-107`) com contrato de unicidade/resolução (`flora-tests/src/contract/tenant_isolation.rs:211-249`); zero callers em `flora-api`.
- ADR-0005 não prescreve shape/nome de claim — só que o GUC deriva da sessão verificada. Shape real do IdP é `[NV]`: a fatia usa claim **configurável** (`FLORA_OIDC__IDP_ORG_CLAIM`), **default off**, para não depender dessa confirmação.
- Frontend do callback roteia por `next_step` (`apps/frontend/src/routes/(auth)/callback/+page.svelte`) e persiste `organizationId=null` no `login()` — a fatia backend já resolve a navegação; o frontend só persiste o `organization_id` presente na resposta.
- Alternativas pontuadas e preteridas neste ciclo: harness de carga (360/3125 — entrega instrumento, validação segue `[NV]` sem host 2vCPU/4GB), persistência de auditoria (72), hardening de races catch-up×load-older da ACR do 226 (128), cursor tupla `(created_at,id)` (72, refactor amplo nos dois sentidos).
