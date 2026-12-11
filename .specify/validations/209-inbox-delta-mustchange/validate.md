# Validate — 209 INBOX delta + must_change_password (spec 191) (R4)

**Veredito: aprovado** (feature exercitada por contrato DB; delegação externa registrada sem executar Tier 4).

- [x] Delta de INBOX processado: item soberania reverificado [EV], dono correto confirmado (Autonoma/SWE), recibo no repo dono — nenhuma credencial lida, nenhum deploy/config executado por agente.
- [x] FR-001…007 da spec 191 provados pelo leg auth 30/30 (flag no login, 401 senha errada, 422 fraca, troca limpa, relogin com flag limpo) + rbac 7/7.
- [x] Piso `auth` 29→30 lockstep (rust.yml + FLOORS + AGENTS 160); oráculo PASS derivado dinamicamente.
- [x] Nenhum gate enfraquecido; nenhum comportamento OIDC/bootstrap alterado (flag só nasce no provisionamento por admin).
- [ ] CI remoto GREEN no head exato do PR + ACR independente — pendentes até o PR.
- [NV] UI de troca forçada (follow-up frontend registrado), revogação de sessões antigas pós-troca (limitação v1 documentada), decisões SE delegadas no item 0b.
