# Checklist 212 — DM race hardening

- [ ] Catch-up durante load-older não limpa buffers nem substitui a lista; é re-disparado ao fim
- [ ] Update/delete na janela do `tick()` é drenado antes do término do load-older
- [ ] Preview da conversa ressincroniza após drenagem no load-older
- [ ] Banner de erro do load-older não desloca a leitura (compensação de scroll)
- [ ] Fluxos sem concorrência idênticos (unit server + build verdes; e2e advisory no CI)
- [ ] Nenhuma mudança em helpers/API/i18n
