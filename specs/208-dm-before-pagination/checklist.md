# Checklist 208 — DM before pagination

- [ ] `before` exclusivo retorna a página imediatamente anterior, ascendente
- [ ] Caminhar para trás esgota no início (página vazia)
- [ ] `before` inválido → 422 com `field=before`
- [ ] `after`+`before` → 422
- [ ] Não-participante → 403 (sem vazar existência além do guard atual)
- [ ] Sem cursores / só `after`: comportamento inalterado (regressão dos contratos existentes)
- [ ] UI: botão aparece com página cheia, prepend deduplicado, scroll preservado, desaparece no fim
- [ ] i18n pt-BR, sem string crua de backend na tela
- [ ] Pisos `dms` 24→25 em lockstep e gate oracle PASS
