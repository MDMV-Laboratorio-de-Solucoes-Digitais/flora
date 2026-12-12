# Validate — 221 aviso de sessões encerradas na troca de senha (spec 203) (R4)

**Veredito: aprovado** (comportamento novo provado em componente e em fluxo real de duas sessões).

- [x] FR-001/002: suíte client 33/33 — com `revoked_sessions: 2` a mensagem exibe a contagem; sem o campo (stub anterior) a mensagem simples segue intacta.
- [x] FR-003: suíte da página forçada verde sem alteração (handler ignora o argumento; navegação idêntica).
- [x] FR-004: e2e real com duas sessões prova o aviso com `revoked: 1` após a troca voluntária; screenshot depois conferido e versionado (antes = captura do 212 com a mensagem simples).
- [ ] CI remoto GREEN no head exato + ACR independente — pendentes até o PR.
- [NV] Renderização dos embeds no GitHub (paths/content-type provados no ciclo 219); Safari/iOS.
