# Spec 209 — IdP→tenant wiring

## Objetivo
Resolver a organização Flora já no callback OIDC quando o ID token verificado carrega uma claim de organização mapeada **e** o usuário é membro — sem nunca tratar o mapeamento como prova de membership.

## Requisitos
- FR-001: `OidcConfig` aceita `FLORA_OIDC__IDP_ORG_CLAIM` (nome da claim). Ausente/vazia no resolvedor ⇒ feature desligada; valor em branco na config ⇒ erro de validação no startup.
- FR-002: O exchange extrai a claim do ID token **verificado** (extras via flatten) somente como string não-branca (trim); claim ausente, não-string ou branca ⇒ `None`. Nenhuma outra claim muda de comportamento.
- FR-003: No callback, com claim presente: `find_by_idp_org_id(claim)`; sem org mapeada ⇒ fallback nil. Com org mapeada: membership do usuário nessa org é obrigatória; sem membership ⇒ fallback nil (sem vazar existência entre tenants). Erro de DB propaga (fail-closed).
- FR-004: Resolvida a org, a sessão nasce com `organization_id` da org (claims JWT idênticos), a resposta inclui `organization_id` e `next_step="authenticated"`. Não resolvida: resposta **sem** `organization_id` e `next_step="select_or_create_organization"` — byte-idêntico ao comportamento atual.
- FR-005: Password login, refresh e select-organization inalterados.
- FR-006 (UI): a página de callback persiste `organization_id` presente no `AuthState` (`login(..., organizationId)`); ausência ⇒ `null` como hoje. Nenhuma mudança visual.

## Não-objetivos
Confirmar o nome real da claim no IdP de produção; auto-seleção multi-org; wiring de password login; flip RLS (ADR-0006).
