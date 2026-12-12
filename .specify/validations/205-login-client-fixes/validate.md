# Validate — 205 login client suite fixes (R4)

**Veredito: aprovado** (suíte client verde por execução; comportamento vivo preservado).

- [x] Baseline RED reproduzida e classificada por causa-raiz (locator ambíguo pós-botão SSO; fluxo de setup redesenhado).
- [x] `client` 15/15 e `server` 153/153 verdes; check 0/0; lint limpo.
- [x] Código morto removido sem mudança de comportamento alcançável (bloco em ramo inalcançável + 2 chaves i18n só dele/órfãs).
- [x] Nenhum gate/check alterado; promoção do projeto client a required fica como recomendação registrada (decisão SWE), não executada.
- [ ] CI remoto GREEN no head exato do PR + ACR independente — pendentes; merge só com tríade.
- [NV] Safari/iOS (limitação conhecida do CI Chromium-only).
