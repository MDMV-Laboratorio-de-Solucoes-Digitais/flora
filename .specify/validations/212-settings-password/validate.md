# Validate — 212 troca voluntária de senha em settings (spec 194) (R4)

**Veredito: aprovado** (extração provada por regressão + fluxo novo provado em componente e em captura real).

- [x] FR-001: suíte da página forçada (spec 192) verde sem mudar asserções após a extração do `PasswordChangeForm`.
- [x] FR-002/003: seção presente só com método `password`; OIDC e legado `null` ocultos (testes); persistência no reload + legado lê `null` + logout zera.
- [x] FR-004/005: sucesso confirma com `role="status"` pt-BR sem navegar (teste + captura com PNG conferido); mismatch sem rede; campos limpos no sucesso.
- [x] FR-006: captura real `CAPTURE PASS` (forçada → org → settings → voluntária → relogin/401) com script versionado.
- [ ] CI remoto GREEN no head exato do PR + ACR independente — pendentes até o PR.
- [NV] Sessões antigas pré-194 ficam sem a seção até novo login (default seguro documentado); axe dedicado à seção; Safari/iOS; reexecução da captura pela ACR.
