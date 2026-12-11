# Validate — 210 UI de troca forçada de senha (spec 192) (R4)

**Veredito: aprovado** (feature exercitada em componente real + fluxo E2E headless contra API local).

- [x] FR-001…007 provados pela suíte client 24/24 (flag persistido, login sinalizado → `/change-password`, guards, validações cliente sem rede, 401 sem lockSession, sucesso limpa e navega) + guard do `(app)` por inspeção do `enforceAuth` com dependência no `$effect`.
- [x] FR-008: captura real `CAPTURE PASS` com PNGs conferidos (página pt-BR; destino `/select-org` logado como o provisionado); script versionado para reprodução.
- [x] Nenhum arquivo backend/workflow tocado; oráculo de pisos PASS (160); comportamento OIDC/bootstrap intacto (flag default false, assinatura de `login` compatível).
- [ ] CI remoto GREEN no head exato do PR + ACR independente — pendentes até o PR.
- [NV] axe sobre a rota nova (sem spec e2e dedicada — labels/`role=alert` presentes; suíte e2e existente roda advisory no CI), Safari/iOS manual, troca voluntária em settings (follow-up), revogação de sessões pré-troca (follow-up backend).
