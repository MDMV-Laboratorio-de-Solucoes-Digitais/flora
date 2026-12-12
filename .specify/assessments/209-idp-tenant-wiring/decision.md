# Decision — 209 IdP→tenant wiring

Veredito: go

- **Problema [EV]**: login OIDC sempre nasce org-less apesar do mapeamento `idp_org_id` pronto e sem callers (diagnóstico em `research.md`).
- **Classificação**: `IMPLEMENTAÇÃO` — comportamento observável novo (sessão org-scoped no callback quando mapeada+membro), consumidor nomeado, sem migração.
- **Score 80/20**: impacto 4 × confiança 3 × fechamento 4 × esforço⁻¹ 3 × risco⁻¹ 3 = **432/3125** (maior eleito; carga 360, races do 226 128, auditoria 72, cursor tupla 72). Confiança 3 porque o shape real do claim no IdP é `[NV]` — mitigado por claim configurável + default off + fallback nil idêntico.
- **Consumidor nomeado**: usuário de IdP externo (ex.: Zitadel) cuja organização já está mapeada em Flora — login direto na org, sem a tela de seleção.
- **DoD**: com claim configurada, mapeado+membro ⇒ sessão/`organization_id` da org e `next_step=authenticated`; mapeado sem membership, claim ausente ou feature off ⇒ comportamento atual byte-idêntico (nil + `select_or_create_organization`); units do extractor + leg `auth` verde em PG18 fresco; tríade de merge (CI verde no head exato, evidência, ACR).
- **Rollback**: reverter o merge; desligar via env (`FLORA_OIDC__IDP_ORG_CLAIM` vazio/ausente) restaura o fluxo atual sem deploy de código.
- **Fora de escopo**: confirmar o claim real do IdP em produção (operacional/SWE), auto-seleção quando há múltiplas orgs mapeadas, password login org-scoped, flip RLS ADR-0006, tag/release.
