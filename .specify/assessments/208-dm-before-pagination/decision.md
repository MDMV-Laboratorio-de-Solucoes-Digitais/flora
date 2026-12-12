# Decision — 208 DM before pagination

Veredito: go

- **Problema [EV]**: histórico de DM além das últimas 50 mensagens é inalcançável na UI (diagnóstico em `research.md`, refs `github/dev@3609a901a4`).
- **Classificação**: `IMPLEMENTAÇÃO` — comportamento observável novo, consumidor nomeado, sem migração/auth.
- **Score 80/20**: impacto 3 × confiança 5 × fechamento 3 × esforço⁻¹ 4 × risco⁻¹ 4 = **720/3125** (maior entre os candidatos autônomos do pacote Seed; IdP→tenant 192, carga 192, SECURITY DEFINER 90, auditoria 144).
- **Consumidor nomeado**: membro da organização em conversa de DM com mais de 50 mensagens (histórico completo pela UI).
- **DoD**: `GET .../messages?before=<id>&limit=2` anda para trás até esgotar; `before` inválido ou combinado com `after` → 422; não-participante → 403; UI carrega/antiga com scroll preservado; contrato DB + floors em lockstep; tríade de merge (CI verde no head exato, evidência, ACR).
- **Rollback**: reverter o merge (sem migração/dados envolvidos).
- **Fora de escopo**: typing/reaction/reply em DM (`[NV]` sem requisito), fiação IdP→tenant, flip RLS ADR-0006, tag/release e envs de produção (Tier 4 — escalonados ao SWE).
