# Validate — 230 DM race hardening (spec 212) (R4)

**Veredito: aprovado** (janelas de corrida fechadas por construção; fluxos normais intactos).

- [x] FR-001: catch-up durante load-older é deferido (flag por conversa) e re-disparado uma vez pelo `finally` do load-older — sem limpar buffers compartilhados nem substituir a lista durante o voo.
- [x] FR-002: drenagem pós-`tick()` síncrona aplica updates/deletes bufferizados na janela e limpa os mapas antes de qualquer outro `await` (sem interleave possível até o `finally`).
- [x] FR-003: drenagem ressincroniza o preview da conversa (mesmo espelho do load inicial) quando buffers foram aplicados.
- [x] FR-004: caminho de erro do load-older restaura o scroll compensado pelo delta de altura do banner.
- [x] FR-005: suíte server **159** + check/lint/build verdes; diff restrito a `dms/+page.svelte` (+40/−1); helpers/API/i18n intocados.
- [ ] CI remoto GREEN no head exato + ACR independente — pendentes até o PR.
- [NV] Reprodução das corridas em browser real (timing-dependent): a prova é estrutural (passo 5 da evidence) + suíte/execução advisory no CI.
