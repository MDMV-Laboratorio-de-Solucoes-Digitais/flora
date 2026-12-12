# Validate — 227 fiação IdP→tenant (spec 209) (R4)

**Veredito: aprovado** (resolução provada nos dois sentidos por contrato DB com mock IdP).

- [x] FR-001: `FLORA_OIDC__IDP_ORG_CLAIM` lida pela config; em branco ⇒ erro de validação; ausente ⇒ resolvedor `None` (unit + startup validation code).
- [x] FR-002: claim extraída somente do ID token verificado como string não-branca com trim (unit cobre off/presente/ausente/não-string/branco).
- [x] FR-003: mapeada+membro ⇒ org resolvida; mapeado sem membership ⇒ nil; claim ausente ⇒ nil (3 contratos novos verdes na leg `auth` 34/34); erro de DB propaga por construção (`?` sem fallback).
- [x] FR-004: resolvida ⇒ sessão org-scoped persistida com `org.id`, resposta com `organization_id` e `next_step=authenticated`; não resolvida ⇒ sem `organization_id` e `next_step=select_or_create_organization` (contratos pré-existentes intactos na leg).
- [x] FR-005: password login/select/refresh sem diff de comportamento (leg `auth` completa verde, incl. contratos pré-existentes de sessão/callback).
- [x] FR-006: callback frontend persiste `organization_id` quando presente (`?? null` caso contrário); svelte-check 0/0.
- [ ] CI remoto GREEN no head exato + ACR independente — pendentes até o PR.
- [NV] Claim real do IdP em produção (nome/shape) — confirmar com o operador antes de ligar `FLORA_OIDC__IDP_ORG_CLAIM`; fluxo OIDC em browser (captura via mock) não executado.
