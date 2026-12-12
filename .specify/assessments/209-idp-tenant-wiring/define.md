# Define — 209 IdP→tenant wiring

## Problema
Todo login OIDC começa org-less: o callback emite sessão nil (`next_step=select_or_create_organization`) mesmo quando o IdP já afirma a organização do usuário e já existe tenant Flora mapeado com membership. O mapeamento `idp_org_id` está pronto no schema/repositório e sem uso.

## Conceito
Claim de organização configurável no ID token **verificado** (nome via `FLORA_OIDC__IDP_ORG_CLAIM`, default off). No callback, claim presente + `find_by_idp_org_id` casando + **membership no DB** ⇒ sessão já org-scoped e `next_step=authenticated`. Qualquer ausência (claim off/ausente/branco/não-string, org não mapeada, sem membership) ⇒ fallback idêntico ao atual (sessão nil + select). `idp_org_id` é seletor, nunca prova; nenhuma existência vaza entre tenants.
