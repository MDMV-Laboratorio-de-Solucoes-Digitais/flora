# Validate — 225 axe nas variantes ?error= do login (spec 207) (R4)

**Veredito: aprovado** (cobertura da alegação de acessibilidade completa nas mensagens ?error=).

- [x] FR-001: `/login?error=session_expired` exibe `error.sessionExpired` e audita WCAG 2.2 AA sem achados (e2e local; mensagem asseverada visível antes da auditoria).
- [x] FR-002: `/login?error=sso_failed` (fallback) exibe `error.ssoFailed` e audita sem achados (idem).
- [x] FR-003: diff restrito ao arquivo de teste (+ artefatos do ciclo); casos existentes verdes na mesma rodada (5 passed incl. setup); nenhum código de produto, limite ou piso alterado.
- [ ] CI remoto GREEN no head exato + ACR independente — pendentes até o PR.
- [NV] Mensagens de erro pós-submit do formulário de login (fora do escopo declarado; sem auditoria dedicada).
